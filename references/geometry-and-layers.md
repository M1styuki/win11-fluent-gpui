# 第 4–5 章：几何圆角、轮廓高光、绘制层级与容器排版

## 4. 几何、圆角、高光与绘制层级

### 4.1 圆角阶梯

全系统矩形圆角仅允许以下三档与胶囊全圆角，**禁止**自定义其余像素半径：

| 档位名称 | 数值 / 公式 | 映射字段 / 推导 | 适用元素 |
| :--- | :--- | :--- | :--- |
| CAD 等距内圆角 | `offset_radius(R_out, p)` | `(R_out - 0.887_555_2 * p).max(0.)` | 下拉菜单选项（`≈ 5.56px`）、步进器微按钮与清除微按钮（`≈ 2.34px`）、高光与聚焦描边 |
| 控件圆角 | `5px` | `cx.theme().radius` | 标准按钮、下拉触发器、输入框、步进器外框、侧栏高亮胶囊、滑条热区 |
| 容器圆角 | `10px` | `cx.theme().radius_lg` | 设置卡片组（首行顶角、末行底角）、下拉弹层、模态对话框 |
| 胶囊圆角 | `height / 2` | 动态计算 | 开关轨道（`10px`）、开关圆点（`6px`）、滑条轨道（`3px`） |

### 4.2 `ContinuousCorners` 连续曲率定义

所有非胶囊、非纯圆的圆角矩形表面（按钮、输入/下拉容器、卡片瓦片、悬停反馈区、焦点边框与边缘高光）**必须**使用连续曲率三次贝塞尔轮廓：

- **逐角独立控制**：支持 `[tl, tr, br, bl]`；任意角半径 `<= 0.` 时输出直角顶点。
- **延伸与钳位**：单角沿直边延伸长度取 `1.65 * r`；若相邻圆角之和超出容器宽或高（`tl + tr > width`、`bl + br > width`、`tl + bl > height` 或 `tr + br > height`），统一乘以最小比例因子 `scale <= 1.0` 避免轮廓自交。
- **局部正交贝塞尔段**（沿当前边 `along`，向内 `across`）：
  1. 起点：`move_to / line_to(at(0., 0.))`
  2. 第一段：`cubic_bezier` 控制点 `at(0.275, 0.)`、`at(0.6, 0.)`，终点 `at(0.8, 0.2)`
  3. 第二段：`cubic_bezier` 控制点 `at(1., 0.4)`、`at(1., 0.725)`，终点 `at(1., 1.)`
- **聚焦描边偏移**：`1.0px` 聚焦边框内缩半像素 `bounds.dilate(px(-0.5))`，半径取 `offset_radius(radius, 0.5)`，线宽 `PathBuilder::stroke(px(1.))`。
- **CAD 等距嵌套公式**：外矩形内缩边距 `p` 时，内嵌圆角半径**必须**为 `offset_radius(R_out, p) = (R_out - p * 0.887_555_2).max(0.)`，以保持直边与 `45°` 斜向法线间距同为 `p`。
- **例外边界**：
  - 几何胶囊与全圆（开关 `10px / 6px`、滑条 `3px` 及双圆滑块 `8px / 5.5px`、圆形指示点/数据节点）使用 `quad` / `fill(...).corner_radii(...)`。
  - 投影容器（`.shadow_xs()`、`.shadow_md()`、`.shadow_xl()`）允许使用无背景填充的 `.rounded*()` 界定阴影外形，实际底色须由 `.contour` / `.contour_fill` / `.contour_fill_corners` 绘制。

### 4.3 轮廓高光（`HighlightRing`）

所有次要按钮、主/危险按钮、下拉选择器、文本与数值输入框及步进器**必须**叠加 **`0.65px`** 整圈高光描边（`HIGHLIGHT_STROKE = 0.65`），内缩半线宽 `bounds.dilate(px(-0.325))`，半径取 `offset_radius(radius, 0.325)`，使用 `180°`（由上至下）双停靠点线性渐变：

