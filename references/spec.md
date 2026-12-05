# Windows 11 Fluent 2 × GPUI Kit 界面工程规范

- **文档编号**：`UI-SPEC-WIN11-GPUI`
- **版本**：`1.2`
- **状态**：强制规范（Normative）
- **适用技术栈**：Windows 10 (18362+) / Windows 11 x64、`gpui-kit 0.11.0`

---

## 1. 范围与规范性用语

### 1.1 用语定义

本文使用与 RFC 2119 等价的中文规范性关键词：

- **必须**：强制要求，任何违背均视为不合规实现。
- **禁止**：强制禁止，不允许例外。
- **应当**：在无充分架构冲突的情况下必须遵守的默认实现；若偏离须提供可验证的替代理由。
- **可选**：允许根据具体产品业务需求裁剪的扩展项。

### 1.2 单位与基准

- `px` 表示与 DPI 缩放无关的逻辑像素。
- `rem` 以全局根字号 `px(16.)` 为换算基准（即 `1rem = 16px`）。
- 颜色以 RGBA/HEX 表示，所有交互及业务模块必须通过 `cx.theme()` 语义 Token 间接读取。

### 1.3 规范优先级

在 Windows 10/11 `gpui-kit` 桌面项目中，若通用设计指南（`gpui-kit-design-guides`）或全局桌面 UI Skill（如 `desktop-ui-craft`）与本规范在 `HighlightRing` Preset B 高光体系、焦点环（`theme.focus_ring = false` + `focus_ring_layer`）、按钮变体（透明 `ButtonCustomVariant` + 外层连续曲率）、卡片缝隙（`1.5px` 无边框拼接瓦片）、模态框去描边、GPUI 立即模式渲染属性（`top`/`left`/`max_h`）或窗口激活方式上存在冲突，**必须**以本规范为最高优先级。

---

## 2. 窗口与系统集成

### 2.1 DWM 材质与窗口属性

当扩展帧 `WS_EX_NOREDIRECTIONBITMAP` 在 `GWL_EXSTYLE` 中置位时，窗口初始化必须按以下 DWM 属性配置：

1. **系统背景材质**：设置 `DWMWA_SYSTEMBACKDROP_TYPE` 为 `DWMSBT_MAINWINDOW`；通过 `DwmExtendFrameIntoClientArea` 传入 `MARGINS { -1, -1, -1, -1 }`，使 Mica 材质覆盖含标题栏在内的全部客户区。
2. **窗口外轮廓**：设置 `DWMWA_WINDOW_CORNER_PREFERENCE` 为 `DWMWCP_ROUND`。
3. **沉浸式深浅模式**：随主题模式切换同步更新 `DWMWA_USE_IMMERSIVE_DARK_MODE`（深色为 `1`，浅色为 `0`）。
4. **系统按钮剥离**：从 `GWL_STYLE` 移除 `WS_SYSMENU`，并调用 `SetWindowPos(..., SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)` 提交变更，防止 DWM 在自绘标题栏下方叠加绘制系统原生 `─ □ ×` 按钮。
5. **窗口最小尺寸护栏**：所有应用主窗体与独立二级配置窗口**必须**在 `WindowOptions` 中显式设置 `window_min_size`（推荐常规桌面控制面板不低于 `540×460`、紧凑工具主窗不低于 `560×240`、独立配置窗不低于 `600×460`），并在读取与持久化几何边界时按同一最小值钳位，防止用户缩过窄导致内部控件或工具栏被挤出视口。

### 2.2 自绘标题栏

- **结构**：采用 `TitleBar::new().border_b_0().bg(cx.theme().transparent)`。
- **应用标题**：字号 `text_xs()`，字重 `FontWeight::MEDIUM`，文字颜色 `cx.theme().muted_foreground`。禁止在标题中附加技术栈或构建类型后缀（例如 `· Rust`、`GPUI`）。

### 2.3 全局排版与 Theme 基础开关

在 `theme.rs` 的 `Theme::update` 回调中必须固定以下基础字段：

- `theme.font_family = "Microsoft YaHei UI".into()`
- `theme.font_size = px(16.)`
- `theme.radius = px(5.)`
- `theme.radius_lg = px(10.)`
- `theme.shadow = true`
- `theme.focus_ring = false`（禁用组件库自带外扩焦点环，改由本文 `4.3` / `4.4` 节定义的矢量轮廓线绘制）

### 2.4 最小 Cargo 依赖与 Win32 Feature 清单

全新项目初始化 `Cargo.toml` 时必须开启以下核心依赖与最小 Windows API 特性（测试目标需额外启用 `gpui-kit/test-support`）：

```toml
gpui-kit = { version = "0.11", default-features = false, features = ["component", "assets"] }
raw-window-handle = "0.6"
windows-sys = { version = "0.59", features = [
    "Win32_Foundation",
    "Win32_Graphics_Dwm",
    "Win32_UI_Controls",
    "Win32_UI_WindowsAndMessaging",
] }

[dev-dependencies]
gpui-kit = { version = "0.11", default-features = false, features = ["component", "assets", "test-support"] }
```

---

## 3. 色彩与表面层级

### 3.1 Token 隔离约束

- 除 `theme.rs`（以及纯静态常量模块）外，所有 UI 与控件代码**禁止**出现 `rgb(...)`、`rgba(...)`、`hsla(...)` 颜色构造调用。
- 控件态变化（悬停、按下、禁用、选中、聚焦）**必须**使用 `cx.theme()` 语义 Token 及其 `.opacity(...)` / `.blend(...)` 派生。

### 3.2 表面与交互 Token 定义

`theme.rs` 必须同时覆盖有 Mica 材质与无 Mica 回退两种表面值：

| Token | 深色 Mica | 深色回退 | 浅色 Mica | 浅色回退 | 适用表面 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `background` | `#00000000` | `#202020` | `#00000000` | `#f3f3f3` | 窗口根画布 |
| `background`（可选纯黑档） | `#00000078` | `#0a0a0a` | — | — | 深黑模式根画布 |
| `sidebar` / `title_bar` | `#00000000` | `#1c1c1c` | `#00000000` | `#eeeeee` | 侧边导航与标题栏（`title_bar_border` 恒 `#00000000`） |
| `group_box` | `#ffffff0d` | `#2b2b2b` | `#ffffffb8` | `#ffffff` | 设置卡片瓦片底色 |
| `popover` | `#2c2c2c` | `#2c2c2c` | `#f9f9f9` | `#f9f9f9` | 下拉菜单弹层与模态对话框（纯黑档 `#16181c`） |
| `button` / `secondary` | `#ffffff14` | `#ffffff14` | `#ffffffe0` | `#ffffffe0` | 控件常态填充 |
| `button_hover` / `secondary_hover` | `#ffffff1d` | `#ffffff1d` | `#fffffff4` | `#fffffff4` | 控件悬停填充 |
| `button_active` / `secondary_active` | `#ffffff0c` | `#ffffff0c` | `#f2f2f2e0` | `#f2f2f2e0` | 控件按下填充 |
| `accent` | `#ffffff0f` | `#ffffff0f` | `#0000000c` | `#0000000c` | 整行悬停（通常 `opacity(0.65)`）/按下、列表选中 |
| `foreground` | `#f5f5f5` | `#f5f5f5` | `#1a1a1a` | `#1a1a1a` | 正文、主标题、开关边框基准色 |
| `muted_foreground` | `#a3a3a3` | `#a3a3a3` | `#5c5c5c` | `#5c5c5c` | 分区标题、辅助描述、常规图标 |
| `border` | `#ffffff16` ~ `#ffffff18` | `#ffffff16` ~ `#ffffff18` | `#00000016` ~ `#00000018` | `#00000016` ~ `#00000018` | 弹层描边、极弱分割线（透明度 `0.65`） |
| `input` | `#ffffff26` | `#ffffff26` | `#00000024` | `#00000024` | 输入边框基础 Token |
| `overlay` | `#00000078` | `#00000078` | `#00000050` | `#00000050` | 模态对话框全屏遮罩 |
| `switch` | `#ffffff26` | `#ffffff26` | `#00000028` | `#00000028` | 组件库默认开关轨道 Token |
| `switch_thumb` | `#ffffff` | `#ffffff` | `#ffffff` | `#ffffff` | 开关开启态圆点、深色高光基准 |

