---
name: win11-fluent-gpui
description: Normative Windows 11 Fluent 2 design specification (`UI-SPEC-WIN11-GPUI v1.2`) and verified Rust UI primitives (DWM Mica, ContinuousCorners, HighlightRing Preset B, 5-step paint order, modular controls/, SmoothScroll, motion tokens) with static audit gate for gpui-kit desktop applications. Use when designing, implementing, refactoring, or auditing Windows 10/11 desktop interfaces built with gpui-kit.
---

# Windows 11 Fluent 2 × GPUI Kit 工程规范

规范编号 **`UI-SPEC-WIN11-GPUI v1.2`**（强制规范；用语等价 RFC 2119：**必须 / 禁止 / 应当 / 可选**；基准 `1rem = 16px`），适用 `Windows 10 (18362+) / Windows 11 x64` 与 `gpui-kit 0.11.0`，可复用原语见 [examples/](examples/)。实施或审查 UI 代码时，按需加载对应模块文档并遵守以下规则。

## 规范优先级

在 Windows 10/11 `gpui-kit` 桌面项目中，若本 Skill 与通用 `gpui-kit-design-guides` 或 `desktop-ui-craft` 在 `HighlightRing` Preset B、焦点环、`ButtonCustomVariant` 包装、`ContinuousCorners`、`card_rows` 无框瓦片、模态框去描边或窗口激活链上存在冲突，**一律以本 Skill 为准**。

## 推荐模块目录

```text
ui/ (或 panel/)
├── theme.rs         # DWM Mica 初始化与唯一允许出现 rgb/rgba/hsla 的 Token 表
├── shape.rs         # ContinuousCorners 三次贝塞尔路径、HighlightRing、三层绘制原语
├── motion.rs        # pointer_feedback*、entrance/slide_entrance/reveal_row、SmoothScroll
└── controls/
    ├── mod.rs       # control_highlight/accent_highlight 与辅助函数导出
    ├── card.rs      # section_heading、section_card、card_rows（gap 1.5px）、navigation_row
    ├── button.rs    # ring_button / primary_ring_button / danger_ring_button / ghost_button
    ├── switch.rs    # win11_switch（40×20px，1.1px 关闭边框，12px 圆点）
    ├── slider.rs    # win11_slider（28px 热区，6px 轨道，8px / 5.5px 双圆滑块）
    ├── dropdown.rs  # 等宽下拉触发器、弹层与键盘导航
    └── fields.rs    # Fields 状态、ring_input、ring_textarea / stepper
```

## 核心硬性规则

1. **五步绘制顺序（强制）**：带轮廓高光的控件按顺序挂载子节点：
   1) `contour_fill` / `contour_fill_corners`（底色）
   2) `pointer_feedback` / `pointer_feedback_corners`（悬停/按下；禁用或展开态跳过）
   3) `ring_highlight`（Preset B `0.65px` 高光，CAD 内缩 `-0.325px`）
   4) `focus_ring_layer`（获焦/编辑/展开态渲染 `1.0px` `cx.theme().ring`，内缩 `-0.5px`）
   5) 前景内容（文字、无框输入、指示图标）
2. **连续曲率与 CAD 等距偏移**：
   - **禁止**对常规圆角矩形（卡片、按钮、输入框、表头、悬停区）使用 `.bg(...) + .rounded*()` 或 `paint_quad(...).corner_radii(...)`。
   - `.rounded*()` 仅限无 `.bg` 的 `.shadow_*()` 投影容器外框；`gpui_kit::Button` 须经 `ButtonCustomVariant` 透明底色 + `ButtonRounded::None` 包装。
   - **例外**：几何胶囊与圆形（开关、滑条、圆形指示点/数据节点）。
   - **嵌套偏移**：内圆角必须使用 `offset_radius(R_out, p) = (R_out - p * 0.887_555_2).max(0.)`。
   - **禁止**在带 `.rounded(...)` 的元素上混用 `.border_t_1()` / `.border_b_1()` 等单边边框。
3. **高光与 Token 隔离**：
   - `HighlightRing` 须按 Preset B 保持整圈存在感（深色 `0.16 -> 0.08 @ 0.28`，浅色 `0.08 -> 0.14 @ 0.82`，主/危险 `0.24 -> 0.10 @ 0.28`），禁止单向渐变至 `0.0`。
   - 除 `theme.rs` 与纯静态常量提示文件外，源码**禁止**硬编码 `rgb(...)` / `rgba(...)` / `hsla(...)`。
4. **动效、布局与测试门禁**：
   - 默认入场缓动使用 `ease_out_curve`（`cubic-bezier(0.23, 1.0, 0.32, 1.0)`），`smooth_spring` 阻尼为 `1.0`（零回弹）。
   - 快捷键及日均 `100+` 次操作不加动画；单容器内禁止“面板入场 + 子项 stagger”双重等待；单视图最多一个 `primary_ring_button`。
   - UI 动画测试须通过 `window.executor().advance_clock(...)` 推进虚拟时钟，**禁止** `std::thread::sleep`。
5. **视觉变更编译前预览**：新建界面/控件、重排布局或调整视觉参数时，写入 Rust 并编译前**必须**先生成精确三次贝塞尔 HTML/Canvas 交互预览页确认；纯逻辑修改、非视觉缺陷修复或仅复用既有规范原语的常规增删项例外。

## 按需加载文档路由

| 领域 | 规范文档 | 示例模板 |
| :--- | :--- | :--- |
| 窗口、DWM Mica、Cargo 依赖与主题 Token | [references/window-and-theme.md](references/window-and-theme.md) | [examples/shell.rs](examples/shell.rs)、[examples/theme.rs](examples/theme.rs) |
| 圆角曲率、`HighlightRing`、三层顺序、卡片与排版 | [references/geometry-and-layers.md](references/geometry-and-layers.md) | [examples/shape.rs](examples/shape.rs)、[examples/controls_primitives.rs](examples/controls_primitives.rs) |
| 按钮、下拉、开关、步进器、滑条、侧栏与五类反馈 | [references/controls.md](references/controls.md) | [examples/dropdown.rs](examples/dropdown.rs)、[examples/inputs_stepper.rs](examples/inputs_stepper.rs) |
| 动效参数表、条件显隐、`SmoothScroll` 与减法降级 | [references/motion-and-scroll.md](references/motion-and-scroll.md) | [examples/motion.rs](examples/motion.rs) |
| GPUI 禁令、自动化审计、预览流程、极端数据与组件推导 | [references/verification-and-extension.md](references/verification-and-extension.md) | [scripts/audit.ps1](scripts/audit.ps1) |

## 自动化静态审计

```pwsh
pwsh -NoProfile -File "<skill_dir>\scripts\audit.ps1" -SrcDir <src_or_ui_dir>
```

通过时输出 `WIN11_GPUI_AUDIT_OK` 且退出码为 `0`（覆盖 10 项静态门禁与 `ShowWindow` 告警）。
