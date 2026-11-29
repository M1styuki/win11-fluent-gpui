use super::motion::{pointer_feedback, pointer_feedback_corners, smooth_switch_spring, smooth_value};
use super::shape::{ContinuousCorners as _, HighlightRing};
use gpui_kit::component::{
    ActiveTheme as _,
    button::{Button, ButtonCustomVariant, ButtonRounded, ButtonVariants as _},
    h_flex, v_flex,
};
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Div, ElementId, Entity, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Role, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, fill, point, px, quad,
    rems, size,
};
use std::{cell::{Cell, RefCell}, rc::Rc, time::Duration};

pub fn control_highlight(cx: &App) -> HighlightRing {
    if cx.theme().is_dark() {
        HighlightRing {
            top: cx.theme().switch_thumb.opacity(0.16),
            rest: cx.theme().switch_thumb.opacity(0.08),
            stop: 0.28,
        }
    } else {
        HighlightRing {
            top: cx.theme().foreground.opacity(0.08),
            rest: cx.theme().foreground.opacity(0.14),
            stop: 0.82,
        }
    }
}

pub fn accent_highlight(cx: &App) -> HighlightRing {
    HighlightRing {
        top: cx.theme().switch_thumb.opacity(0.24),
        rest: cx.theme().switch_thumb.opacity(0.10),
        stop: 0.28,
    }
}

fn transparent_button(button: Button, fg: Hsla, cx: &App) -> Button {
    button
        .custom(ButtonCustomVariant::new(cx).foreground(fg))
        .rounded(ButtonRounded::None)
}

fn filled_ring_button(
    id: &'static str,
    button: Button,
    enabled: bool,
    fill: Hsla,
    hover: Hsla,
    active: Hsla,
    fg: Hsla,
    mut ring: HighlightRing,
    cx: &App,
) -> Stateful<Div> {
    let radius = f32::from(cx.theme().radius);
    if !enabled {
        ring.top = ring.top.opacity(ring.top.a * 0.45);
        ring.rest = ring.rest.opacity(ring.rest.a * 0.45);
    }
    let mut wrap = div()
        .id((ElementId::from(id), "wrap"))
        .relative()
        .flex_shrink_0()
        .contour_fill(if enabled { fill } else { fill.opacity(0.45) }, radius);
    if enabled {
        wrap = pointer_feedback((ElementId::from(id), "btn-fb"), wrap, hover, active, radius);
    }
    wrap.ring_highlight(ring, radius)
        .child(transparent_button(button, fg, cx))
}

pub fn ring_button(id: &'static str, button: Button, enabled: bool, cx: &App) -> Stateful<Div> {
    filled_ring_button(
        id,
        button,
        enabled,
        cx.theme().button,
        cx.theme().secondary_hover,
        cx.theme().secondary_active,
        cx.theme().button_foreground,
        control_highlight(cx),
        cx,
    )
}

pub fn primary_ring_button(
    id: &'static str,
    button: Button,
    enabled: bool,
    cx: &App,
) -> Stateful<Div> {
    filled_ring_button(
        id,
        button,
        enabled,
        cx.theme().primary,
        cx.theme().primary_hover,
        cx.theme().primary_active,
        cx.theme().primary_foreground,
        accent_highlight(cx),
        cx,
    )
}

pub fn danger_ring_button(
    id: &'static str,
    button: Button,
    enabled: bool,
    cx: &App,
) -> Stateful<Div> {
    filled_ring_button(
        id,
        button,
        enabled,
        cx.theme().danger,
        cx.theme().danger_hover,
        cx.theme().danger_active,
        cx.theme().danger_foreground,
        accent_highlight(cx),
        cx,
    )
}

