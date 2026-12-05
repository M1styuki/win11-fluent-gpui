# 第 6 章：控件与反馈规范

## 6.1 按钮

- **尺寸**：标准/强调/危险按钮高 `h_8()`（`32px`）、最小宽 `rems(4.375) ~ rems(4.5)`、`px_3() ~ px_3p5()`、文本 `.text_sm().font_weight(FontWeight::MEDIUM)`；行内微按钮高 `h_7()`（`28px`）、`px_2p5()`。
- **包装规则**：遵循 `4.4` 节五步绘制顺序。若复用 `gpui_kit::component::button::Button`，**禁止**使用 `.secondary()` / `.primary()` / `.danger()` / `.ghost()` 默认风格与 `.outline()` / `.shadow_2xs()`；**必须**施加 `.custom(ButtonCustomVariant::new(cx).foreground(fg)).rounded(ButtonRounded::None)`，交由外层 `ring_button` / `primary_ring_button` / `danger_ring_button` / `ghost_button` 按连续曲率统一绘制（标题栏贴边原生按钮可保持直角 `ButtonRounded::None`）。
- **无障碍与禁用**：设置 `.focusable().tab_stop(true).role(Role::Button).aria_label(...)`，响应鼠标点击与 `Enter` / `Space`；禁用态直接在外层设置 `opacity(0.45)`（不在内部重复 `.disabled(true)`），且不挂 `pointer_feedback`、不触发回调。

| 状态 | 次要按钮底色 | 高光描边 | 文本色 | 透明度 |
| :--- | :--- | :--- | :--- | :--- |
| 常态 | `cx.theme().button` | `HighlightRing`（4.3 节） | `cx.theme().button_foreground` | `1.0` |
| 悬停 | `cx.theme().secondary_hover`（`160ms`） | `HighlightRing` | `cx.theme().button_foreground` | `1.0` |
| 按下 | `cx.theme().secondary_active`（`110ms`） | `HighlightRing` | `cx.theme().button_foreground` | `1.0` |
| 禁用 | `cx.theme().button` | `HighlightRing` | `cx.theme().button_foreground` | `0.45` |

## 6.2 下拉选择器

- **触发器**：`h_8()`（`32px`）、`px_2p5()`、`gap_2()`、圆角 `cx.theme().radius`（`5px`）；严格按 `4.4` 节顺序构建；`TRIGGER_LABEL_INSET = 56.`。
- **等宽策略（`resolve_equal_select_width`）**：
  - CJK 字符按 `14.5px` 保底测宽，整串乘以 `1.06` 安全系数。
  - 全局采用严格等宽 `SelectWidth::Fit(max)`（禁止 `FitSelected`）：`min = 84.0_f32.min(max)`、`w = (widest_option + TRIGGER_LABEL_INSET).clamp(min, max)`，使触发器与菜单同宽且最小夹限区间有序。
- **指示箭头**：`animated_chevron`（`size(px(14.))`，线宽 `1.35px`），展开时旋转 `180°`（`140ms`）。
- **弹出菜单**：最大高度受视口与 `300px`（或 `rems(21.)`）双重限制；外框 `.rounded(cx.theme().radius_lg).contour(Some(popover), Some(border), popup_radius).shadow_md()`；四周内边距 `MENU_PADDING = 5.`；行高 `28px ~ 30px`、行距 `3px`、距触发器 `4px ~ 7px`；选项圆角取 `offset_radius(popup_radius, 5.)`（`≈ 5.56px`）。
- **动画与展开态**：展开时触发器跳过 `pointer_feedback` 并在 `130ms` 内显示 `1px` `focus_ring_layer`；菜单展开 `130ms ease_out_curve`（`max_h 28% → 100%` + `±10px`），收起 `100ms ease_in_out_cubic`（`max_h 100% → 75%` + `0 → ∓6px`，非阻塞退场）。无可用选项时整控件 `opacity(0.45)` 且禁止展开。
- **选项行三态严格分离**：
  1. **已选中**：仅由每行最右侧固定 `14×14px` 占位槽中的 `primary` 勾选图标表达（未选中行保留同等占位）。
  2. **当前指向**：鼠标悬停与方向键共用 `active_index`；指向行仅绘制单层 `contour_fill(accent, option_radius)`（不额外叠 `pointer_feedback`）；非指向行挂载 `pointer_feedback(..., accent.opacity(0.65), accent, option_radius)`。
  3. **键盘焦点**：键盘展开或 `Up`/`Down` 移动且鼠标未接管时，叠加 `1.0px` `focus_ring_layer(cx.theme().ring, option_radius)`。