### 3.3 强调色与危险色约束

- 业务应用允许自定义 `primary`、`primary_hover`、`primary_active`、`slider_bar`、`progress_bar`、`ring` 为品牌主色，深浅模式必须分开校对对比度。
- 参考主题默认在蓝系强调色下使用 `primary_foreground = #ffffff`；当自定义高明度品牌强调色（例如亮黄、浅青）时，**必须**按 WCAG AA 标准（正文对比度 `>= 4.5:1`）配套选择深色（如 `#1a1a1a`）或浅色（`#ffffff`）的 `primary_foreground` / `button_primary_foreground`，禁止强行保留不可读的白字，并保持正文（`foreground`）、辅助说明（`muted_foreground`）与禁用态（`0.45`）的清晰三档对比层级。
- **单视图唯一主强调按钮与对比度底线**：同一视图或对话框内最多保留**一个**填充态 `primary_ring_button` 标示首要行动（其余同级操作采用中性次要按钮）；非禁用正文对比度须达 WCAG AA `>= 4.5:1`，用于识别控件或状态的边界（输入框、关闭态开关边框、聚焦环与独立图标）须达 `>= 3:1`（不包含已有填充底色与 `>= 4.5:1` 文案的按钮装饰性 Preset B 微光高光环），禁止仅依赖颜色区分状态（需辅以图标、文字或下划线）。
- 危险色固定在红系（深色 `#d13438` / `#be2b2f` / `#a52226`，浅色 `#c42b1c` / `#b02315` / `#9a1d11`），前景 `#ffffff`。

---

## 4. 几何、圆角、高光与绘制层级

### 4.1 圆角阶梯

全系统矩形圆角仅允许以下三档加胶囊全圆角，**禁止**自定义其它像素半径：

| 档位名称 | 数值 | 映射字段 / 推导 | 适用元素 |
| :--- | :--- | :--- | :--- |
| CAD 等距内圆角 | `offset_radius(R_out, p)` | `(R_out - 0.8876 * p).max(0.)` | 下拉菜单选项（`offset_radius(10., 5.) ≈ 5.56px`）、步进器上下微按钮与输入内清除按钮（`offset_radius(5., 3.) ≈ 2.34px`）、高亮与聚焦描边 |
| 控件圆角 | `5px` | `cx.theme().radius` | 标准按钮、下拉触发器、单行/多行输入框、步进器外框、侧边导航高亮胶囊、滑条悬停热区 |
| 容器圆角 | `10px` | `cx.theme().radius_lg` | 设置卡片组（首行顶角、末行底角）、下拉弹层面板、模态对话框 |
| 胶囊圆角 | `height / 2` | 动态计算 | 滑动开关轨道（`10px`）、开关圆点（`6px`）、滑条轨道（`3px`） |

### 4.2 `ContinuousCorners` 连续曲率定义

所有非胶囊、非纯圆形的独立圆角矩形表面（控件背景、按钮、输入/下拉容器、分组卡片瓦片、悬停/按下反馈区、焦点边框与边缘高光）**必须**使用连续曲率三次贝塞尔轮廓（不允许直接用 `.bg(...)` + `.rounded*()` 或 `fill(...).corner_radii(corners)` 绘制常规矩形表面）：

- 支持逐角半径 `[tl, tr, br, bl]`（单角圆角或分组卡片首/末行局部圆角）；若某角半径 `<= 0.`，直接输出锐角顶点而不生成贝塞尔弧段。
- 单角沿直边的延伸长度缩放为 `1.65` 倍，并按容器宽高做相邻边比例钳位（若 `tl + tr > width`、`bl + br > width`、`tl + bl > height` 或 `tr + br > height`，统一乘以最小比例因子 `scale <= 1.0`），确保窄尺寸容器不产生自交。
- 以局部正交坐标 `at(along, across)` 描述每个非零圆角（沿当前边为 `along`，向内为 `across`）：
  1. 起点 `move_to / line_to(at(0., 0.))`
  2. 第一段三阶贝塞尔：控制点 `at(0.275, 0.)`、`at(0.6, 0.)`，终点 `at(0.8, 0.2)`
  3. 第二段三阶贝塞尔：控制点 `at(1., 0.4)`、`at(1., 0.725)`，终点 `at(1., 1.)`
- **`1px` 聚焦描边**内缩半像素：`bounds.dilate(px(-0.5))`，内圆角采用 CAD 等距公式 `offset_radius(radius, 0.5)`，线宽 `PathBuilder::stroke(px(1.))`。
- **CAD 等距嵌套圆角公式**：当外矩形四周内留均匀边距 $p$ 时，内嵌圆角矩形半径**必须**由外圆角经 `offset_radius(R_out, p) = (R_out - p * 0.887_555_2).max(0.)` 计算得到，确保直边与 45° 斜向法线间距同为 $p$，禁止对嵌套子元素硬编码固定圆角造成转角挤压（传统圆形圆角 `R - p` 仅是圆弧曲线家族的 `k = 1` 特例，二者同源于“沿 45° 角法线保持等距”的同心几何原理）。
- **例外边界**：几何胶囊/全圆（滑动开关轨道 `10px` 与圆点 `6px`、滑条轨道 `3px` 与双圆滑块 `8px / 5.5px`、曲线控制点）**应当**继续使用 `quad` / `fill(...).corner_radii(...)`；需要系统投影的容器（卡片 `.shadow_xs()`、弹层 `.shadow_md()`、模态框 `.shadow_xl()`）允许保留无背景填充的 `.rounded*()` 仅用于界定阴影外形，实际表面色必须由 `.contour` / `.contour_fill` / `.contour_fill_corners` 绘制。

### 4.3 轮廓高光（`HighlightRing`）

