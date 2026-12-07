# Motion Tokens, Choreography & SmoothScroll

Canonical implementation template: [examples/motion.rs](../examples/motion.rs).

## 7.1 Timing & Easing Table

Default enter/transition curve: **`ease_out_curve`** (`cubic-bezier(0.23, 1.0, 0.32, 1.0)`), paired with `ease_in_out_cubic` for short non-blocking exits. All transitions MUST support mid-flight retargeting/interruption; active dragging and live telemetry run at `0ms` (1:1).

| Interaction | Enter / On | Exit / Off | Easing & Displacement |
| :--- | :--- | :--- | :--- |
| Pointer press (`press`) | `110ms` (switch `90ms`) | `110ms` (switch `90ms`) | `ease_out_curve` fill shift (NEVER scale buttons) |
| Pointer hover (`hover`) | `160ms` (switch `130ms`) | `160ms` (switch `130ms`) | Buttons, rows, input/stepper frames, switches |
| Disabled fade (`enabled <-> 0.45`) | `180ms` (switch `150ms`) | `180ms` (switch `150ms`) | Linear opacity fade |
| Input/stepper focus / Status bar | `130ms` / `210ms` | `160ms` (status bar) | `ease_out_curve`, status bar `+8px` |
| Floating toast (`floating_toast`) | `200ms` | `160ms` | Enter `ease_out_curve` `+10px` / Exit `ease_in_out_cubic` `+6px`; hold `3.0s` / `4.5s` error |
| Dropdown popup | `130ms` | `100ms` (non-blocking) | `ease_out_curve` `max_h(28%->100%)` `±10px` / `ease_in_out_cubic` `max_h(100%->75%)` `∓6px` |
| Slider track slide / thumb grow (`5.5->6.5px`) | `190ms` / `160ms` | `190ms` / `160ms` | Track click slide (`0ms` tracking once `MouseMove` starts) |
| Dropdown focus border / chevron / switch slide | `130ms` / `140ms` / `190ms` | `90ms` / `140ms` / `190ms` | Smooth zero-overshoot settle |
| Switch thumb press stretch (`12->15.5px`) | `110ms` | `110ms` | Anchored to right edge when On |
| Top-level page switch (`entrance`) | `190ms` | — | `ease_out_curve`, `+12px` upward rise |
| Modal panel & scrim | `250ms` (scrim `220ms`) | `180ms` (non-blocking) | `ease_out_curve`, `overlay.opacity(alpha)` + `+8px` rise |
| Sidebar collapse (`148px <-> 56px`) | `200ms` | `200ms` | Label opacity fade |
| Conditional row reveal (`expand_progress` / `reveal_row`) | `260ms` | `210ms` | `max_h(max_height * t)` + `opacity(t)` + `-8px * (1 - t)` |
| Subpage drill-in / return (`slide_entrance` / `slide_return`) | `220ms` | `180ms` | `ease_out_curve`: `-14px` in / `+12px` back (breadcrumb `210ms` `-12px`) |
| Sidebar active pill | Spring | Spring | `smooth_spring` (`220ms`, damping `1.0` critical zero-bounce) |

## 7.2 Conditional Reveal Lifecycle

Rows toggled by a parent switch MUST remain mounted whenever `expanded || progress > 0.001` (NEVER unmount on `expanded == false` alone), ensuring collapse animations complete and hit targets activate cleanly upon expand.

## 7.3 Mouse-Wheel `SmoothScroll`

- Bypass precision trackpads (`event.delta.precise() == true`) and Windows disabled-animation mode (`SPI_GETCLIENTAREAANIMATION == 0`).
- Frame integration: `alpha = 1. - (-12. * dt).exp()` (`dt` clamped to `[0.001, 0.05]` s); snap to target and stop frame ticks when `|target - current| < 0.5px`.
- Always call `.reset()` on top-level page or route switches.

## 7.4 Subtraction Gate, Choreography & Reduced Motion

1. **Frequency gate**: Shortcuts, command palettes, arrow navigation, and `100+`/day actions MUST NOT animate on enter/exit. Charts and telemetry numbers animate only on live value change, never on mount/refresh. Keep GPUI immediate-mode `top` / `left` / `max_h` animation paths.
2. **Single-layer & non-blocking**: Children inside an entering panel render ready-in-place—NEVER stack container entrance with row-by-row staggers; exit synchronously together; never block pointer or keyboard input during transitions.
3. **Reduced motion (`!animations_enabled()`)**: When `SPI_GETCLIENTAREAANIMATION == 0`, disable `SmoothScroll` inertia and zero out translation offsets (`top`/`left`), retaining only brief (`<= 150ms`) opacity fades or instant switches.
