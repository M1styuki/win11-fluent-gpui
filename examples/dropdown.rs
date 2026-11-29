use super::controls_primitives::control_highlight;
use super::motion::{pointer_feedback, smooth_value};
use super::shape::{ContinuousCorners as _, focus_ring_layer, offset_radius};
use gpui_kit::base::animation::{ease_in_out_cubic, ease_out_cubic};
use gpui_kit::component::{ActiveTheme as _, h_flex, scroll::Scrollbar, v_flex};
use gpui_kit::{
    Anchor, Animation, AnimationExt as _, AnyElement, App, Bounds, ElementId, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _, PathBuilder,
    Pixels, Point, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    anchored, canvas, deferred, div, point, prelude::FluentBuilder as _, px,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

const ITEM_HEIGHT: f32 = 30.;
const ITEM_GAP: f32 = 3.;
const MENU_PADDING: f32 = 5.;
const TRIGGER_LABEL_INSET: f32 = 56.;

pub fn animated_chevron(id: impl Into<ElementId>, color: Hsla, up: bool) -> impl IntoElement {
    let id: ElementId = id.into();
    canvas(
        move |_, window, cx| {
            let duration = Duration::from_millis(170);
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

#[derive(Clone)]
struct ClosingDropdown {
    id: &'static str,
    above: bool,
    anchor_origin: Point<Pixels>,
    max_height: Pixels,
    width: f32,
    items: Vec<(String, bool, bool)>,
    seq: u64,
    started: Instant,
}

#[derive(Default, Clone)]
pub struct Dropdowns {
    /// `(active_dropdown_id, active_index, keyboard_focus)`
    opened: Rc<Cell<Option<(&'static str, usize, bool)>>>,
    closing: Rc<RefCell<Option<ClosingDropdown>>>,
    close_seq: Rc<Cell<u64>>,
    bounds: Rc<RefCell<HashMap<&'static str, Bounds<Pixels>>>>,
    scroll: ScrollHandle,
}

fn snapshot_close(
    id: &'static str,
    trigger: Bounds<Pixels>,
    viewport_height: Pixels,
    width: f32,
    options: &[String],
    selected: Option<usize>,
    active_idx: usize,
    closing_cell: &RefCell<Option<ClosingDropdown>>,
    seq_cell: &Cell<u64>,
) {
    let count = options.len();
    if count == 0 {
        return;
    }
    let (above, max_height) = popup_space(trigger, viewport_height, count);
    let y = if above {
        trigger.origin.y - px(4.)
    } else {
        trigger.bottom() + px(4.)
    };
    let seq = seq_cell.get().wrapping_add(1);
    seq_cell.set(seq);
    let items = options
        .iter()
        .enumerate()
        .map(|(i, label)| (label.clone(), Some(i) == selected, i == active_idx))
        .collect();
    *closing_cell.borrow_mut() = Some(ClosingDropdown {
        id,
        above,
        anchor_origin: point(trigger.origin.x, y),
        max_height,
        width,
        items,
        seq,
        started: Instant::now(),
    });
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
        let closing_cell = self.closing.clone();
        let close_seq = self.close_seq.clone();
        let toggle_scroll = self.scroll.clone();
        let click_bounds = self.bounds.clone();
        let click_opts: Vec<String> = options.to_vec();

        let key_state = self.opened.clone();
        let key_closing = self.closing.clone();
        let key_seq = self.close_seq.clone();
        let key_bounds = self.bounds.clone();
        let key_opts: Vec<String> = options.to_vec();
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
                if let Some((_, active_idx, _)) = state.get().filter(|(k, _, _)| *k == id) {
                    if let Some(tb) = click_bounds.borrow().get(id).copied() {
                        snapshot_close(
                            id,
                            tb,
                            window.viewport_size().height,
                            width,
                            &click_opts,
                            selected,
                            active_idx,
                            &closing_cell,
                            &close_seq,
                        );
                    }
                    state.set(None);
                } else {
                    *closing_cell.borrow_mut() = None;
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
                        *key_closing.borrow_mut() = None;
                        let initial = selected.unwrap_or(0).min(count - 1);
                        key_state.set(Some((id, initial, true)));
                        key_scroll.set_offset(point(px(0.), px(0.)));
                    }
                    (Some((_, idx, _)), "escape" | "tab") => {
                        if let Some(tb) = key_bounds.borrow().get(id).copied() {
                            snapshot_close(
                                id,
                                tb,
                                window.viewport_size().height,
                                width,
                                &key_opts,
                                selected,
                                idx,
                                &key_closing,
                                &key_seq,
                            );
                        }
                        key_state.set(None);
                    }
                    (Some((_, idx, _)), "enter" | "space") => {
                        if let Some(tb) = key_bounds.borrow().get(id).copied() {
                            snapshot_close(
                                id,
                                tb,
                                window.viewport_size().height,
                                width,
                                &key_opts,
                                selected,
                                idx,
                                &key_closing,
                                &key_seq,
                            );
                        }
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
            let (anchor, y) = if above {
                (Anchor::BottomLeft, trigger_bounds.origin.y - px(4.))
            } else {
                (Anchor::TopLeft, trigger_bounds.bottom() + px(4.))
            };
            let accent = cx.theme().accent;
            let primary = cx.theme().primary;
            let focus_ring = cx.theme().ring;
            let option_radius = offset_radius(popup_radius, MENU_PADDING);
            let state = self.opened.clone();
            let row_closing = self.closing.clone();
            let row_seq = self.close_seq.clone();
            let row_opts: Vec<String> = options.to_vec();

            let rows = options.iter().enumerate().map(|(i, label)| {
                let select = select.clone();
                let state = state.clone();
                let hover_state = state.clone();
                let click_closing = row_closing.clone();
                let click_seq = row_seq.clone();
                let click_opts = row_opts.clone();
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
                            Duration::from_millis(100),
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
                        snapshot_close(
                            id,
                            trigger_bounds,
                            window.viewport_size().height,
                            width,
                            &click_opts,
                            selected,
                            i,
                            &click_closing,
                            &click_seq,
                        );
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
            let out_closing = self.closing.clone();
            let out_seq = self.close_seq.clone();
            let out_opts = row_opts.clone();
            control = control.child(
                deferred(
                    anchored()
                        .anchor(anchor)
                        .position(point(trigger_bounds.origin.x, y))
                        .snap_to_window_with_margin(px(4.))
                        .child(
                            v_flex()
                                .id(SharedString::from(format!("{id}-popup")))
                                .relative()
                                .w(px(width))
                                .max_h(max_height)
                                .p(px(MENU_PADDING))
                                .overflow_hidden()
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
                                        snapshot_close(
                                            id,
                                            trigger_bounds,
                                            window.viewport_size().height,
                                            width,
                                            &out_opts,
                                            selected,
                                            active_idx,
                                            &out_closing,
                                            &out_seq,
                                        );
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
                                    Animation::new(Duration::from_millis(160))
                                        .with_easing(ease_out_cubic),
                                    move |menu, t| {
                                        let dy = if above { 10. } else { -10. };
                                        menu.opacity(t)
                                            .top(px(dy * (1. - t)))
                                            .max_h(max_height * (0.28 + 0.72 * t))
                                    },
                                ),
                        ),
                )
                .with_priority(1),
            );
        } else {
            let expired = self
                .closing
                .borrow()
                .as_ref()
                .is_some_and(|c| c.id == id && c.started.elapsed() >= Duration::from_millis(120));
            if expired {
                *self.closing.borrow_mut() = None;
            }
            if let Some(closing) = self.closing.borrow().as_ref().filter(|c| c.id == id) {
                if closing.started.elapsed() >= Duration::from_millis(110) {
                    window.request_animation_frame();
                }
                let accent = cx.theme().accent;
                let primary = cx.theme().primary;
                let option_radius = offset_radius(popup_radius, MENU_PADDING);
                let fade_rows = closing.items.iter().enumerate().map(|(i, (label, is_sel, is_ptr))| {
                    h_flex()
                        .id(("closing-opt", i))
                        .relative()
                        .h(px(ITEM_HEIGHT))
                        .w_full()
                        .px_2()
                        .gap_2()
                        .flex_shrink_0()
                        .items_center()
                        .when(*is_ptr, |d| d.contour_fill(accent, option_radius))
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
                                .when(*is_sel, |d| d.child(check_mark(primary))),
                        )
                });
                let close_anchor = if closing.above {
                    Anchor::BottomLeft
                } else {
                    Anchor::TopLeft
                };
                let close_max_h = closing.max_height;
                let close_dy = if closing.above { 6. } else { -6. };
                control = control.child(
                    deferred(
                        anchored()
                            .anchor(close_anchor)
                            .position(closing.anchor_origin)
                            .snap_to_window_with_margin(px(4.))
                            .child(
                                v_flex()
                                    .relative()
                                    .w(px(closing.width))
                                    .max_h(closing.max_height)
                                    .p(px(MENU_PADDING))
                                    .overflow_hidden()
                                    .rounded(cx.theme().radius_lg)
                                    .contour(
                                        Some(cx.theme().popover),
                                        Some(cx.theme().border),
                                        popup_radius,
                                    )
                                    .shadow_md()
                                    .child(v_flex().gap(px(ITEM_GAP)).children(fade_rows))
                                    .with_animation(
                                        SharedString::from(format!("{id}-close-{}", closing.seq)),
                                        Animation::new(Duration::from_millis(110))
                                            .with_easing(ease_in_out_cubic),
                                        move |menu, t| {
                                            menu.opacity(1. - t)
                                                .top(px(close_dy * t))
                                                .max_h(close_max_h * (1. - 0.25 * t))
                                        },
                                    ),
                            ),
                    )
                    .with_priority(1),
                );
            }
        }

        control.into_any_element()
    }
}
