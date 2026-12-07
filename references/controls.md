# Controls & Feedback Matrix

Canonical implementation templates: [examples/controls_primitives.rs](../examples/controls_primitives.rs), [examples/dropdown.rs](../examples/dropdown.rs), and [examples/inputs_stepper.rs](../examples/inputs_stepper.rs).

## 6.1 Buttons

- **Dimensions**: Standard / Primary / Danger buttons: `h_8()` (`32px`), min width `rems(4.375)..rems(4.5)`, `px_3()..px_3p5()`, `.text_sm().font_weight(FontWeight::MEDIUM)`. Inline micro-buttons: `h_7()` (`28px`), `px_2p5()`.
- **Wrapping (MUST)**: Follow the §4.4 5-step paint order. When reusing `gpui_kit::component::button::Button`, NEVER call `.secondary()` / `.primary()` / `.danger()` / `.ghost()` / `.outline()` / `.shadow_2xs()`; apply `.custom(ButtonCustomVariant::new(cx).foreground(fg)).rounded(ButtonRounded::None)` inside `ring_button` / `primary_ring_button` / `danger_ring_button` / `ghost_button` (titlebar edge-flush `.ghost()` window buttons are exempt).
- **Accessibility & disabled**: Set `.focusable().tab_stop(true).role(Role::Button).aria_label(...)`; handle click + `Enter` / `Space`. Apply `opacity(0.45)` on the outer wrapper when disabled (never duplicate `.disabled(true)` inside), omit `pointer_feedback`, and block callbacks.

| State | Secondary Fill | Highlight | Text Color | Opacity |
| :--- | :--- | :--- | :--- | :--- |
| Resting | `cx.theme().button` | `HighlightRing` (§4.3) | `cx.theme().button_foreground` | `1.0` |
| Hover | `cx.theme().secondary_hover` (`160ms`) | `HighlightRing` | `cx.theme().button_foreground` | `1.0` |
| Active | `cx.theme().secondary_active` (`110ms`) | `HighlightRing` | `cx.theme().button_foreground` | `1.0` |
| Disabled | `cx.theme().button` | `HighlightRing` | `cx.theme().button_foreground` | `0.45` |

## 6.2 Dropdowns

- **Trigger**: `h_8()` (`32px`), `px_2p5()`, `gap_2()`, radius `cx.theme().radius` (`5px`), built via 5-step paint order; `TRIGGER_LABEL_INSET = 56.`.
- **Equal-width strategy (`resolve_equal_select_width`)**:
  - Floor CJK glyph width at `14.5px` and multiply string width by `1.06` safety factor.
  - Enforce `SelectWidth::Fit(max)` everywhere (NEVER `SelectWidth::FitSelected`): `min = 84.0_f32.min(max)`, `w = (widest_option + TRIGGER_LABEL_INSET).clamp(min, max)` so trigger and popup match widths cleanly.
- **Chevron**: `animated_chevron` (`size(px(14.))`, `1.35px` stroke), rotates `180°` over `140ms` on open.
- **Popup menu**: Height capped by viewport and `300px` (`rems(21.)`); outer frame `.rounded(cx.theme().radius_lg).contour(Some(popover), Some(border), popup_radius).shadow_md()`; `MENU_PADDING = 5.`; row height `28px..30px`, row gap `3px`, trigger gap `4px..7px`, option radius `offset_radius(popup_radius, 5.)` (`≈ 5.56px`).
- **Open/close & empty state**: While open, trigger skips `pointer_feedback` and reveals `1px` `focus_ring_layer` over `130ms`. Menu opens in `130ms ease_out_curve` (`max_h 28% -> 100%` + `±10px`) and closes non-blockingly in `100ms ease_in_out_cubic` (`max_h 100% -> 75%` + `0 -> ∓6px`). Empty option lists render `opacity(0.45)` and disable opening.
- **Strict 3-state option separation**:
  1. **Selected**: Indicated ONLY by a `primary` checkmark in a fixed right `14x14px` slot (reserved on unselected rows too).
  2. **Highlighted (`active_index`)**: Shared by pointer hover and arrow keys; painted with single-layer `contour_fill(accent, option_radius)` (do NOT stack `pointer_feedback`); non-highlighted rows attach `pointer_feedback(..., accent.opacity(0.65), accent, option_radius)`.
  3. **Keyboard focus**: When opened via keyboard or navigated with `Up`/`Down` without pointer takeover, add `1.0px` `focus_ring_layer(cx.theme().ring, option_radius)`.
