use super::controls_primitives::control_highlight;
use super::motion::{pointer_feedback, smooth_value};
use super::shape::{ContinuousCorners as _, focus_ring_layer, offset_radius};
use gpui_kit::component::{ActiveTheme as _, h_flex, scroll::Scrollbar, v_flex};
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, Bounds, ElementId, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _, PathBuilder,
    Pixels, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    anchored, canvas, deferred, div, ease_out_quint, point, prelude::FluentBuilder as _, px,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

const ITEM_HEIGHT: f32 = 30.;
const ITEM_GAP: f32 = 3.;
const MENU_PADDING: f32 = 5.;
const TRIGGER_LABEL_INSET: f32 = 56.;

pub fn animated_chevron(id: impl Into<ElementId>, color: Hsla, up: bool) -> impl IntoElement {
    let id: ElementId = id.into();
    canvas(
        move |_, window, cx| {
            let duration = cx.theme().motion_tokens().duration_normal;
            smooth_value(
                (id.clone(), "chevron"),
                if up { 1. } else { 0. },
                duration,
                window,
                cx,
            )
        },
        move |bounds, phase, window, _| {
            let center = bounds.center();
            let (sin, cos) = (phase * std::f32::consts::PI).sin_cos();
            let rotate = |x: f32, y: f32| {
                point(
                    center.x + px(x * cos - y * sin),
                    center.y + px(x * sin + y * cos),
                )
            };
            let mut path = PathBuilder::stroke(px(1.35));
            path.move_to(rotate(-3.75, -1.6));
            path.line_to(rotate(0., 1.8));
            path.line_to(rotate(3.75, -1.6));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(14.))
    .flex_shrink_0()
}

pub fn chevron_right(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let mut path = PathBuilder::stroke(px(1.35));
            path.move_to(point(center.x - px(2.), center.y - px(4.)));
            path.line_to(point(center.x + px(2.), center.y));
            path.line_to(point(center.x - px(2.), center.y + px(4.)));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .w(px(10.))
    .h(px(14.))
    .flex_shrink_0()
}

pub fn check_mark(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let at = |x, y| bounds.origin + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(1.5));
            path.move_to(at(2.5, 7.));
            path.line_to(at(5.5, 10.));
            path.line_to(at(11.5, 4.));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(14.))
    .flex_shrink_0()
}

/// Estimates text width with CJK fallback (`14.5px` per non-ASCII char × `1.06` safety margin)
/// and returns strictly equal trigger & menu width. Safely handles `max_width < 84.` without panic.
pub fn resolve_equal_select_width(widest_label: &str, max_width: f32) -> f32 {
    let raw: f32 = widest_label
        .chars()
        .map(|c| if c.is_ascii() { 7.8 } else { 14.5 })
        .sum();
    let est = raw * 1.06;
    let max = max_width.max(1.);
    let min = 84.0_f32.min(max);
    (est + TRIGGER_LABEL_INSET).clamp(min, max)
}

pub fn popup_space(
    trigger: Bounds<Pixels>,
    viewport_height: Pixels,
    num_options: usize,
) -> (bool, Pixels) {
    let inset = px(MENU_PADDING + 6.);
    let below = viewport_height - trigger.bottom() - inset;
    let above = trigger.top() - inset;
    let content = num_options as f32 * ITEM_HEIGHT
        + num_options.saturating_sub(1) as f32 * ITEM_GAP
        + 2. * MENU_PADDING;
    let desired = px(content.min(300.));
    let open_above = desired > below && above > below;
    let available = if open_above { above } else { below };
    (open_above, desired.min(available.max(px(1.))))
}