pub fn ghost_button(
    id: &'static str,
    button: Button,
    selected: bool,
    enabled: bool,
    danger: bool,
    radius: f32,
    cx: &App,
) -> Stateful<Div> {
    let fg = if danger { cx.theme().danger } else { cx.theme().foreground };
    let hover = if danger { cx.theme().danger.opacity(0.14) } else { cx.theme().accent.opacity(0.65) };
    let active = if danger { cx.theme().danger.opacity(0.24) } else { cx.theme().accent };
    let mut wrap = div().id((ElementId::from(id), "wrap")).relative().flex_shrink_0();
    if selected {
        wrap = wrap.contour_fill(cx.theme().accent, radius);
    }
    if enabled {
        wrap = pointer_feedback((ElementId::from(id), "ghost-fb"), wrap, hover, active, radius);
    }
    wrap.child(transparent_button(button, fg, cx))
}

pub fn section_card(cx: &App) -> Div {
    let radius = f32::from(cx.theme().radius_lg);
    v_flex()
        .relative()
        .w_full()
        // Keep `.rounded` solely to shape `.shadow_xs()`; surface fill uses continuous corners.
        .rounded(cx.theme().radius_lg)
        .shadow_xs()
        .contour_fill(cx.theme().group_box, radius)
}

pub enum CardItem {
    Static(Div),
    Interactive(Box<dyn FnOnce(Corners<Pixels>) -> Div>),
}

impl From<Div> for CardItem {
    fn from(row: Div) -> Self {
        Self::Static(row)
    }
}

pub fn card_rows<I: Into<CardItem>>(rows: impl IntoIterator<Item = I>, cx: &App) -> Div {
    let rows: Vec<CardItem> = rows.into_iter().map(Into::into).collect();
    let count = rows.len();
    let radius = cx.theme().radius_lg;
    let surface = cx.theme().group_box;
    v_flex()
        .w_full()
        .gap(px(1.5))
        .children(rows.into_iter().enumerate().map(|(i, item)| {
            let (top, bottom) = (i == 0, i + 1 == count);
            let corners = Corners {
                top_left: if top { radius } else { px(0.) },
                top_right: if top { radius } else { px(0.) },
                bottom_right: if bottom { radius } else { px(0.) },
                bottom_left: if bottom { radius } else { px(0.) },
            };
            let row = match item {
                CardItem::Static(row) => row,
                CardItem::Interactive(build) => build(corners),
            };
            // Keep `.rounded*()` solely to shape `.shadow_xs()`; tile fill uses continuous corners.
            let tile = div()
                .relative()
                .w_full()
                .overflow_hidden()
                .shadow_xs()
                .contour_fill_corners(surface, corners)
                .child(row.w_full());
            match (top, bottom) {
                (true, true) => tile.rounded(radius),
                (true, false) => tile.rounded_t(radius),
                (false, true) => tile.rounded_b(radius),
                (false, false) => tile,
            }
        }))
}

#[derive(Default, Clone, Copy)]
struct SwitchPointerState {
    hovered: bool,
    pressed: bool,
}