- **Interaction**: Auto-flip up/down + `.snap_to_window()`; `Space`/`Enter`/`Up`/`Down` opens, arrows move, `Enter`/`Space` commits, `Esc`/`Tab`/outside click closes; truncated labels expose Tooltip.

## 6.3 Switch (`win11_switch`)

- **Geometry**: Fixed `40x20px` (`radius = 10px`); thumb diameter `12px`, `4px` edge pad, `16px` travel. Hover MUST NOT resize thumb; holding active stretches thumb along track `12px -> 15.5px` (`110ms`); slide transition `190ms smooth_value` (zero bounce).
- **Accessibility**: `Role::Switch`, `aria_selected(on)`, `aria_label(...)`, click + `Space` / `Enter`.

| State | Track Fill | Track Border | Thumb Fill | Thumb Position / Shape |
| :--- | :--- | :--- | :--- | :--- |
| Off · Resting | `transparent` | `1.1px` `foreground.opacity(0.62)` | `muted_foreground` | Left (`x = pad`) |
| Off · Hover | `accent` (`130ms`) | `1.1px` `foreground.opacity(0.80)` | `foreground.opacity(0.85)` | Left (`x = pad`) |
| Off · Pressed | `secondary_active` (`90ms`) | `1.1px` `foreground.opacity(0.80)` | `foreground.opacity(0.85)` | Left (`x = pad`), `12 -> 15.5px` |
| On · Resting | `primary` (`190ms`) | Matches fill (`primary`) | `switch_thumb` | Right (`x = pad + travel`) |
| On · Hover / Active | `primary_hover` / `primary_active` | Matches current fill | `switch_thumb` | Anchored right, `12 -> 15.5px` |
| Disabled | Keep active/off style | Keep active/off style | Keep active/off style | Whole control fades to `opacity(0.45)` (`150ms`) |

## 6.4 Number Stepper (`number_stepper`)

- **Geometry**: Frame `w(rems(8.125)).h_8().pr(px(3.))` (`130x32px`), `5px` radius, 5-step paint order (`160ms` hover when unfocused, `focus_ring_layer(130ms)`). Embed borderless input `.appearance(false).p_0().pl_2p5()` left; two `26x26px` up/down micro-buttons right (`3px` three-side inset, hit radius `offset_radius(radius, 3.) ≈ 2.34px`).
- **Behavior**: Holding `+`/`-` past `500ms` repeats every `65ms`; focused state supports `Up`/`Down` and scroll wheel `±1`; clamp to min/max/step on blur or submit.

## 6.5 Text Inputs, Numeric Inputs & Sliders

- **Text inputs (`ring_input` / `ring_textarea`)**: NEVER render bare `gpui_kit::Input` / `Textarea`. Embed with `.appearance(false).p_0()` inside `ring_input` (`h_8()`, `px_2p5()`) or `ring_textarea` (`p_2()`), using the 5-step paint order; clear button radius `offset_radius(radius, 3.)`. In toolbars, reserve space for `placeholder`, icon, padding, and clear button and wrap cleanly via `flex_wrap()`.
- **Custom numeric text (`number_text`)**: `32px` standalone height, `28px` beside sliders, 5-step paint order; supports `Enter`/`Esc`/`Ctrl+A`/`Ctrl+V`/`Backspace`/`Delete`/arrows/`Home`/`End` (+ `Shift` selection).
- **Slider (`win11_slider`)**: NEVER use default `gpui_kit::Slider`. Use `28px` hit row (`pointer_feedback` radius `cx.theme().radius`), `TRACK_INSET = 8..10px`, `6px` track (`3px` radius, base `slider_bar.opacity(0.22)`, active `slider_bar`), concentric thumb (`8px` halo `slider_bar.opacity(0.65)`, `5.5px` core expanding to `6.5px` over `160ms` on hover/drag with `slider_thumb`). Track click slides in `190ms`; switch to `0ms` 1:1 tracking ONLY once `MouseMove` dragging starts (never on initial `MouseDown`). Expose `Role::Slider` + 4-way arrow stepping.