```rust
linear_gradient(
    180.,
    linear_color_stop(ring.top, 0.0),
    linear_color_stop(ring.rest, ring.stop),
)
```

| 类别 | `top` 颜色 | `rest` 颜色 | `stop` |
| :--- | :--- | :--- | :--- |
| 深色标准控件（次要按钮 / 下拉 / 输入 / 步进器） | `switch_thumb.opacity(0.16)` | `switch_thumb.opacity(0.08)` | `0.28` |
| 浅色标准控件（次要按钮 / 下拉 / 输入 / 步进器） | `foreground.opacity(0.08)` | `foreground.opacity(0.14)` | `0.82` |
| 主强调 / 危险按钮（Primary / Danger） | `switch_thumb.opacity(0.24)` | `switch_thumb.opacity(0.10)` | `0.28` |

### 4.4 五步绘制顺序与模块组织

1. **五步绘制顺序（强制）**：带轮廓高光的控件须严格按以下子树顺序挂载：
   1) `contour_fill` / `contour_fill_corners`（底色填充）
   2) `pointer_feedback` / `pointer_feedback_corners`（悬停/按下；禁用态或菜单展开态跳过）
   3) `ring_highlight(ring, radius)`（`0.65px` 整圈高光，CAD 内缩 `-0.325px`）
   4) `focus_ring_layer(...)`（仅获焦/编辑/展开态渲染 `1.0px` `cx.theme().ring`，CAD 内缩 `-0.5px`）
   5) 前景内容（文本、无框输入组件、指示图标）
2. **模块化目录**：通用原语须拆分至 `controls/` 子模块（`mod.rs`、`card.rs`、`button.rs`、`switch.rs`、`slider.rs`、`dropdown.rs`、`fields.rs`、`stepper.rs`），**禁止**堆积在单一大文件或保留未使用的 `#[allow(dead_code)]` 包装函数。

---

## 5. 容器、分组卡片与排版布局

### 5.1 分组标题（`section_heading`）

- 样式：`div().px_1().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(cx.theme().muted_foreground)`。
- 间距：标题与所属卡片组 `gap_1p5()`（`6px`）；带标题分组间 `gap_4()`（`16px`）；无标题分组间 `gap_3()`（`12px`）。

### 5.2 卡片瓦片组（`card_rows`）

- 设置分组使用 `v_flex().w_full().gap(px(1.5))` 拼接独立行瓦片，**禁止**使用带整周边框的容器内嵌分割线来分隔并列设置行（仅自由表单卡 `section_card` 内部可用 `.bg(cx.theme().border.opacity(0.65))` `1px` `hairline` 分隔头部与表单）。
- 卡片、瓦片与贴顶表头（如 `table_head`）的表面色**必须**由 `.contour_fill(surface, radius_lg)` 或 `.contour_fill_corners(surface, corners)` 绘制；`.rounded*()` 仅可用于无 `.bg(...)` 的 `.shadow_xs()` 外框层。
- **首尾圆角规则**（`count` 为总行数，`i` 为 `0` 基索引，`R = cx.theme().radius_lg`）：

| 行位置 | `contour_fill_corners` / `pointer_feedback_corners` 四角半径 | `.shadow_xs()` 投影外框圆角 |
| :--- | :--- | :--- |
| 单行（`count == 1`） | `[R, R, R, R]` | `.rounded(R)` |
| 首行（`i == 0 && count > 1`） | `[R, R, 0., 0.]` | `.rounded_t(R)` |
| 末行（`i + 1 == count && count > 1`） | `[0., 0., R, R]` | `.rounded_b(R)` |
| 中间行（`0 < i < count - 1`） | `[0., 0., 0., 0.]` | 无 |

### 5.3 标准设置行（`setting_row`）与响应式收折

