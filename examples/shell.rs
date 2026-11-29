use super::dropdown::chevron_right;
use super::motion::{pointer_feedback, smooth_spring, smooth_value};
use super::shape::{ContinuousCorners as _, paint_fill};
use gpui_kit::base::animation::{ease_in_out_cubic, ease_out_cubic};
use gpui_kit::component::{
    ActiveTheme as _, Icon, Root,
    button::{Button, ButtonCustomVariant, ButtonRounded, ButtonVariants as _},
    h_flex, v_flex,
};
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, AppContext as _, Bounds, Context, Div, ElementId,
    FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Pixels,
    Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TitlebarOptions,
    Window, WindowBackgroundAppearance, WindowBounds, WindowControlArea, WindowDecorations,
    WindowOptions, canvas, deferred, div, fill, point, prelude::FluentBuilder as _, px, rems, size,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::time::Duration;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
};

pub fn sidebar_width(viewport: Pixels) -> Pixels {
    if viewport < px(680.) {
        px(56.)
    } else {
        px(148.)
    }
}

/// Opens a centered Mica-ready Win11 window using `show: false`, initializes DWM
/// attributes before first paint, then activates via GPUI so `initial_placement`
/// (`860 × 720`, min `540 × 460`) applies cleanly instead of staying at `CW_USEDEFAULT`.
pub fn open_win11_window<V: Render>(
    title: &'static str,
    width: f32,
    height: f32,
    init_dwm_mica: impl FnOnce(&Window) + 'static,
    build_view: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let mut hwnd_cell = None;
    let handle = cx
        .open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(540.), px(460.))),
                titlebar: Some(TitlebarOptions {
                    title: Some(title.into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_background: WindowBackgroundAppearance::MicaBackdrop,
                window_decorations: Some(WindowDecorations::Client),
                app_owns_titlebar_drag: true,
                show: false,
                focus: false,
                ..Default::default()
            },
            |window, cx| {
                init_dwm_mica(window);
                hwnd_cell = HasWindowHandle::window_handle(window)
                    .ok()
                    .and_then(|h| match h.as_raw() {
                        RawWindowHandle::Win32(raw) => Some(raw.hwnd.get()),
                        _ => None,
                    });
                let view = cx.new(|cx| build_view(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
        .expect("failed to open GPUI window");

    if let Some(hwnd) = hwnd_cell {
        unsafe {
            SetWindowPos(
                hwnd as _,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    let _ = handle.update(cx, |_, window, _| window.activate_window());
}

/// Fluent 2 custom titlebar: `36px` tall, muted `text_xs` caption, sharp `44px` caption buttons.
pub fn titlebar(
    title: &'static str,
    trailing: Option<AnyElement>,
    minimize_icon: impl Into<Icon>,
    close_icon: impl Into<Icon>,
    on_minimize: impl Fn(&mut App) + 'static,
    on_close: impl Fn(&mut App) + 'static,
    cx: &App,
) -> Div {
    let has_trailing = trailing.is_some();
    h_flex()
        .h_9()
        .w_full()
        .flex_shrink_0()
        .bg(cx.theme().title_bar)
        .child(
            h_flex()
                .flex_1()
                .h_full()
                .px_3p5()
                .gap_2()
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(cx.theme().muted_foreground)
                        .child(title),
                ),
        )
        .when_some(trailing, |d, item| d.child(h_flex().px_1().child(item)))
        .when(has_trailing, |d| {
            d.child(div().w(px(1.)).h_4().bg(cx.theme().border).mx_1())
        })
        .child(
            div()
                .h_full()
                .window_control_area(WindowControlArea::Min)
                .child(
                    Button::new("minimize")
                        .ghost()
                        .compact()
                        .h_full()
                        .w_11()
                        .rounded(ButtonRounded::None)
                        .icon(minimize_icon)
                        .accessibility_label("最小化")
                        .tooltip("最小化")
                        .on_click(move |_, _, cx| on_minimize(cx)),
                ),
        )
        .child(
            div()
                .h_full()
                .window_control_area(WindowControlArea::Close)
                .child(
                    Button::new("close")
                        .custom(
                            ButtonCustomVariant::new(cx)
                                .color(cx.theme().transparent)
                                .foreground(cx.theme().foreground)
                                .hover(cx.theme().danger.opacity(0.22))
                                .active(cx.theme().danger.opacity(0.35)),
                        )
                        .compact()
                        .h_full()
                        .w_11()
                        .rounded(ButtonRounded::None)
                        .icon(close_icon)
                        .accessibility_label("关闭")
                        .tooltip("关闭")
                        .on_click(move |_, _, cx| on_close(cx)),
                ),
        )
}

/// Smoothly collapsible left navigation rail (`< 680px -> 56px` over `250ms`) with spring pill.
pub fn sidebar_nav(
    viewport_width: Pixels,
    active_index: usize,
    pill_id: &'static str,
    items: impl IntoIterator<Item = AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let nav_w = px(smooth_value(
        "sidebar-width",
        f32::from(sidebar_width(viewport_width)),
        Duration::from_millis(250),
        window,
        cx,
    ));
    let pill_color = cx.theme().sidebar_accent;
    let pill_radius = f32::from(cx.theme().radius);

    let list = v_flex()
        .relative()
        .gap_1()
        .child(
            canvas(
                move |_, window, cx| {
                    let step = rems(2.5).to_pixels(window.rem_size());
                    smooth_spring(pill_id, step * active_index as f32, window, cx)
                },
                move |bounds, y, window, _| {
                    let pill_h = rems(2.25).to_pixels(window.rem_size());
                    let pill = Bounds::new(
                        point(bounds.origin.x, bounds.origin.y + y),
                        size(bounds.size.width, pill_h),
                    );
                    paint_fill(pill, pill_color, pill_radius, window);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .children(items);

    v_flex()
        .id("navigation")
        .w(nav_w)
        .h_full()
        .flex_shrink_0()
        .bg(cx.theme().sidebar)
        .p_2()
        .child(list)
}

/// Single navigation row; selected items force `transparent` hover/press fills so the
/// spring indicator capsule never gets double-painted.
pub fn nav_item(
    id: impl Into<ElementId>,
    label: &'static str,
    icon: AnyElement,
    compact: bool,
    selected: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let id: ElementId = id.into();
    let radius = f32::from(cx.theme().radius);
    let hover_fill = if selected {
        cx.theme().transparent
    } else {
        cx.theme().sidebar_accent.opacity(0.65)
    };
    let press_fill = if selected {
        cx.theme().transparent
    } else {
        cx.theme().sidebar_accent
    };
    let text_color = if selected {
        cx.theme().sidebar_accent_foreground
    } else {
        cx.theme().sidebar_foreground
    };

    let base = h_flex()
        .id(id.clone())
        .relative()
        .w_full()
        .h_9()
        .flex_shrink_0()
        .items_center()
        .when(compact, |d| d.justify_center())
        .when(!compact, |d| d.justify_start().px_2p5().gap_2p5())
        .focusable()
        .tab_stop(true)
        .role(Role::Button)
        .aria_label(label)
        .aria_selected(selected);

    let cb = std::rc::Rc::new(on_click);
    let click_cb = cb.clone();
    let key_cb = cb;

    pointer_feedback((id, "nav-fb"), base, hover_fill, press_fill, radius)
        .child(icon)
        .when(!compact, |d| {
            d.child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(text_color)
                    .child(label),
            )
        })
        .on_click(move |_, window, cx| click_cb(window, cx))
        .on_key_down(move |e: &KeyDownEvent, window, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                cx.stop_propagation();
                key_cb(window, cx);
            }
        })
}

/// Top-level page header: primary title at fixed coordinates (`px_6().pt_2().pb_3()`).
pub fn page_header(title: &'static str, extra: Option<AnyElement>, cx: &App) -> Div {
    v_flex()
        .flex_shrink_0()
        .bg(cx.theme().title_bar)
        .px_6()
        .pt_2()
        .pb_3()
        .gap_3()
        .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(title))
        .when_some(extra, |d, el| d.child(el))
}

/// Drill-down breadcrumb header: keeps `parent_title` in identical coordinates (no left
/// back arrow) and slides `> child_title` in from `-20px` over `260ms ease_out_cubic`.
pub fn subpage_breadcrumb_header(
    parent_title: &'static str,
    child_title: &'static str,
    subpage_key: &'static str,
    on_back: impl Fn(&mut Window, &mut App) + 'static,
    extra: Option<AnyElement>,
    cx: &App,
) -> Div {
    let muted = cx.theme().muted_foreground;
    let fg = cx.theme().foreground;
    let cb = std::rc::Rc::new(on_back);
    let click_cb = cb.clone();
    let key_cb = cb;

    let back = div()
        .id("subpage-back")
        .text_xl()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(muted)
        .hover(move |s| s.text_color(fg))
        .focusable()
        .tab_stop(true)
        .role(Role::Button)
        .on_click(move |_, window, cx| click_cb(window, cx))
        .on_key_down(move |e: &KeyDownEvent, window, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                cx.stop_propagation();
                key_cb(window, cx);
            }
        })
        .child(parent_title);

    let crumb = h_flex()
        .relative()
        .items_center()
        .gap_3()
        .child(
            h_flex()
                .items_center()
                .justify_center()
                .pt(px(1.))
                .child(chevron_right(muted)),
        )
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(child_title),
        )
        .with_animation(
            SharedString::from(format!("subpage-crumb-{subpage_key}")),
            Animation::new(Duration::from_millis(260)).with_easing(ease_out_cubic),
            |d, t| d.opacity(t).left(px(-20. * (1. - t))),
        );

    v_flex()
        .flex_shrink_0()
        .bg(cx.theme().title_bar)
        .px_6()
        .pt_2()
        .pb_3()
        .gap_3()
        .child(h_flex().items_center().gap_3().child(back).child(crumb))
        .when_some(extra, |d, el| d.child(el))
}

/// Destructive confirmation modal: borderless `popover` + `radius_lg` + `shadow_xl`
/// with synced overlay fade (`250ms` enter / `180ms` non-blocking exit).
pub fn modal_dialog(
    id: &'static str,
    open: bool,
    content: Div,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let alpha = smooth_value(
        (ElementId::from(id), "modal-vis"),
        if open { 1. } else { 0. },
        Duration::from_millis(if open { 250 } else { 180 }),
        window,
        cx,
    );
    if !open && alpha <= 0.005 {
        return div().into_any_element();
    }
    let radius = f32::from(cx.theme().radius_lg);
    let overlay = cx.theme().overlay;
    div()
        .id(id)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .when(open, |d| d.occlude())
        .p_5()
        .flex()
        .items_center()
        .justify_center()
        .bg(overlay.opacity(alpha))
        .child(
            v_flex()
                .id((ElementId::from(id), "body"))
                .relative()
                .w_full()
                .max_w(rems(24.))
                .p_5()
                .opacity(alpha)
                .top(px(16. * (1. - alpha)))
                .text_color(cx.theme().popover_foreground)
                .rounded(cx.theme().radius_lg)
                .contour_fill(cx.theme().popover, radius)
                .shadow_xl()
                .child(content),
        )
        .into_any_element()
}

/// Inline status banner with `210ms` `+8px` entrance and `160ms` fade-out.
pub fn status_banner(
    id: &'static str,
    visible: bool,
    danger: bool,
    message: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let alpha = smooth_value(
        (ElementId::from(id), "banner-vis"),
        if visible { 1. } else { 0. },
        Duration::from_millis(if visible { 210 } else { 160 }),
        window,
        cx,
    );
    if !visible && alpha <= 0.005 {
        return div().into_any_element();
    }
    let radius = f32::from(cx.theme().radius_lg);
    let fg = if danger {
        cx.theme().danger
    } else {
        cx.theme().foreground
    };
    div()
        .id(id)
        .relative()
        .w_full()
        .px_3p5()
        .py_2()
        .opacity(alpha)
        .top(px(8. * (1. - alpha)))
        .text_xs()
        .text_color(fg)
        .contour(Some(cx.theme().group_box), Some(cx.theme().border), radius)
        .child(message)
        .into_any_element()
}

/// Auto-dismissing bottom-center floating Toast (`200ms` enter / `160ms` exit) for post-action feedback.
#[derive(Clone)]
pub struct Toast {
    pub text: String,
    pub is_error: bool,
    pub seq: u64,
    pub closing: bool,
}

pub fn floating_toast(toast: &Toast, cx: &App) -> AnyElement {
    let radius = f32::from(cx.theme().radius_lg);
    let dot_color = if toast.is_error {
        cx.theme().danger
    } else {
        cx.theme().primary
    };
    let card = h_flex()
        .relative()
        .items_center()
        .gap_2()
        .px_3p5()
        .py_2()
        .max_w(px(440.))
        .rounded(cx.theme().radius_lg)
        .contour(
            Some(cx.theme().popover),
            Some(cx.theme().border),
            radius,
        )
        .shadow_md()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    window.paint_quad(fill(bounds, dot_color).corner_radii(px(4.)));
                },
            )
            .size(px(8.))
            .flex_shrink_0(),
        )
        .child(
            div()
                .min_w_0()
                .text_sm()
                .text_color(cx.theme().popover_foreground)
                .child(toast.text.clone()),
        );

    let animated = if toast.closing {
        card.with_animation(
            SharedString::from(format!("toast-out-{}", toast.seq)),
            Animation::new(Duration::from_millis(160)).with_easing(ease_in_out_cubic),
            |d, t| d.opacity(1. - t).top(px(6. * t)),
        )
    } else {
        card.with_animation(
            SharedString::from(format!("toast-in-{}", toast.seq)),
            Animation::new(Duration::from_millis(200)).with_easing(ease_out_cubic),
            |d, t| d.opacity(t).top(px(10. * (1. - t))),
        )
    };

    deferred(
        div()
            .absolute()
            .bottom(px(20.))
            .left_0()
            .w_full()
            .flex()
            .justify_center()
            .child(animated),
    )
    .with_priority(4)
    .into_any_element()
}