- **交互**：自动依可视空间上下翻转并应用 `.snap_to_window()`；支持 `Space` / `Enter` / `Up` / `Down` 展开、方向键选择、`Enter` / `Space` 确认、`Esc` / `Tab` / 外部点击关闭；文本截断时提供全文 Tooltip。

## 6.3 开关（`win11_switch`）

- **几何**：尺寸固定 `40×20px`（`radius = 10px`）；圆点常态直径 **`12px`**，初始边距 `4px`，行程 `16px`。悬停不改变尺寸；仅按住未松手时圆点沿轨道伸展 `12px → 15.5px`（`110ms`），位移动画使用 `190ms smooth_value`（无回弹）。
- **无障碍与键盘**：`Role::Switch`、`aria_selected(on)`、`aria_label(...)`，支持鼠标点击与 `Space` / `Enter`。

| 状态 | 轨道底色 | 轨道描边 | 圆点颜色 | 圆点位置 / 形态 |
| :--- | :--- | :--- | :--- | :--- |
| 关闭·常态 | `transparent` | **`1.1px`** `foreground.opacity(0.62)` | `muted_foreground` | 左端 `x = pad` |
| 关闭·悬停 | `accent`（`130ms`） | **`1.1px`** `foreground.opacity(0.80)` | `foreground.opacity(0.85)` | 左端 `x = pad` |
| 关闭·按下 | `secondary_active`（`90ms`） | **`1.1px`** `foreground.opacity(0.80)` | `foreground.opacity(0.85)` | 左端 `x = pad`，`12→15.5px` |
| 开启·常态 | `primary`（`190ms`） | 同背景色 `primary` | `switch_thumb` | 右端 `x = pad + travel` |
| 开启·悬停 / 按下 | `primary_hover` / `primary_active` | 同当前背景色 | `switch_thumb` | 右端内缩，`12→15.5px` |
| 禁用 | 保持对应态样式 | 保持对应态样式 | 保持对应态样式 | 整体 `150ms` 渐变为 `opacity(0.45)` |

## 6.4 数值步进器（`number_stepper`）

- **几何**：外框 `w(rems(8.125)).h_8().pr(px(3.))`（`130×32px`）、圆角 `5px`，按 `4.4` 节顺序绘制（仅未聚焦态 `160ms` 外框悬停，`focus_ring_layer(130ms)`）。左侧嵌入 `.appearance(false).p_0().pl_2p5()` 无原生框输入；右侧置两个 `26×26px` 上下按钮（三向 `3px` 内距），微按钮热区使用 `offset_radius(radius, 3.)`（`≈ 2.34px`）。
- **交互**：按住增减超过 **`500ms`** 后以 **`65ms`** 连发；聚焦态支持 `Up` / `Down` 与滚轮 `±1`；失焦或提交时按边界与步长校验修正。

## 6.5 文本输入框、数值输入框与滑条

- **文本输入（`ring_input` / `ring_textarea`）**：**禁止**使用 `gpui_kit::Input` / `Textarea` 默认外观；**必须**以 `.appearance(false).p_0()` 嵌入 `ring_input`（`h_8()`、`px_2p5()`）或 `ring_textarea`（`p_2()`），外层统一走 `4.4` 节顺序；内置清除微按钮圆角取 `offset_radius(radius, 3.)`。工具栏内输入框须预留 `placeholder`、图标、内边距与清除按钮空间，并随 `flex_wrap()` 换行而不挤压输入区或挤出按钮。
- **自绘数值输入（`number_text`）**：独立使用高 `32px`，配滑条时高 `28px`，按 `4.4` 节顺序绘制；支持 `Enter` / `Esc` / `Ctrl+A` / `Ctrl+V` / `Backspace` / `Delete` / 方向键 / `Home` / `End`（含 `Shift` 选区）。
- **滑条（`win11_slider`）**：**禁止**使用组件库默认 `Slider`；统一使用自绘双圆滑块。热区高 `28px`（`pointer_feedback` 圆角 `cx.theme().radius`），两端 `TRACK_INSET` 为 `8px ~ 10px`；轨道高 `6px`（圆角 `3px`，底轨 `slider_bar.opacity(0.22)`，已激活段 `slider_bar`）；同心双圆滑块外环 `8px`（`slider_bar.opacity(0.65)`）、内芯常态 `5.5px`（悬停/拖拽 `160ms` 扩至 `6.5px`，`slider_thumb`）。点击轨道以 **`190ms`** 滑移；仅在 `MouseMove` 拖动发生后切换为 **`0ms`** 1:1 跟手（不在 `MouseDown` 当帧置拖拽态）。挂载 `Role::Slider` 与四向键步进。