## 6.6 Sidebar Navigation

- Auto-collapse below `px(680.)` to `px(56.)` centered icons + Tooltips; expand at `>= px(680.)` to `px(148.)` (`px_2p5().gap_2()`, single-line ellipsis), width transition `200ms`.
- Active indicator pill driven by `smooth_spring` (`h(rems(2.25))`, row step `rems(2.5)`, radius `cx.theme().radius`, fill `cx.theme().sidebar_accent`).
- Selected item `hover_fill` and `press_fill` MUST be `cx.theme().transparent`; unselected hover uses `sidebar_accent.opacity(0.65)`. Icons: `18x18px`, `1.5px` stroke (`primary` active, `muted_foreground` inactive).

## 6.7 Subpages & Breadcrumbs

- Always enter from §5.4 `navigation_row`. NEVER place a standalone "Close" button at the bottom of a subpage (return via parent breadcrumb click, `Esc`, or sidebar nav).
- **Header stability**: Keep parent title coordinates fixed on drill-down (NEVER prepend a back-arrow button). Keep `text_xl().font_weight(FontWeight::SEMIBOLD)` and switch color to `muted_foreground` (`foreground` on hover), separated by `chevron_right` (`10x14px`, `1.35px`, `gap_3()`, `.pt(px(1.))`).
- **Transitions**: Breadcrumb slides in `210ms ease_out_curve` from `-12px`; subpage content slides in `220ms ease_out_curve` from `-14px` and returns in `180ms ease_out_curve` from `+12px`.

## 6.8 Modals

- Reserve exclusively for irreversible destructive confirmations or blocking multi-step decisions; use §6.7 subpages for routine settings.
- Scrim: `bg(cx.theme().overlay.opacity(alpha)).p_5()` (pass target `alpha` directly). Panel: `cx.theme().popover`, `cx.theme().radius_lg`, **no border**, `.shadow_xl()`. Enter `220ms` scrim / `250ms ease_out_curve` panel (`+8px` rise); exit `180ms` non-blocking fade.

## 6.9 Five-Tier Feedback Matrix & Copywriting

| Tier | When to Use | Lifecycle & Rules | Prohibited Usage |
| :--- | :--- | :--- | :--- |
| **Tooltip** | Icon-only buttons, truncated text, non-obvious terms, shortcut hints | Hover trigger (`400..600ms` first hover in toolbar group, `0ms` across siblings, reset on leave), `1..2` sentences | NEVER attach to self-labeled switches, standard text buttons, steppers, or untruncated dropdowns |
| **Toast** | Immediate confirmation of completed actions | Centered floating bottom overlay (`floating_toast`, zero layout space); auto-dismiss `3.0s` info / `4.5s` error (pause on hover/focus); `>= 5s` or persistent if carrying Undo; `200ms` in / `160ms` out | NEVER put one-off success confirmations in permanent in-flow `Alert` banners |
| **Inline Error** | Specific field or parameter validation failure | Rendered directly beneath offending input/card; clears immediately when valid | NEVER show only a transient Toast without identifying the failing field |
| **Inline Alert** | Persistent system state, hardware limits, background loading, actionable block | In-flow page or card banner; clears only when condition resolves | NEVER use for transient success messages |
| **Modal** | Irreversible destructive confirm or blocking decision | Centered scrim blocking background clicks & focus until resolved | NEVER interrupt routine save or toggle actions |

**Copy rules**: Use verb-first button labels (NEVER `"OK"`/`"Yes"`/`"No"` or `"确定"`/`"是"`/`"否"`); phrase switch labels for the ON state (no double negatives); prefer immediate execution + Undo Toast for reversible deletes; name exact object and action in irreversible modal titles; include concrete recovery steps in errors without `!`; explain purpose + next CTA in empty states.