所有次要按钮、主/危险按钮、下拉选择器、文本与数值输入框及数值步进器**必须**叠加 **`0.65px`** 整圈高光描边（`HIGHLIGHT_STROKE = 0.65`），描边区域内缩半线宽 `bounds.dilate(px(-0.325))`，半径取 `offset_radius(radius, 0.325)`，着色采用 `180°`（由上至下）双停靠点线性渐变：

```rust
linear_gradient(
    180.,
    linear_color_stop(ring.top, 0.0),
    linear_color_stop(ring.rest, ring.stop),
)
```

各主题及控件类型的强制参数如下：

| 类别 | `top` 颜色 | `rest` 颜色 | `stop` |
| :--- | :--- | :--- | :--- |
| 深色标准控件（次要按钮 / 下拉 / 输入 / 步进器） | `switch_thumb.opacity(0.16)` | `switch_thumb.opacity(0.08)` | `0.28` |
| 浅色标准控件（次要按钮 / 下拉 / 输入 / 步进器） | `foreground.opacity(0.08)` | `foreground.opacity(0.14)` | `0.82` |
| 主强调 / 危险按钮（Primary / Danger） | `switch_thumb.opacity(0.24)` | `switch_thumb.opacity(0.10)` | `0.28` |

### 4.4 三层绘制顺序与前端代码组织

1. **三层绘制顺序（强制）**：所有带轮廓高光的控件必须拆层按固定顺序挂入子树，禁止把 `pointer_feedback` 放在 `ring_highlight` 之后导致悬停底色覆盖边缘光：
   1) `contour_fill(fill, radius)`（背景底色）
   2) `pointer_feedback(...)`（悬停/按下反馈；禁用态或菜单展开态跳过）
   3) `ring_highlight(ring, radius)`（`HighlightRing` **`0.65px`** 常态整圈高光，CAD 内缩 `-0.325px`）
   4) `focus_ring_layer(...)`（仅获焦/编辑/展开态渲染 **`1.0px`** `cx.theme().ring` 焦点描边，CAD 内缩 `-0.5px`）
   5) 前景内容（文本、无框输入组件、箭头图标）
2. **模块化目录**：通用原语必须按职责拆分于 `controls/` 子模块（`mod.rs`、`card.rs`、`button.rs`、`switch.rs`、`slider.rs`、`dropdown.rs`、`fields.rs`、`stepper.rs`），禁止长期堆叠于单一千行 `controls.rs` 文件中，亦禁止保留无调用的 `#[allow(dead_code)]` 遗留包装函数。

---

## 5. 容器、分组卡片与行布局

### 5.1 分组标题（`section_heading`）

- 样式：`div().px_1().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(cx.theme().muted_foreground)`。
- 间距：标题与所属卡片组间距 `gap_1p5()`（`6px`）；带标题分组之间间距 `gap_4()`（`16px`）；无标题分组之间间距 `gap_3()`（`12px`）。

### 5.2 卡片瓦片组（`card_rows`）

- **禁止**对同类并列设置行使用带整周边框的单个容器内嵌分割线（自由表单编辑卡 `section_card` 内部可用 `.bg(cx.theme().border.opacity(0.65))` 的 `1px` `hairline` 分隔头部与表单）。设置分组必须由 `v_flex().w_full().gap(px(1.5))` 竖排拼接独立行瓦片构成。
- 卡片与瓦片表面色**禁止**使用 `.bg(surface)` + `.rounded*()` 绘制，**必须**通过 `.contour_fill(surface, radius_lg)`（`section_card`）与 `.contour_fill_corners(surface, corners)`（`card_rows`）按连续曲率绘制；`.rounded*()` 仅可附加在带 `.shadow_xs()` 的纯阴影外框层上，禁止同时携带 `.bg(...)`。
- 表格或历史列表贴合 `section_card` 顶部的带底色表头（例如 `table_head`），必须同步使用 `contour_fill_corners` 仅赋顶角 `radius_lg`、底角 `0px`，禁止使用矩形 `.bg(...)` 顶出或截断外角。
- **首尾圆角规则**（`count` 为总行数，`i` 为 0 基索引，`radius = cx.theme().radius_lg`）：
  - `count == 1`：`contour_fill_corners` 与阴影外框四角均为 `radius`，交互悬停层 `pointer_feedback_corners` 四角均传入 `radius`。
  - `i == 0 && count > 1`：仅 `top_left / top_right = radius`，底角为 `px(0.)`（连续曲率填色、悬停层及阴影外框 `.rounded_t(radius)` 保持一致）。
  - `i + 1 == count && count > 1`：仅 `bottom_left / bottom_right = radius`，顶角为 `px(0.)`（连续曲率填色、悬停层及阴影外框 `.rounded_b(radius)` 保持一致）。
  - `0 < i < count - 1`：四角均为 `px(0.)`，无阴影圆角修饰。

### 5.3 标准设置行（`setting_row`）与窄窗口重排顺序

- **尺寸与栏位**：`.flex_wrap().w_full().min_h(px(56.)).px_4().py_3().items_center().gap_x_4().gap_y_1()`（含双行副标题的行**应当**使用 `.py_2p5()`）；左侧标签区 `div().flex_1().min_w(px(96.))`，右侧控件区 `h_flex().ml_auto().flex_shrink_0().justify_end()`。
- **单列页最大宽度**：独立设置列表容器**应当**限制宽度为 `.max_w(rems(56.))`（`896px`）。
- **窄窗口响应式让位顺序**：
  1. **标准桌面宽度（`>= 680px`）**：侧边栏保持 `148px`，设置行保持左右双栏，同组 `card_rows` 内所有行右侧控件右边缘严格对齐。
  2. **一级收折（`< 680px`）**：优先收折左侧导航栏至 `56px` 图标栏，继续保留设置行左右双栏布局。
  3. **二级重排（侧栏已收折后仍不足以同排容纳标签最小宽 `96px` + `gap_x_4` + 控件宽）**：面向窄面板时，**应当**将整组卡片行统一切换为**上下堆叠布局**（标签独占上方整行，控件置左或铺满下方并保留完整可用宽度，避免同一卡片组内部分行左右、部分行上下混排）；若常规桌面窗口已通过最小窗口宽兜底（如 `>= 540px`），亦允许采用单行 `.flex_wrap()` 或标签文本截断兜底。当下拉选择器随窄面板收窄时，触发器与弹出菜单继续共用同一宽度，最小值安全夹限为 `min = 84.0_f32.min(max)`（`max < 84.` 不崩溃），超长选项文本截断并自动提供全文 Tooltip。

### 5.4 整行钻取入口（`navigation_row`）

- **交互模型**：通过 `CardItem::Interactive(Box<dyn FnOnce(Corners<Pixels>) -> Div>)` 接收 `5.2` 计算得到的精确四角半径，并用 `pointer_feedback_corners` 绘制悬停/按下反馈。
- **布局与无障碍**：`min_h(px(56.)).px_4()`、`.focusable().tab_stop(true).role(Role::Button)`；右侧固定放置向右箭头（颜色 `muted_foreground`）；响应鼠标左键点击以及 `Enter` / `Space` 按键；点击后阻止冒泡。

### 5.5 页面骨架、留白阶梯、字号阶梯与图标规范