## 6.6 侧边导航栏

- `< px(680.)` 自动收折为 `px(56.)`（仅居中图标 + Tooltip）；`>= px(680.)` 展开为 `px(148.)`（图标 + 单行截断标签，`px_2p5().gap_2()`），宽度切换 `200ms`。
- 滑动指示胶囊由 `smooth_spring` 驱动（高 `rems(2.25)`、行距 `rems(2.5)`、圆角 `cx.theme().radius`、填充 `cx.theme().sidebar_accent`）。
- **状态约束**：已选中导航项的 `hover_fill` 与 `press_fill` **必须**为 `cx.theme().transparent`；未选中项悬停使用 `sidebar_accent.opacity(0.65)`。图标 `18×18px`、`1.5px` 描边（选中 `primary`，未选中 `muted_foreground`）。

## 6.7 二级子页与面包屑

- 统一从 `5.4` 节 `navigation_row` 进入；子页底部**禁止**放置孤立「关闭」按钮（点击一级标题、`Esc` 或侧栏导航即可返回）。
- **标题栏对齐**：一级标题进入二级页时坐标保持不变，左侧**禁止**加返回箭头；一级标题保持 `text_xl().font_weight(FontWeight::SEMIBOLD)` 并转为 `muted_foreground`（悬停转 `foreground`）。各级标题间以 `chevron_right`（`10×14px`、`1.35px`、`gap_3()`、`.pt(px(1.))`）分隔。
- **转场动画**：面包屑以 **`210ms ease_out_curve`** 从 **`-12px`** 滑入；内容区以 **`220ms ease_out_curve`** 从 **`-14px`** 滑入，退回一级页以 **`180ms ease_out_curve`** 从 **`+12px`** 滑回。

## 6.8 模态对话框

- 仅用于不可逆删除确认或阻塞式多步决策；轻量配置优先用 `6.7` 节二级子页。
- 遮罩使用 `bg(cx.theme().overlay.opacity(alpha)).p_5()`（直接传目标 `alpha`）；面板背景 `cx.theme().popover`、圆角 `cx.theme().radius_lg`、**无边框描边**、`.shadow_xl()`。入场遮罩 `220ms` / 面板 `250ms ease_out_curve`（附 `8px` 上移），退场 `180ms` 非阻塞淡出。

## 6.9 五类提示与反馈选型规范

| 提示类型 | 适用场景 | 生命周期与规范 | 禁止用法 |
| :--- | :--- | :--- | :--- |
| **Tooltip** | 仅用于纯图标按钮、被截断文本、非直观术语或快捷操作提示 | 悬停触发（同组工具栏首次延迟 `400–600ms`，组内切兄弟图标 `0ms`，移出后重置），`1~2` 句 | 禁止给自带文案/状态的开关、常规文字按钮、步进器、未截断下拉框加 Tooltip |
| **Toast** | 操作完成后的即时反馈（保存/应用/重置/删除/导入导出等） | 底部居中悬浮（`floating_toast`），不占流内高度；常规 **`3.0s`**、错误 **`4.5s`** 自动消失，悬停或获焦暂停计时；含撤销或关键操作不短时自动消失（`>= 5s` 或待操作）；入场 `200ms` / 退场 `160ms` | 禁止把一次性成功提示写入永久占位的 `Alert` 横幅 |
| **Inline Error** | 具体输入或参数校验失败 | 紧贴出错字段或表单区块下方显示，输入合法后即时消除 | 禁止仅弹一闪而过的 Toast 而不指出具体出错字段 |
| **Inline Alert** | 持续存在的系统状态、硬件限制、后台加载或可操作阻断 | 固定于页面或卡片内，随状态解除而消除 | 禁止用于一次性操作成功反馈 |
| **Modal** | 不可逆破坏性确认或必须立即决策的阻塞流程 | 居中遮罩弹出，明确说明后果并提供操作按钮，未决前锁定底层误触 | 禁止对常规保存/切换弹模态框 |

**文案规则**：按钮动词开头（禁用“确定 / 是 / 否”）；开关标签写开启态行为（禁用双重否定）；可逆操作优先“立即执行 + Toast 撤销”，不可逆删除弹窗在标题点名操作与对象；错误消息写明恢复步骤，不使用感叹号；空状态说明用途并给下一步 CTA。