pub fn win11_switch(
    id: impl Into<ElementId>,
    on: bool,
    enabled: bool,
    on_toggle: impl Fn(&mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let id: ElementId = id.into();
    let state_id = ElementId::NamedChild(id.clone().into(), "__win11-switch-state".into());
    let hover_id = id.clone();
    let press_id = id.clone();
    let stretch_id = id.clone();
    let slide_id = id.clone();
    let on_id = id.clone();
    let en_id = id.clone();
    let slot = Rc::new(RefCell::new(None::<Entity<SwitchPointerState>>));
    let hovered = slot.clone();
    let pressed = slot.clone();
    let released = slot.clone();
    let outside = slot.clone();

    let transparent = cx.theme().transparent;
    let off_border = cx.theme().foreground.opacity(0.62);
    let off_border_hover = cx.theme().foreground.opacity(0.80);
    let off_fill_hover = cx.theme().accent;
    let off_fill_press = cx.theme().secondary_active;
    let on_fill = cx.theme().primary;
    let on_fill_hover = cx.theme().primary_hover;
    let on_fill_press = cx.theme().primary_active;
    let off_thumb = cx.theme().muted_foreground;
    let off_thumb_hover = cx.theme().foreground.opacity(0.85);
    let on_thumb = cx.theme().switch_thumb;

    let set_press = |slot: &RefCell<Option<Entity<SwitchPointerState>>>,
                     down: bool,
                     window: &mut Window,
                     cx: &mut App| {
        if let Some(state) = slot.borrow().as_ref() {
            state.update(cx, |s, _| s.pressed = down);
            window.refresh();
        }
    };

    let mut switch = h_flex()
        .id(id)
        .relative()
        .w(px(40.))
        .h(px(20.))
        .flex_shrink_0()
        .items_center()
        .role(Role::Switch)
        .aria_selected(on)
        .child(
            canvas(
                move |_, window, cx| {
                    let state = window.use_keyed_state(state_id.clone(), cx, |_, _| {
                        SwitchPointerState::default()
                    });
                    *slot.borrow_mut() = Some(state.clone());
                    let s = *state.read(cx);
                    let hover = smooth_value(
                        (hover_id.clone(), "hover"),
                        if enabled && s.hovered { 1. } else { 0. },
                        Duration::from_millis(140),
                        window,
                        cx,
                    );
                    let press = smooth_value(
                        (press_id.clone(), "press"),
                        if enabled && s.pressed { 1. } else { 0. },
                        Duration::from_millis(100),
                        window,
                        cx,
                    );
                    let stretch = smooth_value(
                        (stretch_id.clone(), "sw-stretch"),
                        if enabled && s.pressed { 1. } else { 0. },
                        Duration::from_millis(120),
                        window,
                        cx,
                    );
                    let slide = f32::from(smooth_switch_spring(
                        (slide_id.clone(), "sw-slide"),
                        px(if on { 100. } else { 0. }),
                        window,
                        cx,
                    )) / 100.;
                    let on_mix = smooth_value(
                        (on_id.clone(), "sw-on"),
                        if on { 1. } else { 0. },
                        Duration::from_millis(200),
                        window,
                        cx,
                    );
                    let en_alpha = smooth_value(
                        (en_id.clone(), "sw-en"),
                        if enabled { 1. } else { 0.45 },
                        Duration::from_millis(160),
                        window,
                        cx,
                    );
                    (hover, press, stretch, slide.clamp(0., 1.), on_mix, en_alpha)
                },
                move |bounds, (hover, press, stretch, slide, on_mix, en_alpha), window, _| {
                    let radius = f32::from(bounds.size.height) / 2.;
                    let off_bg = transparent
                        .blend(off_fill_hover.opacity(hover))
                        .blend(off_fill_press.opacity(press));
                    let active_bg = on_fill
                        .blend(on_fill_hover.opacity(hover))
                        .blend(on_fill_press.opacity(press));
                    let track_bg = off_bg.blend(active_bg.opacity(on_mix));
                    let off_stroke = off_border.blend(off_border_hover.opacity(hover));
                    let track_border = off_stroke.blend(active_bg.opacity(on_mix));
                    window.paint_quad(quad(
                        bounds,
                        px(radius),
                        track_bg.opacity(track_bg.a * en_alpha),
                        px(1.1),
                        track_border.opacity(track_border.a * en_alpha),
                        BorderStyle::Solid,
                    ));

                    let thumb_d = 12.;
                    let thumb_w = thumb_d + 3.5 * stretch;
                    let pad = (f32::from(bounds.size.height) - thumb_d) / 2.;
                    let travel = (f32::from(bounds.size.width) - 2. * pad - thumb_d).max(0.);
                    let base_x = f32::from(bounds.origin.x) + pad + travel * slide;
                    let thumb_x = if on {
                        base_x - (thumb_w - thumb_d) * slide
                    } else {
                        base_x
                    };
                    let thumb_y = f32::from(bounds.origin.y) + pad;
                    let thumb_color = off_thumb
                        .blend(off_thumb_hover.opacity(hover))
                        .blend(on_thumb.opacity(on_mix));
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(px(thumb_x), px(thumb_y)),
                                size(px(thumb_w), px(thumb_d)),
                            ),
                            thumb_color.opacity(thumb_color.a * en_alpha),
                        )
                        .corner_radii(px(thumb_d / 2.)),
                    );
                },
            )
            .size_full(),
        );

    if enabled {
        let on_toggle_key = Rc::new(on_toggle);
        let on_toggle_click = on_toggle_key.clone();
        switch = switch
            .focusable()
            .tab_stop(true)
            .on_hover(move |hover, window, cx| {
                if let Some(state) = hovered.borrow().as_ref() {
                    state.update(cx, |s, _| s.hovered = *hover);
                    window.refresh();
                }
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                set_press(&pressed, true, window, cx);
            })
            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                set_press(&released, false, window, cx);
            })
            .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                set_press(&outside, false, window, cx);
            })
            .on_click(move |_, _, cx| on_toggle_click(cx))
            .on_key_down(move |e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    cx.stop_propagation();
                    on_toggle_key(cx);
                }
            });
    }
    switch
}

