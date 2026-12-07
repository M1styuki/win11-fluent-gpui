# GPUI Rendering Bans, Verification & Extension Rules

## 8. Implementation Constraints & Acceptance Gates

### 8.1 GPUI Rendering Prohibitions

| Prohibited Pattern | Mandatory Replacement |
| :--- | :--- |
| `.border_t_1()` / `.border_b_1()` etc. combined with `.rounded*(...)` | Use `ContinuousCorners` or full closed borders |
| `.bg(...) + .rounded*(...)`, `fill(...).corner_radii(...)`, or `.overflow_hidden()` clipping on regular rounded rects | Use `ContinuousCorners` / `paint_fill_corners`; `.rounded*(...)` is ONLY for backgroundless `.shadow_*()` outer frames or geometric pills/circles |
| `ButtonCustomVariant::color` for opaque button backgrounds | Strip background with `ButtonCustomVariant::new(cx).foreground(fg)` + `ButtonRounded::None`, painted via the 5-step stack |
| Unidirectional top highlight fading to `opacity(0.0)` | Maintain closed full-perimeter Preset B gradient (§4.3) |
| `std::thread::sleep` in UI/animation tests | Advance `window.executor().advance_clock(Duration::from_millis(...))` and trigger redraw |
| `show: false` + raw Win32 `ShowWindow` without activating via GPUI | Call `window.activate_window()` after DWM/Mica init to commit geometry bounds and activate |

### 8.2 Automated Acceptance Gates

Every release MUST pass all 6 gates (gates 1, 2, 3, 6 and the `ShowWindow` check are enforced automatically by `pwsh -NoProfile -File "<skill_dir>\scripts\audit.ps1" -SrcDir <src_or_ui_dir>`):

1. **Color isolation (`COLOR_LITERAL`)**: Zero `\b(rgb|rgba|hsla)\s*\(` hits in `.rs` UI sources outside `theme.rs` (or pure static constant files).
2. **Continuous corner & highlight integrity (`QUAD_CORNERS`, `BG_WITH_ROUNDED`, `ROUNDED_SINGLE_SIDE_BORDER`, `HIGHLIGHT_FADE_TO_ZERO`)**: Zero `paint_quad(...).corner_radii(corners)`, `.bg(...) + .rounded*(...)`, `.rounded*(...) + single-side border`, or `opacity(0.0)` highlight fades.
3. **Control wrapping & hygiene (`BUTTON_CUSTOM_COLOR`, `BUTTON_DEFAULT_VARIANT`, `SELECT_FIT_SELECTED`, `CONTROLS_DEAD_CODE`)**: Zero `ButtonCustomVariant::color`, default `Button::new` fill variants (titlebar `.ghost()` exempt), `SelectWidth::FitSelected`, or `#[allow(dead_code)]` inside `controls/`.
4. **Formatting**: `cargo fmt --check` (or `cargo fmt --all -- --check`) exits `0`.
5. **Tests**: `cargo test --locked` passes completely without skipped or weakened assertions.
6. **Virtual clock & responsive coverage (`THREAD_SLEEP_IN_UI_TEST`)**: Zero `thread::sleep` in `VisualTestContext` / `TestAppContext` tests; test coverage across both wide desktop and `< 680px` collapsed widths plus conditional-expand interaction.

### 8.3 Pre-Compile Visual Preview Protocol

- **Trigger (MUST)**: Before editing/compiling Rust for new views or controls, layout changes, or visual tweaks (radii, stroke/highlight widths, tile gaps, color tokens, CAD insets, hover/motion behavior), generate a standalone interactive HTML/Canvas preview and obtain user confirmation.
- **Preview fidelity**: Render corners using the exact §4.2 cubic Bézier `ContinuousCorners` and `offset_radius` formulas (NEVER substitute CSS `border-radius`), with Dark/Light Mica + Fallback toggles, 1x interaction, and 3x–4x detail zoom.
- **Exemptions**: Pure logic changes, non-visual bug fixes, routine additions reusing existing primitives, or explicit user command to modify & build directly.

### 8.4 Worst-Case Data & Keyboard Closure

- **Stress data**: Guard against long unbreakable paths/URLs/emails, `+30%` l10n expansion, `0 / 1 / 1000+` row counts (empty state, single row, lazy/virtualized list), `< 680px` reflow, and high-DPI scaling; every `ellipsis` string MUST expose full text via Tooltip or detail view.
- **Keyboard & focus**: Non-pointer inputs MUST expose keyboard control (sliders via arrow keys, WCAG 2.5.7); `Esc` unwinds strictly top-down (`Tooltip -> Menu -> Modal`); modals trap focus and background clicks and restore trigger focus on close; decorative layers MUST NOT intercept pointer events.

---

## 9. Extension Derivation Rules (Unlisted Components)

When designing a component or view not explicitly itemized in §§2–7, derive it strictly from these 6 rules:
1. **Container**: Group settings inside `card_rows` (`1.5px` gap, `10px` outer `ContinuousCorners`); read-only info panels use `.rounded(radius_lg).shadow_xs().contour_fill(group_box, f32::from(radius_lg))`.
2. **Sizing & radius**: Right-side row controls align to `h_8()` (`32px`, track controls `28px`) with `cx.theme().radius` (`5px`); nested micro-controls compute `offset_radius(outer, inset)`.
3. **Pointer feedback**: All interactive surfaces use `pointer_feedback` / `pointer_feedback_corners` (`160ms` hover / `110ms` press); zero abrupt snaps.
4. **Contour separation**: Resting state follows `contour_fill` -> `pointer_feedback` -> `ring_highlight`; overlay `1px` `focus_ring_layer` over `130..220ms` ONLY on focus, edit, or open state.
5. **Layering & motion**: Embedded subpages use `slide_entrance(..., -14.)`; lightweight popups use `popover + 1px border + shadow_md()`; blocking confirms use borderless `popover + shadow_xl() + overlay`.
6. **Accessibility parity**: Custom `canvas` / `div` interactive widgets MUST implement `Role`, `focusable()`, `tab_stop(true)`, `aria_label`, and `Enter` / `Space` / `Esc` handling.
