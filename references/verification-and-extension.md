# 第 8–9 章：GPUI 渲染禁令、验收门禁与组件推导

## 8. 实现约束与验收条件

### 8.1 GPUI 渲染禁令

| 禁用做法 | 强制替代方案 |
| :--- | :--- |
| 在带 `.rounded(...)` 元素上调用 `.border_t_1()` / `.border_b_1()` 等单边边框 | 使用连续曲率或完整闭合边框 |
| 常规圆角矩形使用 `.bg(...) + .rounded*()`、`fill(...).corner_radii(...)` 或依赖 `.overflow_hidden()` 裁切 | 使用 `ContinuousCorners` / `paint_fill_corners`；`.rounded*()` 仅限无 `.bg` 的 `.shadow_*()` 投影外框或胶囊/圆形 |
| 使用 `ButtonCustomVariant::color` 绘制按钮不透明底色 | 仅使用 `ButtonCustomVariant::new(cx).foreground(fg)` 配合 `ButtonRounded::None` 剥离背景，由外层三层原语绘制 |
| 单向顶部高光渐变降至透明 `0.0` | 按 `4.3` 节 Preset B 参数保持整圈闭合高光轮廓 |
| 在 UI 测试中使用 `std::thread::sleep` 等待动画 | 使用 `window.executor().advance_clock(Duration::from_millis(...))` 推进虚拟时钟并触发重绘 |
| 以 `show: false` 创建窗口后直接调用 Win32 `ShowWindow` | 完成 DWM / Mica 初始化后必须调用 `window.activate_window()` 提交窗口几何边界并激活 |

### 8.2 自动化验收门禁

任何提交发布前**必须**全部通过以下六项检查（可通过 `pwsh -NoProfile -File "<skill_dir>\scripts\audit.ps1" -SrcDir <src_or_ui_dir>` 一次跑完静态门禁 1、2、3、6 及 `ShowWindow` 告警）：

1. **硬编码颜色审计（`COLOR_LITERAL`）**：除 `theme.rs` 与纯静态常量提示文件外，全量 `.rs` 源码匹配 `\b(rgb|rgba|hsla)\s*\(` 为 **0 命中**。
2. **连续曲率与高光审计（`QUAD_CORNERS` / `BG_WITH_ROUNDED` / `ROUNDED_SINGLE_SIDE_BORDER` / `HIGHLIGHT_FADE_TO_ZERO`）**：无 `paint_quad(...).corner_radii(corners)`；无 `.bg(...) + .rounded*(...)`；无 `.rounded*(...) + 单边边框`；无渐隐至 `opacity(0.0)` 的单向高光。
3. **控件包装与整洁审计（`BUTTON_CUSTOM_COLOR` / `BUTTON_DEFAULT_VARIANT` / `SELECT_FIT_SELECTED` / `CONTROLS_DEAD_CODE`）**：无 `ButtonCustomVariant::color`、`Button::new` 默认填充变体（标题栏 `.ghost()` 除外）、`SelectWidth::FitSelected` 及 `controls/` 下未使用的 `#[allow(dead_code)]`。
4. **代码格式**：`cargo fmt --check`（工作区为 `cargo fmt --all -- --check`）退出码 `0`。
5. **单元与渲染测试**：`cargo test --locked` 全量通过，无跳过或放宽关键断言。
6. **UI 测试阻塞睡眠与多尺寸回归（`THREAD_SLEEP_IN_UI_TEST`）**：禁止在 `VisualTestContext` / `TestAppContext` 中使用 `thread::sleep`，至少覆盖标准桌面宽与 `< 680px` 收折窄宽下的控件边界及条件展开可交互测试。

### 8.3 视觉变更编译前预览流程

- **触发条件（必须）**：新建页面/控件、重排布局或调整视觉参数（圆角、描边/高光宽度、切缝、配色 Token、CAD 偏移、悬停/动效）时，写入 Rust 源码并编译前**必须**先生成独立可交互 HTML/Canvas 预览页并由用户确认。
- **预览要求**：使用与 `4.2` 节一致的三次贝塞尔连续曲率公式及 `offset_radius` 计算渲染（不使用普通 CSS `border-radius` 代替），提供深/浅 Mica 与回退主题切换、1× 交互及关键细节 `3×~4×` 放大对比。
- **豁免边界**：纯逻辑改动、非视觉缺陷修复、仅复用既有规范原语的常规配置项增删，或用户明确指令“直接修改并构建”时可跳过预览。

### 8.4 桌面极端数据与无障碍闭环清单

- **极端数据检查**：长无空格路径/URL/邮箱防撑破、`+30%` 翻译文本膨胀、`0 / 1 / 1000+` 列表态（空态、单行、懒加载/虚拟滚动）、`< 680px` 窄窗重排及高 DPI 缩放；所有 `ellipsis` 截断文本**必须**提供 Tooltip 或详情视图恢复原文。
- **键盘与焦点闭环**：复杂控件（滑条、自定义面板）提供方向键替代操作（WCAG 2.5.7）；`Esc` 按栈自顶向下关闭（Tooltip → 菜单 → 模态框）；模态框锁定底层点击与焦点，关闭后还原焦点至触发控件；装饰层禁止截获底层点击。

---

## 9. 未列举组件的扩展推导规则

开发本规范未单独列出细则的新组件或新页面时，**必须**按以下 6 条规则推导：

1. **容器归属**：成组配置项放于 `card_rows`（`gap(px(1.5))` 切缝、`10px` 连续曲率外角）；纯只读信息面板采用 `.rounded(radius_lg).shadow_xs().contour_fill(group_box, f32::from(radius_lg))`。
2. **尺寸对齐**：`setting_row` 右侧控件高度对齐 `h_8()`（`32px`），含轨道类控件对齐 `28px`；圆角选用 `radius`（`5px`），嵌套微控件圆角按 `offset_radius(outer, inset)` 推导。
3. **反馈一致**：所有可点击表面接入 `pointer_feedback` 或 `pointer_feedback_corners`（悬停 `160ms` / 按下 `110ms`），禁止无过渡跳变。
4. **轮廓分离**：静态与常态严格遵循 `4.4` 节 `contour_fill` → `pointer_feedback` → `ring_highlight`；仅在聚焦、编辑或展开时于 `130ms ~ 220ms` 内叠加 `1px` `focus_ring_layer`。
5. **层级与动画**：同级内嵌子面板滑入使用 `slide_entrance(..., -14.)`；轻量浮层采用 `popover + 1px border + shadow_md()`；阻塞确认层使用无边框 `popover + shadow_xl() + overlay`。
6. **无障碍同步**：新建自定义 `canvas` / `div` 交互控件时同步实现 `Role`、`focusable()`、`tab_stop(true)`、`aria_label` 与 `Enter` / `Space` / `Esc` 键盘响应。
