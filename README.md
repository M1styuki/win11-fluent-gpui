# win11-fluent-gpui

Normative Windows 11 Fluent 2 x GPUI Kit desktop UI engineering specification (`UI-SPEC-WIN11-GPUI v1.2`), verified Rust UI primitives, and static audit gate for `gpui-kit 0.11.0` on Windows 10 (`18362+`) / Windows 11 x64.

## Key Capabilities

- **DWM Mica & Window Lifecycle**: Full-frame `DWMSBT_MAINWINDOW` extension, immersive dark/light theme sync, `WS_SYSMENU` stripping, and `show: false` + `window.activate_window()` bounds commit.
- **Continuous Corners & CAD Equidistant Inset**: Cubic Bézier `ContinuousCorners` geometry for all non-pill rectangles with normal-aligned nested offsets `offset_radius(outer, inset) = (outer - 0.8875552 * inset).max(0.)`.
- **HighlightRing Preset B & 5-Step Paint Order**: `contour_fill*` -> `pointer_feedback*` -> `ring_highlight` (`0.65px`, `-0.325px` inset) -> `focus_ring_layer` (`1.0px`) -> foreground content.
- **Dimension Baselines**: `5px` control radius, `10px` container radius, `40x20px` switch (`1.1px` off-border, `12px` thumb), `1.5px` card tile gap, `26x26px` stepper micro-buttons (`3px` inset), strict equal-width `SelectWidth::Fit` dropdowns.
- **Desktop Motion & Accessibility**: `ease_out_curve` (`cubic-bezier(0.23, 1.0, 0.32, 1.0)`), critically damped `smooth_spring` (`1.0`), frequency subtraction gate, keyboard/focus closure, and `SmoothScroll`.
- **Enforcement**: `cx.theme()` token isolation, pre-compile HTML/Canvas preview gate, and 10-rule automated static audit via `scripts/audit.ps1`.

## Install as Antigravity Skill

```pwsh
# Global install (all workspaces)
git clone https://github.com/M1styuki/win11-fluent-gpui.git "$HOME\.gemini\config\skills\win11-fluent-gpui"

# Or workspace-local install
git clone https://github.com/M1styuki/win11-fluent-gpui.git ".agents\skills\win11-fluent-gpui"
```

## Directory Structure

| Path | Purpose |
| :--- | :--- |
| [SKILL.md](SKILL.md) | Skill entry point, precedence, core invariants, and module router |
| [references/window-and-theme.md](references/window-and-theme.md) | DWM Mica, window chrome, minimal Cargo deps, and color/surface tokens |
| [references/geometry-and-layers.md](references/geometry-and-layers.md) | Radii, `ContinuousCorners`, `HighlightRing`, 5-step order, cards, layout & typography |
| [references/controls.md](references/controls.md) | Buttons, dropdowns, switches, steppers, inputs/sliders, sidebar, subpages, modals, feedback |
| [references/motion-and-scroll.md](references/motion-and-scroll.md) | Motion timings, conditional reveal, `SmoothScroll`, subtraction & reduced motion |
| [references/verification-and-extension.md](references/verification-and-extension.md) | GPUI bans, static gates, preview workflow, stress data & extension rules |
| [scripts/audit.ps1](scripts/audit.ps1) | 10-rule static failure gate + `ShowWindow` warning audit script |
| [examples/](examples/) | `theme.rs`, `shape.rs`, `motion.rs`, `shell.rs`, `controls_primitives.rs`, `dropdown.rs`, `inputs_stepper.rs` |

## Automated Static Audit

```pwsh
pwsh -NoProfile -File "scripts/audit.ps1" -SrcDir <src_or_ui_dir>
```

Outputs `WIN11_GPUI_AUDIT_OK` and exits `0` when all checks pass.

## Production Implementations

- [M1styuki/RadeonTuner-zh](https://github.com/M1styuki/RadeonTuner-zh)
- [M1styuki/LiveCaptions-TranslatorTray](https://github.com/M1styuki/LiveCaptions-TranslatorTray)