1. **顶层框架结构**：自上而下为 `titlebar`（`h_9()` = `36px`，两侧最小化/关闭键各 `w_11()` = `44px`）→ 下方主区 `h_flex().flex_1().min_h_0()`（左侧 `sidebar_nav` 固定内边距 `p_2()`；右侧内容区 `v_flex().flex_1().min_w_0()` 含固定不参与滚动画布的 `page_header` 与下方独立 `ScrollHandle + SmoothScroll` 滚动区域）。
2. **页面内留白阶梯**：
   - 一级/二级页面头部：`px_6().pt_2().pb_3().gap_3()`。
   - 带头部滚动内容区：`px_6().pb_6()`（无独立大标题的紧致工具/历史页用 `p_4().gap_3()` 或 `px_5().py_3p5().gap_3()`）。
   - 自由表单大卡片内边距：`p_5().gap_4()`；对话框面板内边距：`p_5().gap_3()`。
3. **字号阶梯（基于 `px(16.)` 根字号）**：
   - 一级标题 / 面包屑各级标题：`text_xl().font_weight(FontWeight::SEMIBOLD)`（`20px`）。
   - 对话框 / 恢复卡片标题：`text_base().font_weight(FontWeight::SEMIBOLD)`（`16px`）。
   - 设置项标题 / 按钮 / 下拉选项 / 正文：`text_sm()`（`14px`，交互标题 `FontWeight::MEDIUM`）。
   - 分区标题（`section_heading`）、标题栏应用名、副标题说明：`text_xs()`（`12px`）。
4. **图标与光学对齐规范**：统一使用纯线框矢量图标（或 `1.35px ~ 1.5px` 描边 `PathBuilder` 路径），导航栏图标固定 `18×18px`，控件/下拉/列表内常规图标固定 `14×14px`（`.small()`），微按钮内部图标 `12×12px`（`.xsmall()`）；禁止在同一界面混用粗黑实心与细线框两套风格图标。
   - **图标侧光学补偿**：带“左侧图标 + 右侧文案”的按钮，图标图形外框自带视觉留白，**应当**在图标侧内边距微收约 `2px`（例如 `pl(px(10.)).pr(px(12.))`）；播放三角 `▶` 等非对称几何图标应向视觉尖端微偏 `+1~2px`。
   - **等宽数字与锁宽防抖**：进度百分比、计数、计时器等动态数字必须使用等宽数字或锁定最大宽度，按钮触发异步文案切换（如“保存 → 保存中…”）时锁定按钮宽度，防止邻近控件横向跳动。
   - **文本选择隔离**：只读路径、版本号、错误详情等数据保持可选中/可复制；按钮、拖拽滑块、选项卡标签等交互控件禁止触发意外文本高亮。

---

## 6. 控件规范

### 6.1 按钮

- **尺寸与结构**：
  - 标准/强调/危险按钮：高 `h_8()`（`32px`）、最小宽 `rems(4.375)` ~ `rems(4.5)`、`px_3()` ~ `px_3p5()`、文本 `.text_sm().font_weight(FontWeight::MEDIUM)`。
  - 行内微按钮（Inline）：高 `h_7()`（`28px`）、`px_2p5()`。
  - 遵循 `4.4` 节三层顺序：`contour_fill` -> `pointer_feedback` -> `ring_highlight`。若复用 `gpui_kit::component::button::Button` 承担次要、主强调、危险或透明工具栏按钮，**禁止**直接使用组件库 `.secondary()` / `.primary()` / `.danger()` / `.ghost()` 默认圆形 `quad` 填充与 `.outline()` / `.shadow_2xs()`；**必须**在内部 `Button` 上应用 `.custom(ButtonCustomVariant::new(cx).foreground(fg)).rounded(ButtonRounded::None)` 剥离自带背景与圆角，并交由外层 `ring_button`、`primary_ring_button`、`danger_ring_button` 或 `ghost_button` 按连续曲率统一绘制常态底色（或选中态底色）、悬停/按下 `pointer_feedback` 与 `HighlightRing`（禁用态外层直接用 `.opacity(0.45)`，防止内部 `.disabled(true)` 二次变暗）。仅窗口标题栏紧贴边缘的原生矩形按钮允许保持 `ButtonRounded::None` 直角。
- **状态表**：

| 状态 | 次要按钮底色 | 高光描边 | 文本色 | 禁用透明度 |
| :--- | :--- | :--- | :--- | :--- |
| 常态 | `cx.theme().button` | `HighlightRing`（4.3 节） | `cx.theme().button_foreground` | — |
| 悬停 | `cx.theme().secondary_hover`（`160ms`） | `HighlightRing` | `cx.theme().button_foreground` | — |
| 按下 | `cx.theme().secondary_active`（`110ms`） | `HighlightRing` | `cx.theme().button_foreground` | — |
| 禁用 | `cx.theme().button` | `HighlightRing` | `cx.theme().button_foreground` | `0.45` |

- **交互与约束**：标准按钮及行内按钮均需设置 `.focusable().tab_stop(true).role(Role::Button).aria_label(...)`，并同时响应鼠标点击与 `Enter` / `Space`；禁用态不触发回调且不注册 `pointer_feedback`。

### 6.2 下拉选择器

- **尺寸与结构**：
  - 触发器：高 `h_8()`（`32px`）、内边距 `px_2p5()`、元素间距 `gap_2()`、圆角 `cx.theme().radius`（`5px`）；严格按 `4.4` 节三层顺序构建（`contour_fill` -> `pointer_feedback` -> `ring_highlight` -> `focus_ring_layer`）。静态宽度 `TRIGGER_LABEL_INSET = 56.`；触发器与菜单最小宽均夹限为 `>= 84.`。
  - 宽度计算（`resolve_equal_select_width`）：
    - CJK 字符保底单字宽 `14.5px`，整串测宽乘以安全系数 `1.06`。
    - 全局采用严格等宽策略（`SelectWidth::Fit(max)`，禁止使用 `FitSelected` 造成触发器窄于菜单）：`(w, w)`，其中 `min = 84.0_f32.min(max)`、`w = (widest_option + TRIGGER_LABEL_INSET).clamp(min, max)`（防止窄面板 `max < 84.` 时 `clamp` panic）。
  - 指示箭头：`animated_chevron`（`size(px(14.))`，线宽 `1.35px`），展开时旋转 `180°`。
  - 弹出菜单：高受视口空间与最大 `300px`（或 `rems(21.)`）双重限制；容器采用 `.rounded(cx.theme().radius_lg).contour(Some(popover), Some(border), popup_radius).shadow_md()`；四周内边距固定 `5px`（`MENU_PADDING = 5.`），选项行高 `28px ~ 30px`、行间 `3px`、距触发器间隙 `4px ~ 7px`、选项高亮圆角必须通过 `offset_radius(popup_radius, 5.)`（约 `5.56px`）计算以保证与外框 `10px` 连续曲率严格等距。