#[derive(Default, Clone)]
pub struct Dropdowns {
    /// `(active_dropdown_id, active_index, keyboard_focus)`
    opened: Rc<Cell<Option<(&'static str, usize, bool)>>>,
    bounds: Rc<RefCell<HashMap<&'static str, Bounds<Pixels>>>>,
    scroll: ScrollHandle,
}

impl Dropdowns {
    pub fn show(
        &self,
        id: &'static str,
        current_label: &str,
        options: &[String],
        selected: Option<usize>,
        width: f32,
        window: &mut Window,
        cx: &App,
        on_select: impl Fn(usize, &mut App) + 'static,
    ) -> AnyElement {
        let count = options.len();
        let can_open = count > 0;
        let open = self.opened.get().filter(|(active, _, _)| *active == id && can_open);
        let is_open = open.is_some();

        let radius = f32::from(cx.theme().radius);
        let popup_radius = f32::from(cx.theme().radius_lg);
        let open_border = cx.theme().ring;

        // Strict 3-layer paint order: contour_fill -> pointer_feedback -> ring_highlight -> focus_ring
        let mut trigger = h_flex()
            .id(id)
            .relative()
            .w(px(width))
            .h_8()
            .px_2p5()
            .gap_2()
            .flex_shrink_0()
            .justify_between()
            .items_center()
            .contour_fill(cx.theme().button, radius)
            .when(!can_open, |d| d.opacity(0.45));

        if can_open && !is_open {
            trigger = pointer_feedback(
                (ElementId::from(id), "dropdown-fb"),
                trigger,
                cx.theme().secondary_hover,
                cx.theme().secondary_active,
                radius,
            );
        }

        let bounds_map = self.bounds.clone();
        let state = self.opened.clone();
        let toggle_scroll = self.scroll.clone();
        let key_state = self.opened.clone();
        let key_scroll = self.scroll.clone();
        let select = Rc::new(on_select);
        let key_select = select.clone();

        let mut control = trigger
            .ring_highlight(control_highlight(cx), radius)
            .child(focus_ring_layer(
                (ElementId::from(id), "dropdown-open"),
                is_open,
                open_border,
                radius,
                Duration::from_millis(150),
            ))
            .child(
                canvas(
                    move |now, _, _| {
                        bounds_map.borrow_mut().insert(id, now);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .child(current_label.to_owned()),
            )
            .child(animated_chevron(
                (ElementId::from(id), "chevron"),
                cx.theme().muted_foreground,
                is_open,
            ))
            .focusable()
            .tab_stop(can_open)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !can_open {
                    return;
                }
                cx.stop_propagation();
                if is_open {
                    state.set(None);
                } else {
                    let initial = selected.unwrap_or(0).min(count - 1);
                    state.set(Some((id, initial, false)));
                    toggle_scroll.set_offset(point(px(0.), px(0.)));
                }
                window.refresh();
            })
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if !can_open {
                    return;
                }
                let active = key_state.get().filter(|(k, _, _)| *k == id);
                match (active, ev.keystroke.key.as_str()) {
                    (None, "enter" | "space" | "up" | "down") => {
                        let initial = selected.unwrap_or(0).min(count - 1);
                        key_state.set(Some((id, initial, true)));
                        key_scroll.set_offset(point(px(0.), px(0.)));
                    }
                    (Some(_), "escape" | "tab") => {
                        key_state.set(None);
                    }
                    (Some((_, idx, _)), "enter" | "space") => {
                        key_state.set(None);
                        key_select(idx, cx);
                    }
                    (Some((_, idx, _)), "down") => {
                        let next = (idx + 1).min(count - 1);
                        key_state.set(Some((id, next, true)));
                        key_scroll.scroll_to_item(next);
                    }
                    (Some((_, idx, _)), "up") => {
                        let next = idx.saturating_sub(1);
                        key_state.set(Some((id, next, true)));
                        key_scroll.scroll_to_item(next);
                    }
                    _ => return,
                }
                cx.stop_propagation();
                window.refresh();
            });

