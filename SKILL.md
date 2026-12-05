---
name: win11-fluent-gpui
description: Normative Windows 11 Fluent 2 design specification and verified Rust UI primitives (DWM Mica, ContinuousCorners, HighlightRing Preset B, 3-layer paint order, modular controls/, SmoothScroll, motion tokens) for gpui-kit desktop applications. Use when designing, implementing, refactoring, or auditing Windows 10/11 desktop interfaces built with gpui-kit.
---

# Windows 11 Fluent 2 × GPUI Kit 工程规范

完整强制条款见 [references/spec.md](references/spec.md)（文档编号 `UI-SPEC-WIN11-GPUI v1.2`），可复用原语模板见 [examples/](examples/)。实施或审查任何界面代码前，**必须**核对以下优先级、架构不变量与验收门禁。

## 规范优先级（重要）

在构建 Windows 10/11 桌面应用时，如本 Skill 与通用 `gpui-kit-design-guides` 或全局桌面 UI Skill（如 `desktop-ui-craft`）存在冲突（例如 Preset B `0.65px` 高光环、焦点环绘制、按钮变体、`ContinuousCorners` 连续曲率、卡片切缝无框瓦片、模态框去边框、GPUI `top`/`left`/`max_h` 立即模式属性、Win32 `show: false` + `activate_window()` 启动链），**一律以本 Skill 为准**；动效频率门禁、无障碍闭环、CLS 防抖与界面文案规范已按 `v1.2` 内化吸收。

## 推荐模块目录结构

```text
ui/ (或 panel/)
├── theme.rs         # DWM Mica 初始化与唯一允许出现 rgb/rgba/hsla 的 Token 表
├── shape.rs         # ContinuousCorners 三次贝塞尔路径、HighlightRing、3层绘制原语
├── motion.rs        # pointer_feedback*、entrance/slide_entrance/reveal_row、SmoothScroll
└── controls/
    ├── mod.rs       # control_highlight/accent_highlight、导航/标题栏/通用辅助 re-export
    ├── card.rs      # section_heading、section_card、card_rows（gap 1.5px 连续曲率瓦片）、navigation_row
    ├── button.rs    # action_button 或 ring_button/primary_ring_button/danger_ring_button/ghost_button
    ├── switch.rs    # win11_switch（40×20px，1.1px 关闭态边框，恒定 12px 弹簧圆点）
    ├── slider.rs    # win11_slider（28px 热区，6px 轨道，8px/5.5px 同心双圆滑块）
    ├── dropdown.rs  # 等宽/自适应下拉触发器与弹层
    └── fields.rs    # Fields 状态管理、ring_input、ring_textarea / stepper
```

## 强制不变量

1. **三层绘制顺序不可颠倒**：任何有填充与高光的交互控件，子节点挂入顺序**必须**严格为：
   1) `contour_fill(...)` 或 `contour_fill_corners(...)`（底色填充）
   2) `pointer_feedback(...)` 或 `pointer_feedback_corners(...)`（悬停/按下反馈，仅可交互非打开态挂入）
   3) `ring_highlight(...)`（`HighlightRing` Preset B `0.65px` 整圈高光，CAD 内缩 `-0.325px`）
   4) `focus_ring_layer(...)`（仅获焦/编辑/展开态触发 `1px` `cx.theme().ring`）
   5) 前景内容（文本、输入框内部无框内容、指示箭头）
