# Window Integration, Dependencies & Color Tokens

Canonical implementation templates: [examples/shell.rs](../examples/shell.rs) and [examples/theme.rs](../examples/theme.rs).

## 2. Window & System Integration

### 2.1 DWM Material & Window Attributes

When `WS_EX_NOREDIRECTIONBITMAP` is set in `GWL_EXSTYLE`, window initialization MUST configure these Win32 / DWM attributes:

| Setting | Windows API / Attribute | Requirement |
| :--- | :--- | :--- |
| System backdrop | `DWMWA_SYSTEMBACKDROP_TYPE` / `DwmExtendFrameIntoClientArea` | Set `DWMSBT_MAINWINDOW`; pass `MARGINS { -1, -1, -1, -1 }` so Mica spans titlebar and client area |
| Window corner shape | `DWMWA_WINDOW_CORNER_PREFERENCE` | Set `DWMWCP_ROUND` |
| Immersive dark mode | `DWMWA_USE_IMMERSIVE_DARK_MODE` | Sync with active theme (`1` dark, `0` light) |
| Strip native sysmenu | Remove `WS_SYSMENU` from `GWL_STYLE` | Apply via `SetWindowPos(..., SWP_FRAMECHANGED \| SWP_NOMOVE \| SWP_NOSIZE \| SWP_NOZORDER \| SWP_NOACTIVATE)` so native `─ □ ×` chrome never overlaps custom titlebar |

**Minimum window size guardrails (MUST)**:
Set `window_min_size` in `WindowOptions` and clamp restored/persisted bounds to at least:
- Standard desktop control panel: `540x460`
- Compact tool main window: `560x240`
- Standalone settings window: `600x460`

### 2.2 Custom Titlebar

- Structure: `TitleBar::new().border_b_0().bg(cx.theme().transparent)`.
- App title: `text_xs()`, `FontWeight::MEDIUM`, color `cx.theme().muted_foreground`. NEVER append stack or build suffixes (e.g., `· Rust`, `GPUI`).

### 2.3 Base Theme Flags (`Theme::update`)

In `theme.rs`, `Theme::update` MUST set these baseline fields:

| Field | Required Value | Purpose |
| :--- | :--- | :--- |
| `theme.font_family` | `"Microsoft YaHei UI".into()` | Default UI font family |
| `theme.font_size` | `px(16.)` | Root `1rem` scale |
| `theme.radius` | `px(5.)` | Standard control corner radius |
| `theme.radius_lg` | `px(10.)` | Container / card / dialog corner radius |
| `theme.shadow` | `true` | Enable elevation shadow system |
| `theme.focus_ring` | `false` | Disable default library ring; rendered via custom vector `focus_ring_layer` |

### 2.4 Minimal Cargo Dependencies & Win32 Features

New projects MUST enable these core dependencies and minimal Windows API features:

```toml
gpui-kit = { version = "0.11", default-features = false, features = ["component", "assets"] }
raw-window-handle = "0.6"
windows-sys = { version = "0.59", features = [
    "Win32_Foundation",
    "Win32_Graphics_Dwm",
    "Win32_UI_Controls",
    "Win32_UI_WindowsAndMessaging",
] }

[dev-dependencies]
gpui-kit = { version = "0.11", default-features = false, features = ["component", "assets", "test-support"] }
```

---

## 3. Colors & Surface Hierarchy

### 3.1 Token Isolation

- NEVER invoke `rgb(...)`, `rgba(...)`, or `hsla(...)` outside `theme.rs` and pure static constant modules (enforced by `COLOR_LITERAL` in [scripts/audit.ps1](../scripts/audit.ps1)).
- Hover, active, disabled, selected, and focus state fills MUST derive from `cx.theme()` tokens using `.opacity(...)` / `.blend(...)`.

### 3.2 Surface & Interactive Token Palette

`theme.rs` MUST define both Mica-enabled and opaque fallback colors:

| Token | Dark Mica | Dark Fallback | Light Mica | Light Fallback | Surface Role |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `background` | `#00000000` | `#202020` | `#00000000` | `#f3f3f3` | Root window canvas |
| `background` (optional OLED dark) | `#00000078` | `#0a0a0a` | — | — | Pure-black dark mode root |
| `sidebar` / `title_bar` | `#00000000` | `#1c1c1c` | `#00000000` | `#eeeeee` | Sidebar nav & titlebar (`title_bar_border` always `#00000000`) |
| `group_box` | `#ffffff0d` | `#2b2b2b` | `#ffffffb8` | `#ffffff` | Settings card tile fill |
| `popover` | `#2c2c2c` | `#2c2c2c` | `#f9f9f9` | `#f9f9f9` | Dropdown popup & modal panel (OLED dark `#16181c`) |
| `button` / `secondary` | `#ffffff14` | `#ffffff14` | `#ffffffe0` | `#ffffffe0` | Control resting fill |
| `button_hover` / `secondary_hover` | `#ffffff1d` | `#ffffff1d` | `#fffffff4` | `#fffffff4` | Control hover fill |
| `button_active` / `secondary_active` | `#ffffff0c` | `#ffffff0c` | `#f2f2f2e0` | `#f2f2f2e0` | Control pressed fill |
| `accent` | `#ffffff0f` | `#ffffff0f` | `#0000000c` | `#0000000c` | Row hover (usually `opacity(0.65)`), row press, active selection |
| `foreground` | `#f5f5f5` | `#f5f5f5` | `#1a1a1a` | `#1a1a1a` | Body text, headings, off-switch border base |
| `muted_foreground` | `#a3a3a3` | `#a3a3a3` | `#5c5c5c` | `#5c5c5c` | Section headings, descriptions, default icons |
| `border` | `#ffffff16`..`#ffffff18` | `#ffffff16`..`#ffffff18` | `#00000016`..`#00000018` | `#00000016`..`#00000018` | Popover outline, card hairlines (`opacity(0.65)`) |
| `input` | `#ffffff26` | `#ffffff26` | `#00000024` | `#00000024` | Input border base token |
| `overlay` | `#00000078` | `#00000078` | `#00000050` | `#00000050` | Modal backdrop scrim |
| `switch` | `#ffffff26` | `#ffffff26` | `#00000028` | `#00000028` | Default switch track token |
| `switch_thumb` | `#ffffff` | `#ffffff` | `#ffffff` | `#ffffff` | Active switch thumb, dark highlight base |

### 3.3 Accent, Danger & Contrast Constraints

- **Brand accent**: `primary`, `primary_hover`, `primary_active`, `slider_bar`, `progress_bar`, and `ring` MAY be customized per app, with contrast verified independently in dark and light modes.
- **Adaptive button foreground**: For bright accents, pick dark (`#1a1a1a`) or light (`#ffffff`) `primary_foreground` / `button_primary_foreground` to satisfy WCAG AA (`>= 4.5:1`). Maintain three text tiers: `foreground`, `muted_foreground`, and disabled (`opacity(0.45)`).
- **One primary action per view**: Allow at most ONE filled `primary_ring_button` per view or modal; sibling actions use neutral secondary buttons.
- **Contrast & non-color cues**: Non-disabled body copy MUST achieve `>= 4.5:1` WCAG AA; control-identifying boundaries (inputs, off-state switch border, focus rings, standalone icons) MUST achieve `>= 3.0:1` WCAG 1.4.11 (decorative Preset B `HighlightRing` on filled buttons with passing `>= 4.5:1` text and hover/focus states is exempt). NEVER encode status by color alone—pair with icon, label, or underline.
- **Danger tokens**: Fixed to `#d13438` / `#be2b2f` / `#a52226` (dark), `#c42b1c` / `#b02315` / `#9a1d11` (light), foreground `#ffffff`.
