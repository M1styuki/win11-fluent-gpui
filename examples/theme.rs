use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Hsla, Window, WindowAppearance, px, rgb, rgba};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{
        DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea,
        DwmSetWindowAttribute,
    },
    UI::{
        Controls::MARGINS,
        WindowsAndMessaging::{
            GWL_EXSTYLE, GWL_STYLE, GetWindowLongW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
            SWP_NOSIZE, SWP_NOZORDER, SetWindowLongW, SetWindowPos, WS_EX_NOREDIRECTIONBITMAP,
            WS_SYSMENU,
        },
    },
};

#[inline]
fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

#[inline]
fn a(hex: u32) -> Hsla {
    rgba(hex).into()
}

fn hwnd(window: &Window) -> Option<HWND> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
        _ => None,
    }
}

pub fn set_caption_dark(window: &Window, dark: bool) {
    if let Some(hwnd) = hwnd(window) {
        let value = i32::from(dark);
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                std::ptr::from_ref(&value).cast(),
                size_of_val(&value) as u32,
            );
        }
    }
}

pub fn enable_mica(window: &Window) -> bool {
    let Some(hwnd) = hwnd(window) else {
        return false;
    };
    let margins = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };
    unsafe {
        if GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP == 0
            || DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE as u32,
                std::ptr::from_ref(&DWMSBT_MAINWINDOW).cast(),
                size_of_val(&DWMSBT_MAINWINDOW) as u32,
            ) < 0
            || DwmExtendFrameIntoClientArea(hwnd, &margins) < 0
        {
            return false;
        }
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        SetWindowLongW(hwnd, GWL_STYLE, (style & !WS_SYSMENU) as i32);
        let round = DWMWCP_ROUND as u32;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            std::ptr::from_ref(&round).cast(),
            size_of_val(&round) as u32,
        );
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        true
    }
}

pub fn is_system_light(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Light | WindowAppearance::VibrantLight
    )
}