2. **禁止在圆角容器上混用非对称单边边框**：禁止 `.border_t_1()` / `.border_b_1()` 与 `.rounded(...)` 组合。
3. **全矩形圆角与 CAD 等距偏移**：卡片分组、悬停反馈区、表头与全部按钮**禁止**使用 `.bg(...)` + `.rounded*()` 或 `paint_quad(...).corner_radii(corners)` 绘制常规圆角矩形（`.rounded*()` 仅限无 `.bg` 的 `.shadow_*()` 投影容器外框；`card_rows` 内瓦片使用 `contour_fill_corners` 且切缝 `1.5px`，`navigation_row` 悬停使用 `pointer_feedback_corners`，`gpui_kit::Button` 必须经由 `ButtonCustomVariant` 透明底色 + `ButtonRounded::None` 包装）；所有嵌套矩形圆角（下拉弹层 `5px` 内边距、步进器 `26×26` `3px` 内距等）必须使用 `offset_radius(outer, inset)` 计算等距内圆角。唯一例外是几何胶囊与圆形（开关、滑条、圆形指示点/数据节点）。
4. **禁止单向顶部渐隐到透明 `0.0`**：边缘高光必须保持整圈弱存在感（深色 `0.16 -> 0.08 @ 0.28`，浅色 `0.08 -> 0.14 @ 0.82`，主/危险 `0.24 -> 0.10 @ 0.28`）。
5. **Token 隔离、连续曲率审计与测试时钟**：除 `theme.rs` 与纯静态常量提示文本外，禁止硬编码 `rgb(...)`/`rgba(...)`/`hsla(...)`；构建前必须确认无 `paint_quad(...).corner_radii(corners)` 与卡片/控件 `.bg(...) + .rounded*()` 残留；UI 过渡测试等待 `transition()` / `reveal_row` 必须使用 `window.executor().advance_clock(...)` 推进虚拟时钟，禁止使用物理 `std::thread::sleep`。
6. **动效校准与减法门禁（v1.2）**：默认入场缓动统一使用 `ease_out_curve`（`cubic-bezier(0.23, 1.0, 0.32, 1.0)`），`smooth_spring` 采用严格零回弹阻尼 `1.0`，弹窗上移 `8px`、子页滑入/滑回 `-14px / +12px`；键盘快捷键与 `100+次/天` 高频动作不加动画，严禁“容器入场 + 子行 stagger”双重等待，且单视图仅保留一个 `primary_ring_button`。
7. **视觉变更编译前必须先提供交互预览**：凡新建界面/组件、调整布局结构或微调视觉几何/材质参数（圆角、描边厚度、高光宽度、切缝间距、配色、嵌套偏移等），**在修改 Rust 源码并触发实际编译前，必须先生成独立的 HTML/Canvas 交互预览页**（按本规范精确三次贝塞尔公式绘制，支持深/浅 Mica 主题切换与悬停/点击交互），待用户确认后再写入代码并执行 `cargo build` / `cargo test`；纯逻辑改动、非视觉缺陷修复、仅复用既有规范原语的常规增删项，或用户明确指示跳过预览时例外。

## 自动化门禁与模板清单

修改或新建 UI 代码后，在 Skill 目录内或通过 Skill 绝对路径运行自动化审计脚本（相对 Skill 根目录为 `scripts/audit.ps1`，须输出 `WIN11_GPUI_AUDIT_OK` 且退出码 `0`）：

```powershell
powershell -ExecutionPolicy Bypass -File "<skill_dir>\scripts\audit.ps1" -SrcDir <src_or_ui_dir>
```

| 文件 | 用途 |
| :--- | :--- |
| [references/spec.md](references/spec.md) | 完整 `UI-SPEC-WIN11-GPUI v1.2` 规范（含依赖清单、页面骨架、全部控件、禁用条款、未列举组件推导） |
| [scripts/audit.ps1](scripts/audit.ps1) | 硬编码颜色、`paint_quad(corners)`、`.bg + .rounded`、UI 测试睡眠与窗口激活静态审计脚本 |
| [examples/theme.rs](examples/theme.rs) | DWM `DWMSBT_MAINWINDOW` Mica + 深浅全量基线语义 Token（含主强调/危险/滑条/表格默认值） |
| [examples/shape.rs](examples/shape.rs) | `ContinuousCorners`、`HighlightRing`、`offset_radius`、`fill_layer`、`ring_layer`、`focus_ring_layer` |
| [examples/motion.rs](examples/motion.rs) | `pointer_feedback*`、`entrance`、`slide_entrance`、`expand_progress`、`reveal_row`、`SmoothScroll` |
| [examples/shell.rs](examples/shell.rs) | `open_win11_window`（`activate_window`）、`titlebar`、`sidebar_nav`、`page_header`、面包屑子页与 `modal_dialog` |
| [examples/controls_primitives.rs](examples/controls_primitives.rs) | `card_rows`、`navigation_row`、`win11_switch`、`win11_slider`、`ring_button` / `primary_ring_button` / `danger_ring_button` / `ghost_button` |
| [examples/dropdown.rs](examples/dropdown.rs) | `Dropdowns`（严格等宽 `resolve_equal_select_width`、CAD 偏移选项行、`animated_chevron`、自动翻转） |
| [examples/inputs_stepper.rs](examples/inputs_stepper.rs) | 无原生框 `ring_input` / `ring_textarea` 与 `26×26px` CAD 等距 `number_stepper` |