        if let Some((_, active_idx, keyboard_focus)) = open
            && let Some(trigger_bounds) = self.bounds.borrow().get(id).copied()
        {
            let (above, max_height) = popup_space(trigger_bounds, window.viewport_size().height, count);
            let y = if above {
                trigger_bounds.origin.y - px(4.) - max_height
            } else {
                trigger_bounds.bottom() + px(4.)
            };
            let accent = cx.theme().accent;
            let primary = cx.theme().primary;
            let focus_ring = cx.theme().ring;
            let option_radius = offset_radius(popup_radius, MENU_PADDING);
            let state = self.opened.clone();

            let rows = options.iter().enumerate().map(|(i, label)| {
                let select = select.clone();
                let state = state.clone();
                let hover_state = state.clone();
                let is_selected = Some(i) == selected;
                let is_pointed = i == active_idx;
                let is_kbd_focused = is_pointed && keyboard_focus;

                // Single background fill per row: active row paints one continuous-curvature
                // fill (`accent`), inactive rows use `pointer_feedback`. Selected checkmark stays
                // in its fixed right-hand slot so hover/active never collides with selection.
                let base = h_flex()
                    .id(("option", i))
                    .relative()
                    .h(px(ITEM_HEIGHT))
                    .w_full()
                    .px_2()
                    .gap_2()
                    .flex_shrink_0()
                    .items_center();

                let row = if is_pointed {
                    base.contour_fill(accent, option_radius)
                } else {
                    pointer_feedback(
                        (ElementId::from(id), SharedString::from(format!("opt-{i}"))),
                        base,
                        accent.opacity(0.65),
                        accent,
                        option_radius,
                    )
                };

                let est_text_w: f32 = label
                    .chars()
                    .map(|c| if c.is_ascii() { 7.8 } else { 14.5 })
                    .sum::<f32>()
                    * 1.06;
                let clipped = est_text_w + TRIGGER_LABEL_INSET > width;
                let tip_label: SharedString = label.clone().into();

                let row = row
                    .when(is_kbd_focused, |d| {
                        d.child(focus_ring_layer(
                            (ElementId::from(id), SharedString::from(format!("opt-kbd-{i}"))),
                            true,
                            focus_ring,
                            option_radius,
                            Duration::from_millis(90),
                        ))
                    })
                    .when(clipped, |d| {
                        d.tooltip(move |window, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(tip_label.clone())
                                .build(window, cx)
                        })
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .text_color(cx.theme().popover_foreground)
                            .child(label.clone()),
                    )
                    .child(
                        h_flex()
                            .size(px(14.))
                            .flex_shrink_0()
                            .justify_center()
                            .items_center()
                            .when(is_selected, |d| d.child(check_mark(primary))),
                    )
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        state.set(None);
                        select(i, cx);
                        window.refresh();
                    });

                div()
                    .id((ElementId::from(id), SharedString::from(format!("opt-hover-{i}"))))
                    .w_full()
                    .flex_shrink_0()
                    .on_hover(move |hovered, window, _| {
                        if *hovered && hover_state.get() != Some((id, i, false)) {
                            hover_state.set(Some((id, i, false)));
                            window.refresh();
                        }
                    })
                    .child(row)
            });

            let state_out = self.opened.clone();
            control = control.child(
                deferred(
                    anchored()
                        .position(point(trigger_bounds.origin.x, y))
                        .snap_to_window_with_margin(px(4.))
                        .child(
                            v_flex()
                                .id(SharedString::from(format!("{id}-popup")))
                                .relative()
                                .w(px(width))
                                .max_h(max_height)
                                .p(px(MENU_PADDING))
                                .rounded(cx.theme().radius_lg)
                                .contour(
                                    Some(cx.theme().popover),
                                    Some(cx.theme().border),
                                    popup_radius,
                                )
                                .shadow_md()
                                .occlude()
                                .on_mouse_down_out(move |ev, window, _| {
                                    if !trigger_bounds.contains(&ev.position) {
                                        state_out.set(None);
                                        window.refresh();
                                    }
                                })
                                .child(
                                    v_flex()
                                        .id(SharedString::from(format!("{id}-options")))
                                        .gap(px(ITEM_GAP))
                                        .overflow_y_scroll()
                                        .track_scroll(&self.scroll)
                                        .min_h_0()
                                        .children(rows),
                                )
                                .child(Scrollbar::vertical(&self.scroll))
                                .with_animation(
                                    SharedString::from(format!("{id}-open")),
                                    Animation::new(Duration::from_millis(140))
                                        .with_easing(ease_out_quint()),
                                    move |menu, t| {
                                        let dy = if above { 4. } else { -4. };
                                        menu.opacity(t).top(px(dy * (1. - t)))
                                    },
                                ),
                        ),
                )
                .with_priority(1),
            );
        }

        control.into_any_element()
    }
}
