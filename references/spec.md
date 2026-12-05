# Windows 11 Fluent 2 × GPUI Kit 界面工程规范

- **文档编号**：`UI-SPEC-WIN11-GPUI`
- **版本**：`1.2`
- **状态**：强制规范（Normative）
- **适用技术栈**：Windows 10 (18362+) / Windows 11 x64、`gpui-kit 0.11.0`

---

## 1. 范围与规范总纲

### 1.1 用语定义

本文采用与 RFC 2119 等价的中文规范性关键词：

- **必须**：强制要求，任何违背均视为不合规实现。
- **禁止**：强制禁止，不允许例外。
- **应当**：默认实现要求；偏离时须提供可验证的替代理由。
- **可选**：允许按业务需求裁剪的扩展项。

### 1.2 单位与基准

- `px`：与 DPI 缩放无关的逻辑像素。
- `rem`：以根字号 `px(16.)` 为基准（`1rem = 16px`）。
- 颜色 Token：所有交互及业务模块通过 `cx.theme()` 语义 Token 读取颜色。

### 1.3 规范优先级

在 Windows 10/11 `gpui-kit` 项目中，如通用设计指南或 `desktop-ui-craft` 与本规范在以下机制上冲突，**必须**以本规范为最高优先级：

- `HighlightRing` Preset B 轮廓高光与五步绘制顺序
- 焦点环机制（`theme.focus_ring = false` + `focus_ring_layer`）
- 按钮包装（透明 `ButtonCustomVariant` + 外层连续曲率）
- `card_rows` 无边框 `1.5px` 切缝瓦片与模态框无描边设计
- GPUI 立即模式属性（`top`/`left`/`max_h`）与窗口激活流程（`show: false` + `window.activate_window()`）

---

## 2. 规范模块路由

本规范按领域拆分为 5 份独立参考文档，实施或审查时按需读取：

| 章节范围 | 主题内容 | 文档 |
| :--- | :--- | :--- |
| 第 2–3 章 | 窗口与 DWM Mica、标题栏、Cargo 依赖、Token 隔离与深浅色表 | [window-and-theme.md](window-and-theme.md) |
| 第 4–5 章 | 圆角阶梯、`ContinuousCorners`、`HighlightRing`、卡片布局与排版图标 | [geometry-and-layers.md](geometry-and-layers.md) |
| 第 6 章 | 按钮、下拉、开关、步进器、输入、滑条、侧栏、子页、弹窗与五类反馈 | [controls.md](controls.md) |
| 第 7 章 | 动效参数表、条件显隐、`SmoothScroll`、减法门禁与降级 | [motion-and-scroll.md](motion-and-scroll.md) |
| 第 8–9 章 | GPUI 渲染禁令、自动化门禁、预览流程、极端数据清单与组件推导 | [verification-and-extension.md](verification-and-extension.md) |
