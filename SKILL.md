---
name: win11-fluent-gpui
description: Normative Windows 11 Fluent 2 design specification (`UI-SPEC-WIN11-GPUI v1.2`) and verified Rust UI primitives (DWM Mica, ContinuousCorners, HighlightRing Preset B, 5-step paint order, modular controls/, SmoothScroll, motion tokens) with static audit gate for gpui-kit desktop applications. Use when designing, implementing, refactoring, or auditing Windows 10/11 desktop interfaces built with gpui-kit.
---

# Windows 11 Fluent 2 x GPUI Kit (`UI-SPEC-WIN11-GPUI v1.2`)

Normative UI engineering specification for Windows 10 (`18362+`) / Windows 11 x64 desktop apps built on `gpui-kit 0.11.0`. Uses RFC 2119 keywords (`MUST`, `NEVER`, `SHOULD`, `MAY`). Base units: logical `px`, `1rem = 16px`, and semantic `cx.theme()` tokens. Reusable Rust primitives live in [examples/](examples/).

## Precedence

In Windows 10/11 `gpui-kit` projects, this specification **ALWAYS overrides** generic `gpui-kit-design-guides` or `desktop-ui-craft` on:
- `HighlightRing` Preset B contours and the 5-step paint order
- Custom vector focus rings (`theme.focus_ring = false` + `focus_ring_layer`)
- Button wrapping (transparent `ButtonCustomVariant` + `ButtonRounded::None` inside continuous-corner shells)
- Borderless `1.5px`-gap `card_rows` tiles and borderless modals
- Immediate-mode GPUI animation properties (`top` / `left` / `max_h`) and window activation (`show: false` + `window.activate_window()`)

## Recommended Module Layout

```text
ui/ (or panel/)
├── theme.rs         # DWM Mica init and the sole module allowed to emit rgb/rgba/hsla tokens
├── shape.rs         # ContinuousCorners cubic Bézier paths, HighlightRing, 5-step paint primitives
├── motion.rs        # pointer_feedback*, entrance/slide_entrance/reveal_row, SmoothScroll
└── controls/
    ├── mod.rs       # Exports control_highlight, accent_highlight, and shared helpers
    ├── card.rs      # section_heading, section_card, card_rows (1.5px gap), navigation_row
    ├── button.rs    # ring_button, primary_ring_button, danger_ring_button, ghost_button
    ├── switch.rs    # win11_switch (40x20px, 1.1px off-border, 12px thumb)
    ├── slider.rs    # win11_slider (28px hit row, 6px track, 8px / 5.5px concentric thumb)
    ├── dropdown.rs  # Equal-width SelectWidth::Fit triggers, popup menu, keyboard navigation
    └── fields.rs    # Input state, ring_input, ring_textarea, number_text, number_stepper
```

## Core Invariants

1. **5-Step Paint Order (Mandatory)**: Every contoured interactive control MUST mount children in this exact order:
   1) `contour_fill` / `contour_fill_corners` (surface background)
   2) `pointer_feedback` / `pointer_feedback_corners` (hover/press overlay; skip when disabled or dropdown open)
   3) `ring_highlight` (Preset B `0.65px` full-perimeter highlight, inset `-0.325px`)
   4) `focus_ring_layer` (when focused/editing/open: `1.0px` `cx.theme().ring`, inset `-0.5px`)
   5) Foreground content (label, borderless input, indicator icon)
2. **Continuous Corners & CAD Inset Formula**:
   - NEVER use `.bg(...) + .rounded*(...)` or `paint_quad(...).corner_radii(...)` on rectangular cards, buttons, inputs, headers, or hover surfaces.
   - `.rounded*(...)` is allowed ONLY on backgroundless `.shadow_*()` outer shells, or inside explicit exceptions: geometric pills/circles (switches, sliders, circular status/chart dots) and titlebar `.ghost()` icon buttons.
   - Nested inner corners MUST use `offset_radius(R_out, p) = (R_out - p * 0.887_555_2).max(0.)`.
   - NEVER mix `.rounded*(...)` with single-side borders (`.border_t_1()`, `.border_b_1()`, etc.).
3. **HighlightRing Preset B & Token Isolation**:
   - `HighlightRing` MUST remain visible around the entire perimeter (`0.16 -> 0.08 @ 0.28` dark; `0.08 -> 0.14 @ 0.82` light; `0.24 -> 0.10 @ 0.28` primary/danger). NEVER fade a stop to `opacity(0.0)`.
   - NEVER hardcode `rgb(...)` / `rgba(...)` / `hsla(...)` outside `theme.rs` (or pure static constant files).
4. **Motion, Layout & Test Gates**:
   - Default enter/transition easing: `ease_out_curve` (`cubic-bezier(0.23, 1.0, 0.32, 1.0)`); `smooth_spring` damping: `1.0` (zero overshoot).
   - Zero entrance/exit animations on keyboard shortcuts or `100+`/day actions; NEVER stack container entrance + child stagger; max one `primary_ring_button` per view.
   - UI tests MUST advance `window.executor().advance_clock(...)`; NEVER use `std::thread::sleep`.
5. **Pre-Compile Interactive HTML/Canvas Preview Gate**:
   - Before writing or compiling Rust changes for new views/controls, layout rewrites, or visual token/geometry/motion edits, generate a standalone interactive HTML/Canvas preview rendered with the exact `ContinuousCorners` cubic Bézier math (never plain CSS `border-radius`) and get user confirmation.
   - **Exemptions**: Pure logic changes, non-visual bug fixes, routine additions reusing existing primitives verbatim, or explicit user instruction to build directly.

## On-Demand Reference Routing

Load only the reference file(s) required by the task:

| Domain | Reference | Canonical Examples / Tooling |
| :--- | :--- | :--- |
| Windows, DWM Mica, Cargo deps, color & surface tokens | [references/window-and-theme.md](references/window-and-theme.md) | [examples/shell.rs](examples/shell.rs), [examples/theme.rs](examples/theme.rs) |
| Radii, `ContinuousCorners`, `HighlightRing`, 5-step order, cards, layout & typography | [references/geometry-and-layers.md](references/geometry-and-layers.md) | [examples/shape.rs](examples/shape.rs), [examples/controls_primitives.rs](examples/controls_primitives.rs) |
| Buttons, dropdowns, switches, steppers, inputs, sliders, sidebar, subpages, modals, feedback | [references/controls.md](references/controls.md) | [examples/dropdown.rs](examples/dropdown.rs), [examples/inputs_stepper.rs](examples/inputs_stepper.rs) |
| Motion durations, conditional reveal, `SmoothScroll`, subtraction & reduced motion | [references/motion-and-scroll.md](references/motion-and-scroll.md) | [examples/motion.rs](examples/motion.rs) |
| GPUI bans, static audit gate, preview flow, worst-case data & extension rules | [references/verification-and-extension.md](references/verification-and-extension.md) | [scripts/audit.ps1](scripts/audit.ps1) |

## Automated Static Audit

```pwsh
pwsh -NoProfile -File "<skill_dir>\scripts\audit.ps1" -SrcDir <src_or_ui_dir>
```

Enforces 10 static failure rules + `ShowWindow` bypass warnings; exits `0` with `WIN11_GPUI_AUDIT_OK`.
