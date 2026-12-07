# Corner Geometry, HighlightRing, Layering & Layout

Canonical implementation templates: [examples/shape.rs](../examples/shape.rs) and [examples/controls_primitives.rs](../examples/controls_primitives.rs).

## 4. Geometry, Highlights & Paint Order

### 4.1 Radius Scale

Only these four radius tiers are permitted across the UI (NEVER invent ad-hoc pixel radii):

| Tier | Value / Formula | Source / Derivation | Usage |
| :--- | :--- | :--- | :--- |
| CAD equidistant inset | `offset_radius(R_out, p)` | `(R_out - 0.887_555_2 * p).max(0.)` | Dropdown options (`≈ 5.56px`), stepper & clear micro-buttons (`≈ 2.34px`), highlights, focus rings |
| Control radius | `5px` | `cx.theme().radius` | Buttons, select triggers, inputs, stepper frame, sidebar active pill, slider hit row |
| Container radius | `10px` | `cx.theme().radius_lg` | Settings card groups (top/bottom outer corners), popovers, modal dialogs |
| Pill / circular | `height / 2` | Dynamic | Switch track (`10px`), switch thumb (`6px`), slider track (`3px`) |

### 4.2 `ContinuousCorners` Specification

All non-pill, non-circular rounded rectangles MUST render via cubic Bézier continuous-corner paths (see `ContinuousCorners` in [examples/shape.rs](../examples/shape.rs)):
- **Per-corner radii**: Accepts `[tl, tr, br, bl]`; corners `<= 0.` emit sharp 90° vertices.
- **Arc reach & clamping**: Straight-edge arc extension is `1.65 * r`. If adjacent corners exceed edge length (`tl + tr > width`, `bl + br > width`, `tl + bl > height`, `tr + br > height`), scale all four radii uniformly (`scale <= 1.0`) to prevent self-intersection.
- **Orthogonal local cubic segments** (`along` edge, `across` inward):
  1. Start: `move_to / line_to(at(0., 0.))`
  2. Segment 1: `cubic_bezier` controls `at(0.275, 0.)`, `at(0.6, 0.)`, end `at(0.8, 0.2)`
  3. Segment 2: `cubic_bezier` controls `at(1., 0.4)`, `at(1., 0.725)`, end `at(1., 1.)`
- **Focus ring inset**: Dilate bounds by `px(-0.5)`, radius `offset_radius(radius, 0.5)`, `PathBuilder::stroke(px(1.))`.
- **CAD equidistant nesting**: For an inset margin `p`, inner corner radius MUST use `offset_radius(R_out, p) = (R_out - p * 0.887_555_2).max(0.)` so straight edges and 45° corner normals keep equal clearance `p`.
- **Allowed exceptions**:
  - Geometric pills & circles (switches `10px / 6px`, slider track `3px`, concentric slider thumb `8px / 5.5px`, indicator/chart dots) MAY use `quad` / `fill(...).corner_radii(...)`.
  - Shadow-casting wrappers (`.shadow_xs()`, `.shadow_md()`, `.shadow_xl()`) MAY use `.rounded*(...)` ONLY without `.bg(...)`; actual fill MUST come from `.contour` / `.contour_fill` / `.contour_fill_corners`.

### 4.3 `HighlightRing` (Preset B)

Buttons, dropdown triggers, text/numeric inputs, and steppers MUST render a `0.65px` full-perimeter top-to-bottom highlight (`HIGHLIGHT_STROKE = 0.65`), inset `bounds.dilate(px(-0.325))`, radius `offset_radius(radius, 0.325)`, `180°` linear gradient:

```rust
linear_gradient(
    180.,
    linear_color_stop(ring.top, 0.0),
    linear_color_stop(ring.rest, ring.stop),
)
```

| Variant | `top` Color | `rest` Color | `stop` |
| :--- | :--- | :--- | :--- |
| Dark standard (Secondary / Dropdown / Input / Stepper) | `switch_thumb.opacity(0.16)` | `switch_thumb.opacity(0.08)` | `0.28` |
| Light standard (Secondary / Dropdown / Input / Stepper) | `foreground.opacity(0.08)` | `foreground.opacity(0.14)` | `0.82` |
| Primary / Danger button | `switch_thumb.opacity(0.24)` | `switch_thumb.opacity(0.10)` | `0.28` |

### 4.4 5-Step Paint Order & Module Hygiene

1. **5-step child stack (MUST)**:
   1) `contour_fill` / `contour_fill_corners` (background surface)
   2) `pointer_feedback` / `pointer_feedback_corners` (hover/active fill; omit when disabled or dropdown open)
   3) `ring_highlight(ring, radius)` (`0.65px` full-perimeter Preset B highlight, inset `-0.325px`)
   4) `focus_ring_layer(...)` (focused/editing/open only: `1.0px` `cx.theme().ring`, inset `-0.5px`)
   5) Foreground subtree (label, borderless input, icons)
2. **Modular `controls/`**: Split shared primitives into `controls/{mod,card,button,switch,slider,dropdown,fields,stepper}.rs`. NEVER dump all widgets into one file or leave `#[allow(dead_code)]` wrappers in `controls/` (enforced by `CONTROLS_DEAD_CODE`).