- **状态表与组合规则（互斥单层底色）**：
  - 触发器底色与高光同 `6.1`；可点击项数量为 `0` 时整控件 `opacity(0.45)` 且禁止展开。
  - 展开态触发器停用 `pointer_feedback`，并在 `130ms` 内通过 `focus_ring_layer` 绘制 `1px` `cx.theme().ring` 边框；关闭时同步淡出。
  - 弹出与收起动画：展开 **`130ms ease_out_cubic`**（附带 `max_h` 从 `28% → 100%` 高度裁切展开、触发边锚定与 `±10px` 位移）；关闭时保留 **`100ms ease_in_out_cubic`** 非阻塞淡出收拢（`0 → ∓6px` + `max_h 100% → 75%`，退场不拦截鼠标点击与调试边界，连续点击可立即开启另一菜单）。
  - **选项行三维状态严格分离**：
    1. **已选中（Selected）**：仅由固定在每行最右侧 `14×14px` 占位槽中的 `primary` 勾选图标表达（未选中行仍保留等宽占位，禁止导致文本跳动）。
    2. **当前指向（Hover / Active）**：鼠标 `.on_hover` 与键盘方向键共用同一个当前指向索引 `active_index`；命中该行时仅绘制**单层**连续曲率 `contour_fill(accent, option_radius)`（禁止在底色之上再叠加第二层 `pointer_feedback` 造成亮度翻倍）；非指向行挂载 `pointer_feedback(..., accent.opacity(0.65), accent, option_radius)`。
    3. **键盘焦点（Keyboard Focus）**：仅在键盘展开或使用 `Up`/`Down` 移动且鼠标尚未接管时，于指向行叠加 `1.0px` `focus_ring_layer(cx.theme().ring, option_radius)`，使键盘焦点与鼠标悬停明确可辨。
    - 如此「选中 ✓」与「当前指向/悬停」可干净共存而绝不拥挤。
- **交互与约束**：自动比较上下可视空间决定向上或向下展开，应用 `.snap_to_window()`；键盘焦点下支持 `Space` / `Enter` / `Up` / `Down` 展开、方向键移动高亮、`Enter` / `Space` 确认、`Esc` / `Tab` / 区域外点击关闭；标签超宽截断时自动补充全文 Tooltip。

### 6.3 开关（`win11_switch`）

- **尺寸与结构**：
  - 整体宽高严格固定为 `40×20px`（`radius = 10px`）；圆点常态直径严格固定为 **`12px`**（上下与左右初始边距 `4px`，行程 `16px`）。
  - 禁止在悬停时改变圆点或外框尺寸；仅在左键按住未松手时允许圆点沿轨道方向轻微拉伸 `12px → 15.5px`（`110ms` 内缩锚定），松手回弹滑动。
- **状态表**：

| 状态 | 轨道底色 | 轨道描边 | 圆点颜色 | 圆点位移 / 形态 |
| :--- | :--- | :--- | :--- | :--- |
| 关闭·常态 | `transparent` | **`1.1px`** `foreground.opacity(0.62)` | `muted_foreground` | 左端 `x = pad` |
| 关闭·悬停 | `accent`（`130ms`） | **`1.1px`** `foreground.opacity(0.80)` | `foreground.opacity(0.85)` | 左端 `x = pad` |
| 关闭·按下 | `secondary_active`（`90ms`） | **`1.1px`** `foreground.opacity(0.80)` | `foreground.opacity(0.85)` | 左端 `x = pad`，`12→15.5px` 微拉 |
| 开启·常态 | `primary`（`190ms`） | 同背景色 `primary` | `switch_thumb` | 右端 `x = pad + travel` |
| 开启·悬停 / 按下 | `primary_hover` / `primary_active` | 同当前背景色 | `switch_thumb` | 右端内缩 anchors，`12→15.5px` 微拉 |
| 禁用 | 保持对应态样式 | 保持对应态样式 | 保持对应态样式 | 整体 `150ms` 平滑渐变至 `opacity(0.45)` |

- **交互与约束**：圆点位移动画使用 `190ms smooth_value`（无弹簧回弹，与轨道底色混合同步）；挂载 `Role::Switch`、`aria_selected(on)`、`aria_label(...)`；支持左键点击以及 `Space` / `Enter` 切换。

### 6.4 数值步进器（`number_stepper`）

- **尺寸与结构**：外框 `w(rems(8.125)).h_8().pr(px(3.))`（`130×32px`），圆角 `cx.theme().radius`（`5px`），按 `4.4` 节顺序挂载 `contour_fill(button)` -> `pointer_feedback(button_hover, transparent)`（仅未聚焦态 `160ms` 外框悬停）-> `ring_highlight(control_highlight)` -> `focus_ring_layer(130ms)`。左侧嵌入无原生框文本输入（`appearance(false).p_0().pl_2p5()`）；右侧放置两个 `26×26px`（`size(px(26.))`）上下调节按钮，构成上/下/右三向 `3px` 均匀内距，点击热区采用 `pointer_feedback`、CAD 等距圆角 `offset_radius(radius, 3.)`（约 `2.34px`）、`accent` 悬停 / `secondary_active` 按下。
- **交互与约束**：按住增减按钮超过 **`500ms`** 触发连发，连发间隔 **`65ms`**；焦点状态下响应 `Up` / `Down` 方向键及鼠标滚轮 `±1` 步进；输入在聚焦失焦或提交时按上下界及整数步长校正。

### 6.5 文本输入框、数值输入框与滑条

- **通用单行/多行文本输入（`ring_input` / `ring_textarea`）**：
  - 禁止直接使用 `gpui_kit::Input` / `Textarea` 默认灰框与聚焦外环。**必须**用无原生外观（`.appearance(false).p_0()`）嵌入 `ring_input`（`h_8()`、`px_2p5()`）或 `ring_textarea`（`p_2()`），外层统一绘制 `contour_fill(button)` -> `pointer_feedback(button_hover, transparent)`（仅未聚焦态 `160ms` 外框悬停）-> `ring_highlight(control_highlight)` -> `focus_ring_layer(130ms)`；内置清除微按钮圆角使用 `offset_radius(radius, 3.)`。
  - **占位符完整可见与工具栏防挤压**：输入框的 `min_w` / `max_w`（或固定 `w`）必须预留完整 `placeholder` 文案 + 前置图标 + 左右内边距 + 右侧清除微按钮的冗余空间（禁止截断暗色提示词）；当搜索框与分页、筛选器、操作按钮处于同一工具栏时，必须采用 `flex_wrap()` 两组折叠排版，确保缩至 `window_min_size` 最小宽度时工具栏自动换行，绝不挤压搜索框或将右侧按钮挤出视口。
- **自绘数值输入框（`number_text`）**：
  - 单独使用时高 `32px`，配属滑条时高 `28px`；按 `4.4` 节严格顺序构建：`contour_fill` -> `pointer_feedback` -> `ring_highlight` -> `focus_ring_layer(130ms)`；支持 `Enter` 提交、`Esc` 还原、`Ctrl+A` 全选、`Ctrl+V` 粘贴、`Backspace`/`Delete`/左右/`Home`/`End`（含 `Shift` 选区）。
