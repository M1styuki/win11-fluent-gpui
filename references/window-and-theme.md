# 第 2–3 章：窗口集成、依赖清单与色彩 Token

## 2. 窗口与系统集成

### 2.1 DWM 材质与窗口属性

当扩展帧 `WS_EX_NOREDIRECTIONBITMAP` 在 `GWL_EXSTYLE` 中置位时，窗口初始化**必须**配置以下 Win32 / DWM 属性：

| 配置项 | Windows API / 属性 | 强制要求 |
| :--- | :--- | :--- |
| 系统背景材质 | `DWMWA_SYSTEMBACKDROP_TYPE` / `DwmExtendFrameIntoClientArea` | 设为 `DWMSBT_MAINWINDOW`；传入 `MARGINS { -1, -1, -1, -1 }` 使 Mica 覆盖全部客户区与标题栏 |
| 窗口外轮廓 | `DWMWA_WINDOW_CORNER_PREFERENCE` | 设为 `DWMWCP_ROUND` |
| 沉浸式深浅模式 | `DWMWA_USE_IMMERSIVE_DARK_MODE` | 随主题同步更新（深色 `1`，浅色 `0`） |
| 系统按钮剥离 | `GWL_STYLE` 移除 `WS_SYSMENU` | 调用 `SetWindowPos(..., SWP_FRAMECHANGED \| SWP_NOMOVE \| SWP_NOSIZE \| SWP_NOZORDER \| SWP_NOACTIVATE)` 生效，避免原生 `─ □ ×` 叠加自绘标题栏 |

**窗口最小尺寸护栏（必须）**：

- 应在 `WindowOptions` 显式设置 `window_min_size`，并在读取/持久化几何边界时按同一最小值钳位：
  - 常规桌面控制面板：不低于 `540×460`
  - 紧凑工具主窗：不低于 `560×240`
  - 独立配置窗：不低于 `600×460`

### 2.2 自绘标题栏

- **结构**：`TitleBar::new().border_b_0().bg(cx.theme().transparent)`。
- **应用标题**：`text_xs()`、`FontWeight::MEDIUM`、颜色 `cx.theme().muted_foreground`。**禁止**附加技术栈或构建类型后缀（如 `· Rust`、`GPUI`）。

### 2.3 全局排版与 Theme 基础开关

在 `theme.rs` 的 `Theme::update` 回调中**必须**固定以下基础字段：

| 字段 | 固定值 | 说明 |
| :--- | :--- | :--- |
| `theme.font_family` | `"Microsoft YaHei UI".into()` | 全局默认字体 |
| `theme.font_size` | `px(16.)` | `1rem` 基准字号 |
| `theme.radius` | `px(5.)` | 控件基准圆角 |
| `theme.radius_lg` | `px(10.)` | 容器基准圆角 |
| `theme.shadow` | `true` | 开启投影体系 |
| `theme.focus_ring` | `false` | 禁用组件库默认焦点环，改由 `4.3` / `4.4` 节矢量轮廓线绘制 |

### 2.4 最小 Cargo 依赖与 Win32 Feature 清单

全新项目初始化 `Cargo.toml` 时**必须**开启以下核心依赖与最小 Windows API 特性（测试目标额外开启 `gpui-kit/test-support`）：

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

- 除 `theme.rs` 与纯静态常量模块外，所有 UI 与控件源码**禁止**出现 `rgb(...)`、`rgba(...)`、`hsla(...)` 调用。
- 控件态变化（悬停、按下、禁用、选中、聚焦）**必须**使用 `cx.theme()` 语义 Token 及其 `.opacity(...)` / `.blend(...)` 派生。

### 3.2 表面与交互 Token 定义

`theme.rs` **必须**同时定义 Mica 启用态与无 Mica 回退态表面颜色：