---

## 5. Containers, Cards & Typography

### 5.1 Section Heading (`section_heading`)

- Style: `div().px_1().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(cx.theme().muted_foreground)`.
- Spacing: `gap_1p5()` (`6px`) above its card group; `gap_4()` (`16px`) between titled groups; `gap_3()` (`12px`) between untitled groups.

### 5.2 Card Tiles (`card_rows`)

- Build setting groups with `v_flex().w_full().gap(px(1.5))` of independent row tiles. NEVER wrap rows in one outer bordered box with inner dividers (exception: free-form `section_card` MAY use a `1px` `.bg(cx.theme().border.opacity(0.65))` hairline between header and body).
- Card tiles and sticky headers (`table_head`) MUST paint surface color via `.contour_fill(surface, radius_lg)` or `.contour_fill_corners(surface, corners)`.
- **Row corner mapping** (`count` rows, `0`-based index `i`, `R = cx.theme().radius_lg`):

| Row Position | `contour_fill_corners` / `pointer_feedback_corners` | `.shadow_xs()` Outer Shell |
| :--- | :--- | :--- |
| Single (`count == 1`) | `[R, R, R, R]` | `.rounded(R)` |
| First (`i == 0 && count > 1`) | `[R, R, 0., 0.]` | `.rounded_t(R)` |
| Last (`i + 1 == count && count > 1`) | `[0., 0., R, R]` | `.rounded_b(R)` |
| Middle (`0 < i < count - 1`) | `[0., 0., 0., 0.]` | None |

### 5.3 Setting Row (`setting_row`) & Responsive Reflow

- Layout: `.flex_wrap().w_full().min_h(px(56.)).px_4().py_3().items_center().gap_x_4().gap_y_1()` (`py_2p5()` with two-line subtitle); left label `div().flex_1().min_w(px(96.))`, right control slot `h_flex().ml_auto().flex_shrink_0().justify_end()`.
- Max width: Standalone settings lists SHOULD constrain width to `.max_w(rems(56.))` (`896px`).
- **3-tier narrow-window adaptation**:
  1. `>= 680px`: `148px` sidebar + two-column setting rows with right-aligned controls.
  2. `< 680px`: Collapse sidebar to `56px` icon rail first while keeping rows two-column.
  3. Below `min_w(96.) + gap_x_4 + control_width`: Narrow panels switch the **entire card group** uniformly to vertical stacking (never mix horizontal and stacked rows in one card). Standard desktop windows protected by `window_min_size` (`>= 540px`) MAY use `.flex_wrap()` or ellipsis truncation. Under narrow widths, equal-width dropdowns clamp `min = 84.0_f32.min(max)` and expose full text via Tooltip on truncation.

### 5.4 Navigation Drill-Down Row (`navigation_row`)

- Pass `CardItem::Interactive(Box<dyn FnOnce(Corners<Pixels>) -> Div>)` so row inherits §5.2 corners and paints hover/press via `pointer_feedback_corners`.
- Attributes: `min_h(px(56.)).px_4()`, `.focusable().tab_stop(true).role(Role::Button)`, right chevron (`muted_foreground`), triggers on click and `Enter` / `Space`, stopping propagation.

### 5.5 Shell Skeleton, Spacing, Type Scale & Icons

1. **Top-level shell**: `titlebar` (`h_9()` = `36px`, minimize/close buttons `w_11()` = `44px`) -> body `h_flex().flex_1().min_h_0()` -> left `sidebar_nav` (`p_2()`) + right content `v_flex().flex_1().min_w_0()` (fixed `page_header` + dedicated `ScrollHandle + SmoothScroll` viewport).
2. **Padding & gap scale**:

| Zone | Spacing |
| :--- | :--- |
| Top/subpage header | `px_6().pt_2().pb_3().gap_3()` |
| Scroll body under header | `px_6().pb_6()` (compact headless views: `p_4().gap_3()` or `px_5().py_3p5().gap_3()`) |
| Free-form card / modal panel | `p_5().gap_4()` / `p_5().gap_3()` |

3. **Type scale (`16px` base)**:

| Role | GPUI Style | Size |
| :--- | :--- | :--- |
| Page / breadcrumb title | `text_xl().font_weight(FontWeight::SEMIBOLD)` | `20px` |
| Modal / empty-recovery title | `text_base().font_weight(FontWeight::SEMIBOLD)` | `16px` |
| Row label / button / select / body | `text_sm()` (`FontWeight::MEDIUM` for interactive labels) | `14px` |
| Section heading / titlebar name / subtitle | `text_xs()` | `12px` |

4. **Icons, optical alignment & selection hygiene**:
   - Use consistent `1.35px..1.5px` stroke vector icons (`18x18px` sidebar, `14x14px` `.small()` controls, `12x12px` `.xsmall()` micro-buttons); NEVER mix heavy solid sets with thin line sets.
   - Tighten icon-side padding by `2px` on icon+label buttons (`pl(px(10.)).pr(px(12.))`); nudge asymmetric play triangles `+1..2px` toward the tip.
   - Use tabular/fixed widths for live metrics and label-swapping async buttons; keep read-only paths, versions, and error details selectable while preventing accidental text highlight on interactive chrome.