- **滑条（`win11_slider` / Slider）**：
  - **禁止**混用组件库默认 `Slider`；必须统一使用自绘双圆滑块。
  - 热区高 `28px`，`pointer_feedback` 圆角 `cx.theme().radius`（底色 `accent.opacity(0.55)` / `accent`）；两端点击与拖拽边距 `TRACK_INSET` 为 `8px ~ 10px`。
  - 轨道高 `6px`、圆角 `3px`：底轨 `slider_bar.opacity(0.22)`，已激活进度段 `slider_bar`。
  - 滑块为同心双圆：外环半径 `8px`（`slider_bar.opacity(0.65)`），内芯半径常态 `5.5px`（悬停或拖拽时 `160ms` 轻扩至 `6.5px`，`slider_thumb`）；点击轨道空白处支持 **`190ms`** 平滑滑移至目标点（仅在发生 `MouseMove` 拖动后切换为 **`0ms`** 1:1 跟手，禁止在 `MouseDown` 当帧即置拖拽态导致单击瞬移）；挂载 `Role::Slider` 与键盘 `Left/Right/Up/Down` 步进支持。

### 6.6 侧边导航栏

- **响应式断点与平滑折叠**：视口宽度 `< px(680.)` 自动切换为紧凑宽度 `px(56.)`（仅居中图标 + Tooltip 提示）；`>= px(680.)` 为展开宽度 `px(148.)`（图标 + 单行截断标签，`px_2p5().gap_2()`）。侧栏宽度变更支持 **`200ms`** 平滑过渡与文字标签同步渐隐。
- **高亮指示**：采用 `smooth_spring` 驱动滑动高亮胶囊（胶囊高 `rems(2.25)`、行步进 `rems(2.5)`、圆角 `cx.theme().radius`、填充 `cx.theme().sidebar_accent`）。
- **状态约束**：**已选中导航项的 `hover_fill` 与 `press_fill` 必须为 `cx.theme().transparent`**，禁止在选中胶囊上叠加第二层悬停背景；未选中项悬停为 `sidebar_accent.opacity(0.65)`。图标统一 `18×18px`、描边 `1.5px`（选中态 `primary`，未选中态 `muted_foreground`）。

### 6.7 二级子页与面包屑

- **入口与退出**：禁止用额外弹窗或行内小按钮承载完整子页面；统一使用 `5.4` 节整行 `navigation_row` 进入，且子页底部**禁止**放置孤立的「关闭」按钮。用户点击左上角一级标题、按 `Esc` 键或点击侧边导航即可退出返回。
- **标题栏排版对齐（强制）**：
  1. 一级标题（例如「显示」）进入二级页时**坐标位置必须绝对保持不变**，**左侧禁止添加返回箭头**；字体保持 `text_xl().font_weight(FontWeight::SEMIBOLD)`，颜色转为 `muted_foreground`（悬停亮至 `foreground`）表示可点击返回。
  2. 一级标题与二级标题之间用 `chevron_right`（`10×14px`，线宽 `1.35px`）分隔，外层容器间距对称（`gap_3()`），箭头需纵向居中微调 `.pt(px(1.))` 以匹配大号中文基线。
- **转场动画**：`> 二级标题` 面包屑从 `-20px` 以 **`260ms ease_out_cubic`**、下方页面内容区从 `-28px` 以 **`270ms ease_out_cubic`** 同步**向右滑入**；退回一级页时以 **`230ms ease_out_cubic`** **从 `+24px` 反向滑回**，方向形成闭环。

### 6.8 模态对话框

- **适用范围**：仅限不可逆删除确认或复杂多步弹窗；轻量配置优先使用 `6.7` 节二级子页。
- **视觉规范与动画**：全屏遮罩 `bg(cx.theme().overlay.opacity(alpha)).p_5()`（注意 `Hsla::opacity` 自带乘法，禁止再传 `overlay.a * alpha`）；对话框面板背景 `cx.theme().popover`、圆角 `cx.theme().radius_lg`、**无边框描边**、`.shadow_xl()`；入场时遮罩与面板同步以 **`250ms ease_out_curve`**（遮罩 `220ms`）淡入（面板附带 `8px` 上移），退场时同步以 **`180ms`** 非阻塞淡出（关闭期不阻挡底层交互）。

### 6.9 五类提示与反馈选型规范（Tooltip / Toast / Inline Error / Inline Alert / Modal）

按交互打断程度与信息生命周期将提示严格分为五类，各自遵循 Win11 Fluent 2 视觉外观，禁止越界混用：

| 提示类型 | 适用场景 | 生命周期与规范 | 禁止用法 |
| :--- | :--- | :--- | :--- |
| **Tooltip（悬停气泡）** | 仅用于**纯图标按钮**（`+`/`-`/关闭/返回/操作图标）、**文本被截断的单元格/标签**、**非直观参数/技术术语解释**或特殊快捷操作提示 | 鼠标悬停触发（同组工具栏**首次延迟 `400–600ms`**，已弹出后移向相邻兄弟图标时 **`0ms` 秒切**，移出整组后重置），简短明确（`1~2` 句），不阻塞操作 | **严禁冗余提示**：禁止给自带文字/状态的开关（如“已开启/已关闭”）、常规带文案按钮（如“新建”“删除”“应用”）、常规步进器、非截断下拉框（如“选择当前显示器”）或自解释控件加 Tooltip |
| **Toast（悬浮轻提示）** | **操作结果即时反馈**（保存/应用/重置/删除/导入导出/更新检查无新版本等已完成后的一过性通知） | 底部居中悬浮（`floating_toast`），不挤占页面布局；普通/成功提示 **`3.0s`** 自动消失，错误提示 **`4.5s`** 自动消失，悬停或获焦时暂停计时；含撤销（Undo）或关键后续操作的 Toast 不得短时自动消失（`>= 5s` 或等待用户操作）；入场 `200ms` / 退场 `160ms` | **禁止**把“已应用/已保存/已导出/已重置”写进永久占位的页面内 `Alert` 横幅 |
| **Inline Error（表单就地校验）** | **具体输入控件或参数校验失败**（数值超限、格式非法、必填项为空、高级参数组合不合法等） | 紧贴出错字段或当前表单区块下方显示，用户修正输入或恢复合法状态后立即消失 | **禁止**仅用一闪而过的 `Toast` 报错却不指明哪个输入字段有误 |
| **Inline Alert（页面级持久横幅）** | **持续存在的系统状态、硬件限制、进行中的后台加载或需用户手动处理的可操作阻断**（如写入失败需点击“重试”、发现新版本待更新、系统权限/硬件前置条件提示、后台资源加载中） | 保留在页面或卡片内固定位置，随状态解除或操作完成而消除 | **禁止**用于一次性“操作成功”结果反馈 |
| **Modal（模态确认弹窗）** | **不可逆高风险破坏性操作**（如清空全部历史记录、删除预设、覆盖或重置关键配置）或必须立即决策的阻塞流程 | 居中模态遮罩弹出，明确说明影响并提供“确认 / 取消”操作，未决前阻断底层误触 | **禁止**对常规保存/切换或可逆微调弹模态框打断用户 |