pub fn sync_theme(window: Option<&mut Window>, light: bool, has_mica: bool, cx: &mut App) {
    let mode = if light {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    if Theme::global(cx).mode != mode {
        Theme::change(mode, None, cx);
    }

    Theme::update(cx, |theme| {
        theme.font_family = "Microsoft YaHei UI".into();
        theme.font_size = px(16.);
        theme.radius = px(5.);
        theme.radius_lg = px(10.);
        theme.shadow = true;
        theme.focus_ring = false;

        if light {
            theme.colors.background = if has_mica { a(0x00000000) } else { c(0xf3f3f3) };
            theme.colors.foreground = c(0x1a1a1a);
            theme.colors.muted = c(0xeaeaea);
            theme.colors.muted_foreground = c(0x5c5c5c);
            theme.colors.group_box = if has_mica { a(0xffffffb8) } else { c(0xffffff) };
            theme.colors.group_box_foreground = c(0x1a1a1a);
            theme.colors.popover = c(0xf9f9f9);
            theme.colors.popover_foreground = c(0x1a1a1a);
            theme.colors.sidebar = if has_mica { a(0x00000000) } else { c(0xeeeeee) };
            theme.colors.sidebar_foreground = c(0x1a1a1a);
            theme.colors.sidebar_accent = a(0x0000000e);
            theme.colors.sidebar_accent_foreground = c(0x1a1a1a);
            theme.colors.sidebar_border = a(0x00000014);
            theme.colors.title_bar = if has_mica { a(0x00000000) } else { c(0xeeeeee) };
            theme.colors.title_bar_border = a(0x00000000);
            theme.colors.border = a(0x00000016);
            theme.colors.input = a(0x00000024);

            // Reference default uses #ffffff foreground for #0067c0 accent; high-luminance brand
            // accents (e.g. bright yellow/cyan) must pair a contrasting primary_foreground (>= 4.5:1).
            theme.colors.primary = c(0x0067c0);
            theme.colors.primary_hover = c(0x005fb8);
            theme.colors.primary_active = c(0x0053a1);
            theme.colors.primary_foreground = c(0xffffff);
            theme.colors.button_primary = c(0x0067c0);
            theme.colors.button_primary_hover = c(0x005fb8);
            theme.colors.button_primary_active = c(0x0053a1);
            theme.colors.button_primary_foreground = c(0xffffff);

            theme.colors.danger = c(0xc42b1c);
            theme.colors.danger_hover = c(0xb02315);
            theme.colors.danger_active = c(0x9a1d11);
            theme.colors.danger_foreground = c(0xffffff);
            theme.colors.button_danger = c(0xc42b1c);
            theme.colors.button_danger_hover = c(0xb02315);
            theme.colors.button_danger_active = c(0x9a1d11);
            theme.colors.button_danger_foreground = c(0xffffff);

            theme.colors.secondary = a(0xffffffe0);
            theme.colors.secondary_hover = a(0xfffffff4);
            theme.colors.secondary_active = a(0xf2f2f2e0);
            theme.colors.secondary_foreground = c(0x1a1a1a);
            theme.colors.button_secondary = a(0xffffffe0);
            theme.colors.button_secondary_hover = a(0xfffffff4);
            theme.colors.button_secondary_active = a(0xf2f2f2e0);
            theme.colors.button_secondary_foreground = c(0x1a1a1a);
            theme.colors.button = a(0xffffffe0);
            theme.colors.button_hover = a(0xfffffff4);
            theme.colors.button_active = a(0xf2f2f2e0);
            theme.colors.button_foreground = c(0x1a1a1a);

            theme.colors.accent = a(0x0000000c);
            theme.colors.accent_foreground = c(0x1a1a1a);
            theme.colors.ring = c(0x0067c0);
            theme.colors.slider_bar = c(0x0067c0);
            theme.colors.slider_thumb = c(0xffffff);
            theme.colors.progress_bar = c(0x0067c0);

            theme.colors.table = a(0x00000000);
            theme.colors.table_head = a(0x00000006);
            theme.colors.table_head_foreground = c(0x5c5c5c);
            theme.colors.table_hover = a(0x00000009);
            theme.colors.table_row_border = a(0x00000012);

            theme.colors.overlay = a(0x00000050);
            theme.colors.switch = a(0x00000028);
            theme.colors.switch_thumb = c(0xffffff);
            theme.colors.caret = c(0x1a1a1a);
            theme.colors.selection = a(0x0067c040);
        } else {
            theme.colors.background = if has_mica { a(0x00000000) } else { c(0x202020) };
            theme.colors.foreground = c(0xf5f5f5);
            theme.colors.muted = c(0x2b2b2b);
            theme.colors.muted_foreground = c(0xa3a3a3);
            theme.colors.group_box = if has_mica { a(0xffffff0d) } else { c(0x2b2b2b) };
            theme.colors.group_box_foreground = c(0xf5f5f5);
            theme.colors.popover = c(0x2c2c2c);
            theme.colors.popover_foreground = c(0xf5f5f5);
            theme.colors.sidebar = if has_mica { a(0x00000000) } else { c(0x1c1c1c) };
            theme.colors.sidebar_foreground = c(0xf5f5f5);
            theme.colors.sidebar_accent = a(0xffffff12);
            theme.colors.sidebar_accent_foreground = c(0xffffff);
            theme.colors.sidebar_border = a(0xffffff14);
            theme.colors.title_bar = if has_mica { a(0x00000000) } else { c(0x1c1c1c) };
            theme.colors.title_bar_border = a(0x00000000);
            theme.colors.border = a(0xffffff16);
            theme.colors.input = a(0xffffff26);

            // Reference default uses #ffffff foreground for #2892e8 accent; high-luminance brand
            // accents (e.g. bright yellow/cyan) must pair a contrasting primary_foreground (>= 4.5:1).
            theme.colors.primary = c(0x2892e8);
            theme.colors.primary_hover = c(0x3ba0f2);
            theme.colors.primary_active = c(0x1678cc);
            theme.colors.primary_foreground = c(0xffffff);
            theme.colors.button_primary = c(0x2892e8);
            theme.colors.button_primary_hover = c(0x3ba0f2);
            theme.colors.button_primary_active = c(0x1678cc);
            theme.colors.button_primary_foreground = c(0xffffff);

            theme.colors.danger = c(0xd13438);
            theme.colors.danger_hover = c(0xbe2b2f);
            theme.colors.danger_active = c(0xa52226);
            theme.colors.danger_foreground = c(0xffffff);
            theme.colors.button_danger = c(0xd13438);
            theme.colors.button_danger_hover = c(0xbe2b2f);
            theme.colors.button_danger_active = c(0xa52226);
            theme.colors.button_danger_foreground = c(0xffffff);

            theme.colors.secondary = a(0xffffff14);
            theme.colors.secondary_hover = a(0xffffff1d);
            theme.colors.secondary_active = a(0xffffff0c);
            theme.colors.secondary_foreground = c(0xf5f5f5);
            theme.colors.button_secondary = a(0xffffff14);
            theme.colors.button_secondary_hover = a(0xffffff1d);
            theme.colors.button_secondary_active = a(0xffffff0c);
            theme.colors.button_secondary_foreground = c(0xf5f5f5);
            theme.colors.button = a(0xffffff14);
            theme.colors.button_hover = a(0xffffff1d);
            theme.colors.button_active = a(0xffffff0c);
            theme.colors.button_foreground = c(0xf5f5f5);

            theme.colors.accent = a(0xffffff0f);
            theme.colors.accent_foreground = c(0xf5f5f5);
            theme.colors.ring = c(0x60cdff);
            theme.colors.slider_bar = c(0x4cc2ff);
            theme.colors.slider_thumb = c(0xffffff);
            theme.colors.progress_bar = c(0x4cc2ff);

            theme.colors.table = a(0x00000000);
            theme.colors.table_head = a(0xffffff08);
            theme.colors.table_head_foreground = c(0xa3a3a3);
            theme.colors.table_hover = a(0xffffff0a);
            theme.colors.table_row_border = a(0xffffff12);

            theme.colors.overlay = a(0x00000078);
            theme.colors.switch = a(0xffffff26);
            theme.colors.switch_thumb = c(0xffffff);
            theme.colors.caret = c(0xf5f5f5);
            theme.colors.selection = a(0x4cc2ff55);
        }
    });
    let _ = window;
}
