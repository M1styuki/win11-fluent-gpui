use super::controls_primitives::control_highlight;
use super::motion::pointer_feedback;
use super::shape::{ContinuousCorners as _, focus_ring_layer, offset_radius};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, h_flex,
    input::{Input, InputState, Textarea, TextareaState},
};
use gpui_kit::{
    App, Context, ElementId, Entity, FocusHandle, InteractiveElement as _, MouseButton,
    ParentElement as _, Stateful, Styled as _, Window, div, px, rems,
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Strips `gpui_kit::Input` native border/fill and draws the 3-layer Fluent 2 contour,
/// `0.65px` HighlightRing, and `130ms` `focus_ring_layer` (`theme.radius = 5px`).
pub fn ring_input(
    id: &'static str,
    state: &Entity<InputState>,
    focus: &FocusHandle,
    window: &Window,
    cx: &App,
) -> Stateful<gpui_kit::Div> {
    let focused = focus.is_focused(window);
    let radius = f32::from(cx.theme().radius);
    let base = h_flex()
        .id((ElementId::from(id), "ring-input"))
        .relative()
        .w_full()
        .h_8()
        .px_2p5()
        .contour_fill(cx.theme().button, radius);
    let base = if focused {
        base
    } else {
        pointer_feedback(
            (ElementId::from(id), "input-hover"),
            base,
            cx.theme().button_hover,
            cx.theme().transparent,
            radius,
        )
    };
    base.child(
        div()
            .flex_1()
            .min_w_0()
            .child(Input::new(state).appearance(false).p_0()),
    )
    .ring_highlight(control_highlight(cx), radius)
    .child(focus_ring_layer(
        (ElementId::from(id), "input-focus"),
        focused,
        cx.theme().ring,
        radius,
        Duration::from_millis(130),
    ))
}

/// Strips `gpui_kit::Textarea` native border/fill and wraps it with the Fluent 2 contour.
pub fn ring_textarea(
    id: &'static str,
    state: &Entity<TextareaState>,
    focus: &FocusHandle,
    window: &Window,
    cx: &App,
) -> Stateful<gpui_kit::Div> {
    let focused = focus.is_focused(window);
    let radius = f32::from(cx.theme().radius);
    let base = div()
        .id((ElementId::from(id), "ring-textarea"))
        .relative()
        .w_full()
        .p_2()
        .contour_fill(cx.theme().button, radius);
    let base = if focused {
        base
    } else {
        pointer_feedback(
            (ElementId::from(id), "textarea-hover"),
            base,
            cx.theme().button_hover,
            cx.theme().transparent,
            radius,
        )
    };
    base.child(Textarea::new(state).appearance(false).p_0())
        .ring_highlight(control_highlight(cx), radius)
        .child(focus_ring_layer(
            (ElementId::from(id), "textarea-focus"),
            focused,
            cx.theme().ring,
            radius,
            Duration::from_millis(130),
        ))
}

/// Numeric stepper (`130 × 32px`, outer `radius = 5px`) with two `26 × 26px` spin buttons
/// using uniform `3px` top/bottom/right inset, CAD `offset_radius(radius, 3.)`, keyboard/wheel
/// stepping, and `500ms` hold + `65ms` auto-repeat.
pub fn number_stepper<T: 'static>(
    id: &'static str,
    state: &Entity<InputState>,
    focus: &FocusHandle,
    held: &Rc<Cell<(i32, u64)>>,
    window: &Window,
    cx: &mut Context<T>,
    on_step: impl Fn(i32) + 'static,
) -> Stateful<gpui_kit::Div> {
    let focused = focus.is_focused(window);
    let radius = f32::from(cx.theme().radius);
    let inner_radius = offset_radius(radius, 3.);
    let step = Rc::new(on_step);
    let wheel = step.clone();
    let wheel_focus = focus.clone();
    let key = step.clone();

    let base = h_flex()
        .id(id)
        .relative()
        .w(rems(8.125))
        .h_8()
        .pr(px(3.))
        .flex_shrink_0()
        .contour_fill(cx.theme().button, radius);
    let base = if focused {
        base
    } else {
        pointer_feedback(
            (ElementId::from(id), "stepper-hover"),
            base,
            cx.theme().button_hover,
            cx.theme().transparent,
            radius,
        )
    };

    base.ring_highlight(control_highlight(cx), radius)
        .child(focus_ring_layer(
            (ElementId::from(id), "stepper-focus"),
            focused,
            cx.theme().ring,
            radius,
            Duration::from_millis(130),
        ))
        .on_key_down(move |ev, _, cx| {
            let delta = match ev.keystroke.key.as_str() {
                "up" => 1,
                "down" => -1,
                _ => return,
            };
            cx.stop_propagation();
            key(delta);
        })
        .on_scroll(move |ev, window, cx| {
            let y = ev.delta.pixel_delta(px(20.)).y;
            if y != px(0.) && wheel_focus.is_focused(window) {
                cx.stop_propagation();
                wheel(if y > px(0.) { 1 } else { -1 });
            }
        })
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .pl_2p5()
                .child(Input::new(state).appearance(false).p_0()),
        )
        .children([1, -1].map(|delta| {
            let step = step.clone();
            let focus = focus.clone();
            let held_down = held.clone();
            let held_up = held.clone();
            let held_leave = held.clone();
            let app_clock = cx.background_executor().clone();

            let btn = h_flex()
                .id(("step", if delta > 0 { 0usize } else { 1usize }))
                .relative()
                .size(px(26.))
                .flex_shrink_0()
                .justify_center()
                .items_center();

            pointer_feedback(
                (ElementId::from(id), if delta > 0 { "up" } else { "down" }),
                btn,
                cx.theme().accent,
                cx.theme().secondary_active,
                inner_radius,
            )
            .child(
                Icon::new(if delta > 0 {
                    IconName::ChevronUp
                } else {
                    IconName::ChevronDown
                })
                .xsmall()
                .text_color(cx.theme().muted_foreground),
            )
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                focus.focus(window, cx);
                let press = (delta, held_down.get().1.wrapping_add(1));
                held_down.set(press);
                step(delta);
                let held_repeat = held_down.clone();
                let step_repeat = step.clone();
                let clock = app_clock.clone();
                cx.spawn(async move |_cx| {
                    clock.timer(Duration::from_millis(500)).await;
                    while held_repeat.get() == press {
                        step_repeat(delta);
                        clock.timer(Duration::from_millis(65)).await;
                    }
                })
                .detach();
            })
            .on_mouse_up(MouseButton::Left, move |_, _, _| {
                held_up.set((0, held_up.get().1.wrapping_add(1)));
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, _| {
                held_leave.set((0, held_leave.get().1.wrapping_add(1)));
            })
        }))
}