**文案与确认补充准则**：按钮一律**动词开头**（如“保存配置”“删除预设”，禁用“确定 / 是 / 否”）；开关标签描述**开启态行为**（禁止“不要发送…”类双重否定）；归档/移入回收站等可逆动作优先“立即执行 + Toast 撤销”，不可逆删除弹窗须在标题点名操作与对象（如 `删除“配置 A”？`）；就地错误写明修复方式而非指责或感叹号；空状态须说明用途并给出下一步 CTA。

---

## 7. 动效与滚动

### 7.1 动效时长参数表（v1.2 · Desktop Craft 校准）

避免 `ease_out_quint()` 在 60Hz 下过激闪现，同时相比传统 `ease_out_cubic` 提升首帧响应明快度；默认入场与通用过渡统一采用 **`ease_out_curve`**（精确对应 CSS `cubic-bezier(0.23, 1.0, 0.32, 1.0)`，短退场可配合 `ease_in_out_cubic`），确保每个交互响应迅速、无过冲回弹、可随时中途反向打断，且主动拖拽/实时数据保持 `0ms` 1:1 跟手：

| 交互对象 | 入场 / 触发时长 | 退场 / 收起时长 | 缓动函数 / 位移参数 |
| :--- | :--- | :--- | :--- |
| 指针按下反馈 (`press`) | `110ms`（开关 `90ms`） | `110ms`（开关 `90ms`） | `ease_out_curve` / 过渡填色（不缩放按钮） |
| 指针悬停反馈 (`hover`) | `160ms`（开关 `130ms`） | `160ms`（开关 `130ms`） | 按钮 / 行 / 输入外框 / 步进器 / 开关 |
| 禁用态透明度渐变 (`enabled ↔ 0.45`) | `180ms`（开关 `150ms`） | `180ms`（开关 `150ms`） | 透明度线性过渡 |
| 输入框 / 步进器聚焦框 / 状态提示条 | `130ms` / `210ms` | `160ms`（提示条） | `ease_out_curve` · 提示条 `+8px` |
| 悬浮轻提示 (`Toast` · `floating_toast`) | `200ms` | `160ms` | 入场 `ease_out_curve` `+10px` / 退场 `ease_in_out_cubic` `+6px`，常规 `3.0s` / 错误 `4.5s` |
| 下拉菜单弹出与收起 | `130ms` | `100ms`（非阻塞退场） | `ease_out_curve` 展开 `max_h(28%→100%)` + `±10px`；`ease_in_out_cubic` 收拢 `max_h(100%→75%)` + `∓6px` |
| 滑块点击滑移 / 内芯微扩 (`5.5→6.5px`) | `190ms` / `160ms` | `190ms` / `160ms` | 点击平滑滑移（`MouseMove` 主动拖动后 `0ms` 跟手） |
| 下拉展开边框 / 箭头旋转 / 开关底色与圆点滑移 | `130ms` / `140ms` / `190ms` | `90ms` / `140ms` / `190ms` | 无过冲回弹平滑过渡 |
| 开关圆点按住微拉 (`12→15.5px`) | `110ms` | `110ms` | 开启态向内缩 anchor |
| 同级页面切换 (`entrance`) | `190ms` | — | `ease_out_curve` · `12px` 上移 |
| 模态弹窗及遮罩 | `250ms`（遮罩 `220ms`） | `180ms`（非阻塞淡出） | `ease_out_curve` · 遮罩 `overlay.opacity(alpha)` + **`8px`** 上移 |
| 侧边栏折叠 (`148px ↔ 56px`) | `200ms` | `200ms` | 导航标签透明度渐变 |
| 条件行展开与折叠 (`expand_progress` / `reveal_row`) | `260ms` | `210ms` | `max_h(max_height * t)` + `opacity(t)` + `-8px * (1 - t)` |
| 二级子页滑入 / 滑回 (`slide_entrance` / `slide_return`) | `220ms` | `180ms` | `ease_out_curve` · **`-14px`** 进 / **`+12px`** 回（面包屑 `210ms` **`-12px`**） |
| 侧边导航胶囊 | 物理弹簧 | 物理弹簧 | `smooth_spring`（`220ms`, **`1.0`** 临界阻尼零回弹） |

### 7.2 条件显现生命周期

受前置开关控制显隐的关联行，组件挂载条件**必须**为 `expanded || progress > 0.001`，禁止仅按 `expanded` 布尔值卸载，避免收起动画未播放即瞬时消失。展开后控件必须能够在动画结束时接收点击（测试验证详见 `8.2`）。

### 7.3 鼠标滚轮平滑滚动（`SmoothScroll`）

- 必须跳过高精度触控板事件（`event.delta.precise() == true`）并遵守系统动画策略（Win32 `SPI_GETCLIENTAREAANIMATION == 0` 时直接直通原生滚动）。
- 帧步进公式：`alpha = 1. - (-12. * dt).exp()`（`dt` 钳位在 `[0.001, 0.05]` 秒）；当 `|target - current| < 0.5px` 时直接对齐目标并结束调度循环。
- 切换一级页面或切换路由视图时，必须调用 `.reset()` 重置滚动目标状态并归零偏移。

### 7.4 动效减法门禁、编排原则与减少动态降级

1. **高频与键盘零动画门禁**：由键盘快捷键、命令面板、方向键导航触发的切换以及日均 `100+` 次高频操作**禁止**添加进退场动画；图表与监控数据仅在用户主动变更状态时动画，严禁每次挂载重播装饰动画；通用场景维持无动画或瞬切，保留 GPUI 原生 `top`/`left`/`max_h` 立即模式动画路径。
2. **每容器单层入场与不阻塞交互**：面板滑入或渐变入场时，其内部子项须已直接就位，**禁止**“父容器入场 + 子列表逐行 stagger”双重等待；退场须全部子项同步快速收起；任何入场/退场过程中不得拦截用户即时点击或键盘输入。
3. **减少动态效果降级（`!animations_enabled()`）**：当 Windows `SPI_GETCLIENTAREAANIMATION == 0` 时，除关闭 `SmoothScroll` 滚轮惯性外，界面转场与展开控件**应当**跳过位移动画（`top`/`left` 位移归零），仅保留极短（`<= 150ms`）透明度渐变或即时颜色/状态切换。

---

## 8. 实现约束与验收条件

### 8.1 GPUI 渲染禁令