| Token | 深色 Mica | 深色回退 | 浅色 Mica | 浅色回退 | 适用表面 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `background` | `#00000000` | `#202020` | `#00000000` | `#f3f3f3` | 窗口根画布 |
| `background`（可选纯黑档） | `#00000078` | `#0a0a0a` | — | — | 深黑模式根画布 |
| `sidebar` / `title_bar` | `#00000000` | `#1c1c1c` | `#00000000` | `#eeeeee` | 侧边导航与标题栏（`title_bar_border` 恒 `#00000000`） |
| `group_box` | `#ffffff0d` | `#2b2b2b` | `#ffffffb8` | `#ffffff` | 设置卡片瓦片底色 |
| `popover` | `#2c2c2c` | `#2c2c2c` | `#f9f9f9` | `#f9f9f9` | 下拉弹层与模态框（纯黑档 `#16181c`） |
| `button` / `secondary` | `#ffffff14` | `#ffffff14` | `#ffffffe0` | `#ffffffe0` | 控件常态填充 |
| `button_hover` / `secondary_hover` | `#ffffff1d` | `#ffffff1d` | `#fffffff4` | `#fffffff4` | 控件悬停填充 |
| `button_active` / `secondary_active` | `#ffffff0c` | `#ffffff0c` | `#f2f2f2e0` | `#f2f2f2e0` | 控件按下填充 |
| `accent` | `#ffffff0f` | `#ffffff0f` | `#0000000c` | `#0000000c` | 整行悬停（通常 `opacity(0.65)`）/按下、列表选中 |
| `foreground` | `#f5f5f5` | `#f5f5f5` | `#1a1a1a` | `#1a1a1a` | 正文、主标题、开关边框基准色 |
| `muted_foreground` | `#a3a3a3` | `#a3a3a3` | `#5c5c5c` | `#5c5c5c` | 分区标题、辅助描述、常规图标 |
| `border` | `#ffffff16` ~ `#ffffff18` | `#ffffff16` ~ `#ffffff18` | `#00000016` ~ `#00000018` | `#00000016` ~ `#00000018` | 弹层描边、分割线（透明度 `0.65`） |
| `input` | `#ffffff26` | `#ffffff26` | `#00000024` | `#00000024` | 输入边框基础 Token |
| `overlay` | `#00000078` | `#00000078` | `#00000050` | `#00000050` | 模态框全屏遮罩 |
| `switch` | `#ffffff26` | `#ffffff26` | `#00000028` | `#00000028` | 默认开关轨道 Token |
| `switch_thumb` | `#ffffff` | `#ffffff` | `#ffffff` | `#ffffff` | 开关开启态圆点、深色高光基准 |

### 3.3 强调色、危险色与对比度约束

- **品牌强调色**：允许自定义 `primary`、`primary_hover`、`primary_active`、`slider_bar`、`progress_bar`、`ring`，深浅模式须分别校对对比度。
- **前景自适配**：高明度强调色下，**必须**按 WCAG AA（正文 `>= 4.5:1`）配套选择深色（如 `#1a1a1a`）或浅色（`#ffffff`）的 `primary_foreground` / `button_primary_foreground`，同时保持正文（`foreground`）、辅助说明（`muted_foreground`）与禁用态（`0.45`）三档层级。
- **单视图主强调约束**：同一视图或对话框内最多保留**一个**填充态 `primary_ring_button`，其余同级操作采用中性次要按钮。
- **对比度与非单一色彩编码**：非禁用正文须满足 WCAG AA `>= 4.5:1`；用于识别控件或状态的边界（输入框、关闭态开关边框、聚焦环、独立图标）须满足 `>= 3:1`（不含已有底色与达标文案按钮上的装饰性 Preset B 高光环）；**禁止**仅靠颜色区分状态，须搭配图标、文字或下划线。
- **危险色**：深色固定 `#d13438` / `#be2b2f` / `#a52226`，浅色固定 `#c42b1c` / `#b02315` / `#9a1d11`，前景固定 `#ffffff`。