- **结构与尺寸**：`.flex_wrap().w_full().min_h(px(56.)).px_4().py_3().items_center().gap_x_4().gap_y_1()`（双行副标题用 `.py_2p5()`）；左标签区 `div().flex_1().min_w(px(96.))`，右控件区 `h_flex().ml_auto().flex_shrink_0().justify_end()`。
- **列表最大宽度**：独立设置页列表容器**应当**限制在 `.max_w(rems(56.))`（`896px`）以内。
- **窄窗口三阶让位**：
  1. `>= 680px`：侧栏 `148px`，设置行左右双栏，同组右侧控件右缘对齐。
  2. `< 680px`：先将侧栏收折为 `56px` 图标栏，继续保持设置行双栏。
  3. 侧栏收折后仍不足以容纳 `min_w(96.) + gap_x_4 + 控件宽`：窄面板将整组卡片统一切换为**上下堆叠**（禁止同组内混排）；常规桌面窗若已有 `window_min_size`（如 `>= 540px`）兜底，允许 `.flex_wrap()` 或标签截断。窄面板下下拉框触发器与弹层保持等宽，最小值按 `min = 84.0_f32.min(max)` 夹限，超长文案截断并提供 Tooltip。

### 5.4 整行钻取入口（`navigation_row`）

- 通过 `CardItem::Interactive(Box<dyn FnOnce(Corners<Pixels>) -> Div>)` 接收 `5.2` 节四角半径，并用 `pointer_feedback_corners` 绘制悬停/按下反馈。
- 尺寸与交互：`min_h(px(56.)).px_4()`、`.focusable().tab_stop(true).role(Role::Button)`；右侧放向右箭头（`muted_foreground`）；响应鼠标点击与 `Enter` / `Space` 并阻止事件冒泡。

### 5.5 页面骨架、留白、字号与图标规范

1. **顶层骨架**：`titlebar`（`h_9()` = `36px`，最小化/关闭按钮各 `w_11()` = `44px`）→ 主体 `h_flex().flex_1().min_h_0()` → 左侧 `sidebar_nav`（`p_2()`）+ 右侧内容区 `v_flex().flex_1().min_w_0()`（固定 `page_header` + 独立 `ScrollHandle + SmoothScroll` 滚动区）。
2. **留白阶梯**：

| 区域 | 内边距与间距 |
| :--- | :--- |
| 一级/二级页面头部 | `px_6().pt_2().pb_3().gap_3()` |
| 带头部滚动内容区 | `px_6().pb_6()`（无独立大标题的紧凑页用 `p_4().gap_3()` 或 `px_5().py_3p5().gap_3()`） |
| 自由表单大卡片 / 对话框面板 | `p_5().gap_4()` / `p_5().gap_3()` |

3. **字号阶梯（基于 `16px` 根字号）**：

| 层级 | GPUI 样式 | 字号 |
| :--- | :--- | :--- |
| 一级标题 / 面包屑标题 | `text_xl().font_weight(FontWeight::SEMIBOLD)` | `20px` |
| 对话框 / 恢复卡片标题 | `text_base().font_weight(FontWeight::SEMIBOLD)` | `16px` |
| 设置项标题 / 按钮 / 下拉项 / 正文 | `text_sm()`（交互标题加 `FontWeight::MEDIUM`） | `14px` |
| 分区标题 / 标题栏应用名 / 副标题 | `text_xs()` | `12px` |

4. **图标与光学对齐规范**：
   - 统一使用 `1.35px ~ 1.5px` 线框矢量图标（导航栏 `18×18px`，常规控件 `14×14px` `.small()`，微按钮 `12×12px` `.xsmall()`）；**禁止**混用粗黑实心与细线框两套风格。
   - **光学补偿**：“左侧图标 + 右侧文案”按钮的图标侧内边距收窄约 `2px`（如 `pl(px(10.)).pr(px(12.))`）；非对称三角图标向视觉尖端微偏 `+1~2px`。
   - **数字与选择隔离**：动态数字使用等宽数字或锁定最大宽；异步切换文案按钮（如“保存 → 保存中…”）锁定按钮宽；只读路径/版本/错误详情保持可选中复制，交互控件禁止意外文本高亮。