pub fn navigation_row(
    id: &'static str,
    title: &'static str,
    description: &'static str,
    trailing: impl IntoElement + 'static,
    cx: &App,
    on_click: impl Fn(&mut App) + 'static,
) -> CardItem {
    let cb = Rc::new(on_click);
    let click_cb = cb.clone();
    let key_cb = cb;
    let hover_fill = cx.theme().accent.opacity(0.65);
    let press_fill = cx.theme().accent;
    let fg = cx.theme().foreground;
    let muted = cx.theme().muted_foreground;

    CardItem::Interactive(Box::new(move |corners| {
        let row = h_flex()
            .id(id)
            .relative()
            .w_full()
            .min_h(px(56.))
            .px_4()
            .py_2p5()
            .items_center()
            .justify_between()
            .gap_4()
            .focusable()
            .tab_stop(true)
            .role(Role::Button);

        let row = pointer_feedback_corners(
            (ElementId::from(id), "nav-row-fb"),
            row,
            hover_fill,
            press_fill,
            corners,
        )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(fg)
                            .child(title),
                    )
                    .child(div().text_xs().text_color(muted).child(description)),
            )
            .child(trailing)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                click_cb(cx);
            })
            .on_key_down(move |e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    cx.stop_propagation();
                    key_cb(cx);
                }
            });

        div().w_full().child(row)
    }))
}

#[derive(Default, Clone, Copy)]
struct SliderState {
    hovered: bool,
    dragging: bool,
    moved: bool,
}