1. **禁止非对称边框与圆角混用**：禁止对带 `.rounded(...)` 的元素调用 `.border_t_1()` / `.border_b_1()` 等部分边宽方法；GPUI 矩形着色器会在弧角交界处渲染黑色三角伪影与异形斜边。
2. **禁止常规圆角矩形使用圆形 `quad` 填充或依赖 `.overflow_hidden()` 裁剪**：GPUI 裁剪区域为轴对齐矩形，且 `.bg(...)` + `.rounded*()` / `fill(...).corner_radii(corners)` 均为圆弧角而非连续曲率；卡片瓦片、悬停反馈区、表头与圆角按钮**必须**使用 `ContinuousCorners` / `paint_fill_corners`（禁用在非阴影矩形元素上附带 `.rounded*()`；仅允许无 `.bg(...)` 的 `.shadow_*()` 容器及几何胶囊/圆形使用圆弧 `quad`）。
3. **禁止使用 `ButtonCustomVariant::color` 绘制常规不透明按钮底色**：组件库会将非零 `color` 与底色做混合且附带圆形 `quad`；`ButtonCustomVariant::new(cx).foreground(fg)` 仅用于将内嵌 `Button` 背景置为全透明并交由外层 `contour_fill` + `pointer_feedback` 渲染。
4. **禁止单向顶部高光在顶部 20% 处降至透明 `0.0`**：控件下半圈与底边必须保持可辨识的闭合轮廓线（依从 `4.3` 节 Preset B 参数）。
5. **禁止在 UI 测试中使用物理 `std::thread::sleep` 等待动画**：`gpui-base` 读取测试环境虚拟时钟，测试内等待 `reveal_row` / `transition()` 结束必须使用 `window.executor().advance_clock(Duration::from_millis(...))` 并触发重绘。
6. **禁止以 `show: false` 创建窗口后绕过 GPUI 直接调用 Win32 `ShowWindow`**：`gpui-windows` 创建底层 `HWND` 时使用 `CW_USEDEFAULT`，并在 `show: false` 时将按 DPI 缩放后的 `window_bounds` 缓存在 `initial_placement`，直到 `window.activate_window()` 才执行 `SetWindowPlacement`；若仅调用原生 `ShowWindow`，窗口将停留在 `CW_USEDEFAULT` 尺寸（约占屏幕宽度 75%）。完成 DWM / Mica 初始化后必须通过 `window.activate_window()` 显式激活显示窗口。

### 8.2 自动化验收门禁

任何符合本规范的代码提交，发布前必须全部通过以下五项检查（前 1、2、5 项静态规则及 `ShowWindow` 告警可直接运行 [scripts/audit.ps1](../scripts/audit.ps1) 验证通过）：

1. **硬编码颜色审计**：扫描除 `theme.rs` 及纯静态常量提示文件外的全部 `.rs` 源码，匹配正则 `\b(rgb|rgba|hsla)\s*\(` 结果必须为 **0 命中**。
2. **连续曲率审计**：
   - `paint_fill_corners` 中**禁止**出现 `paint_quad(...).corner_radii(corners)`；
   - 卡片与圆角控件中**禁止**出现 `.bg(...)` 与 `.rounded*()` 组合；
   - 扫描 UI `.rounded*(` 仅允许出现在含 `.shadow_*()` 且无 `.bg(...)` 的投影容器及 `ButtonRounded::None` 直角元素上。
3. **代码格式**：`cargo fmt --check`（工作区为 `cargo fmt --all -- --check`）退出码 `0`。
4. **单元与渲染测试**：`cargo test --locked` 全量通过，无绕过/跳过关键断言。
5. **多尺寸布局回归**：至少覆盖标准宽度与紧凑收折断点（如 `< 680px` 与典型桌面宽度）下的控件边界及条件展开可交互测试。

### 8.3 视觉变更编译前预览流程

- **触发条件（必须）**：新建页面或新控件、重排界面布局，或调整视觉参数（圆角、高光/边框宽度、卡片切缝、色彩 Token、CAD 偏移内距、悬停/动效表现）时，修改 Rust 源码与执行实际编译前**必须**先交付一版可交互 HTML/Canvas 预览页，待用户确认后再写入源码并构建。
- **预览要求**：必须使用与 `4.2` 节一致的三次贝塞尔连续曲率路径及 `offset_radius` 数学公式渲染（禁止仅用普通 CSS `border-radius` 粗略代替），提供深/浅 Mica 与回退主题切换、1× 实景交互（悬停/按下/展开/切换）以及局部放大细节对比（涉及描边或嵌套偏移时需附 3×~4× 放大及法线间距标尺）。
- **豁免边界**：纯业务/后端逻辑修改、不涉及视觉表现的缺陷修复（例如修复已有窗口初始尺寸未落地激活）、仅复用既有规范原语的常规配置项增删，或用户明确指令“直接修改并构建”时，允许跳过预览直接编译。

### 8.4 桌面极端数据与无障碍闭环清单

- **极端数据压力测试**：关键界面须经受超长无空格路径/URL/邮箱（换行与防撑破）、中英德文本翻译膨胀（`+30%` 长度）、`0 / 1 / 1000+` 列表态（空态、单行、虚拟/懒渲染滚动）、`< 680px` 窄窗重排与高 DPI 放大检验；任何截断文案（`ellipsis`）**必须**提供 Tooltip 或详情页回看完整内容的路径。
- **键盘与焦点闭环**：复杂控件（滑条、自定义面板）须提供键盘方向键等效替代（WCAG 2.5.7）；`Esc` 按弹出栈自顶向下逐层关闭（Tooltip → 菜单 → 模态弹窗）；模态弹窗打开时锁定底层点击与焦点（焦点进入弹窗），关闭后焦点须归还原始触发控件；装饰高光/叠加层不得截获底层点击事件。

---

## 9. 未列举组件的扩展推导规则

当开发本规范未单独列出细则的新组件或新页面时，必须按以下 6 条规则推导并审查实现：

1. **容器归属**：任何成组配置项必须置于 `card_rows` 中，遵循 `gap(px(1.5))` 切缝与 `10px` 连续曲率外围转角；纯只读信息面板采用 `.rounded(radius_lg).shadow_xs().contour_fill(group_box, f32::from(radius_lg))`（禁止直接 `.bg(group_box).rounded(radius_lg)`）。
2. **控件尺寸对齐**：放入 `setting_row` 右侧的任意新交互控件，高度必须对齐 `h_8()`（`32px`），或带内嵌轨道时对齐 `28px`；圆角固定选用 `radius`（`5px`），内嵌子微控件圆角通过 `offset_radius(outer, inset)` 保持等距偏移。
3. **交互反馈一致**：所有可点击表面必须接入 `pointer_feedback` 或 `pointer_feedback_corners`（`hover 160ms` / `press 110ms`），禁止无过渡状态切换或仅靠光标形状变化提示可点击性。
4. **轮廓与焦点分离**：静态与常态轮廓按 `4.4` 节严格顺序绘制 `contour_fill` -> `pointer_feedback` -> `ring_highlight`；仅在聚焦、编辑或菜单展开时于 `130ms ~ 220ms` 内通过 `focus_ring_layer` 叠加 `1px` `cx.theme().ring` 描边。
5. **层级与动画匹配**：页面内新建分段面板（非顶级导航切换）向右滑入时使用 `slide_entrance(..., -14.)`；新增浮层（菜单/提示泡/轻量浮窗）统一使用 `popover` 底 + `1px` `border` + `shadow_md()`；阻塞确认层才允许使用无边框 `popover` + `shadow_xl()` + `overlay`。
6. **无障碍同步**：新建任何自定义 `canvas` 或 `div` 交互控件时，同步补全 `Role`、`focusable()`、`tab_stop(true)`、`aria_label` 与键盘 `Enter` / `Space` / `Esc` 响应，缺失即判定为未完成。