pub fn win11_slider(
    id: &'static str,
    value: i32,
    min: i32,
    max: i32,
    step: i32,
    cx: &App,
    on_change: impl Fn(i32, &mut App) + 'static,
) -> Stateful<Div> {
    const THUMB_RADIUS: f32 = 8.;
    const TRACK_INSET: f32 = 10.;
    const SLIDER_HEIGHT: f32 = 28.;

    let fraction = |bounds: Bounds<Pixels>, x: Pixels| {
        let inset = px(TRACK_INSET);
        let travel = (bounds.size.width - inset * 2.).max(px(1.));
        ((x - bounds.origin.x - inset) / travel).clamp(0., 1.)
    };
    let snap = move |f: f32| {
        let range = i64::from(max) - i64::from(min);
        let s = i64::from(step.max(1));
        (i64::from(min) + ((f.clamp(0., 1.) as f64 * range as f64 / s as f64).round() as i64) * s)
            .clamp(i64::from(min), i64::from(max)) as i32
    };

    let slot = Rc::new(Cell::new(None::<Bounds<Pixels>>));
    let geometry = slot.clone();
    let drag_slot = Rc::new(RefCell::new(None::<Entity<SliderState>>));
    let hover_slot = drag_slot.clone();
    let down_drag = drag_slot.clone();
    let slider_bar = cx.theme().slider_bar;
    let slider_track = slider_bar.opacity(0.22);
    let slider_thumb = cx.theme().slider_thumb;
    let thumb_ring = slider_bar.opacity(0.65);
    let on_change = Rc::new(on_change);
    let down_change = on_change.clone();
    let drag_change = on_change.clone();
    let key_change = on_change;

    let state_id = ElementId::NamedChild(ElementId::from(id).into(), "__slider-state".into());
    let track = canvas(
        move |_, window, cx| {
            let state =
                window.use_keyed_state(state_id.clone(), cx, |_, _| SliderState::default());
            let s = *state.read(cx);
            let target_ratio = if max > min {
                ((value as f64 - min as f64) / (max as f64 - min as f64)).clamp(0., 1.) as f32
            } else {
                0.
            };
            let pos = smooth_value(
                (ElementId::from(id), "sl-pos"),
                target_ratio,
                if s.moved {
                    Duration::ZERO
                } else {
                    Duration::from_millis(190)
                },
                window,
                cx,
            );
            let core_t = smooth_value(
                (ElementId::from(id), "sl-core"),
                if s.hovered || s.dragging { 1. } else { 0. },
                Duration::from_millis(160),
                window,
                cx,
            );
            (state, pos, core_t)
        },
        move |bounds, (state, ratio, core_t), window, _| {
            geometry.set(Some(bounds));
            *drag_slot.borrow_mut() = Some(state.clone());
            let inset = px(TRACK_INSET);
            let outer_r = px(THUMB_RADIUS + 0.5 * core_t);
            let inner_r = px((THUMB_RADIUS - 2.5) + 1.0 * core_t);
            let left = bounds.origin.x + inset;
            let width = (bounds.size.width - inset * 2.).max(px(1.));
            let x = left + width * ratio;
            let y = bounds.origin.y + bounds.size.height * 0.5;
            let rail = |length, color| {
                fill(Bounds::new(point(left, y - px(3.)), size(length, px(6.))), color)
                    .corner_radii(px(3.))
            };
            window.paint_quad(rail(width, slider_track));
            if x > left {
                window.paint_quad(rail(x - left, slider_bar));
            }
            window.paint_quad(
                fill(Bounds::new(point(x - outer_r, y - outer_r), size(outer_r * 2., outer_r * 2.)), thumb_ring)
                    .corner_radii(outer_r),
            );
            window.paint_quad(
                fill(Bounds::new(point(x - inner_r, y - inner_r), size(inner_r * 2., inner_r * 2.)), slider_thumb)
                    .corner_radii(inner_r),
            );
            let drag_state = state.clone();
            let drag_change = drag_change.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                if phase.bubble() && ev.dragging() && drag_state.read(cx).dragging {
                    drag_state.update(cx, |active, _| active.moved = true);
                    drag_change(snap(fraction(bounds, ev.position.x)), cx);
                }
            });
            let up_state = state;
            window.on_mouse_event(move |ev: &MouseUpEvent, _, _, cx| {
                if ev.button == MouseButton::Left && up_state.read(cx).dragging {
                    up_state.update(cx, |active, _| {
                        active.dragging = false;
                        active.moved = false;
                    });
                }
            });
        },
    )
    .size_full();

    let bar = pointer_feedback(
        (ElementId::from(id), "slider-fb"),
        h_flex()
            .id(id)
            .relative()
            .size_full()
            .h(px(SLIDER_HEIGHT))
            .focusable()
            .tab_stop(true)
            .role(Role::Slider),
        cx.theme().accent.opacity(0.55),
        cx.theme().accent,
        f32::from(cx.theme().radius),
    )
    .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
        if let Some(state) = down_drag.borrow().as_ref() {
            state.update(cx, |active, _| {
                active.dragging = true;
                active.moved = false;
            });
        }
        if let Some(bounds) = slot.get() {
            down_change(snap(fraction(bounds, ev.position.x)), cx);
            window.refresh();
        }
    })
    .on_key_down(move |ev: &KeyDownEvent, _, cx| {
        let delta = match ev.keystroke.key.as_str() {
            "left" | "down" => -step.max(1),
            "right" | "up" => step.max(1),
            _ => return,
        };
        cx.stop_propagation();
        key_change((value + delta).clamp(min, max), cx);
    })
    .child(track);

    div()
        .id((ElementId::from(id), "sl-wrap"))
        .w(rems(11.25))
        .flex_shrink_0()
        .on_hover(move |hovered, window, cx| {
            if let Some(state) = hover_slot.borrow().as_ref() {
                state.update(cx, |active, _| active.hovered = *hovered);
                window.refresh();
            }
        })
        .child(bar)
}
