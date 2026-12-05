# win11-fluent-gpui

Windows 11 Fluent 2 × GPUI Kit 桌面应用界面工程规范与可复用 Rust UI 原语模板（规范编号 `UI-SPEC-WIN11-GPUI v1.2`），适用于 Windows 10 (18362+) / Windows 11 x64 下的 `gpui-kit 0.11.0` 桌面项目。

仓库结构同时符合 Antigravity Skill 标准，可直接克隆作为全局或工作区 Skill 使用。

## 规范核心特性

- **Windows 11 DWM Mica 与窗口生命周期**：`DWMSBT_MAINWINDOW` 全局延展、沉浸式深浅切换、`WS_SYSMENU` 系统按钮剥离，以及 `show: false` 初始化完成后经由 `window.activate_window()` 落地初始尺寸（规避 `CW_USEDEFAULT` 过宽缺陷）。
- **连续曲率几何与 CAD 等距偏移**：所有常规圆角矩形（按钮、输入框、下拉框、步进器、卡片瓦片、悬停反馈区、表头）统一使用三次贝塞尔连续曲率轮廓；嵌套内元素通过 `offset_radius(outer, inset) = (outer - 0.8875552 * inset).max(0.)` 保持直边与 45° 斜向法线等距。
- **Preset B 整圈轮廓高光与严格三层绘制顺序**：`contour_fill*` → `pointer_feedback*` → `ring_highlight`（`0.65px` 线宽、`-0.325px` 内缩）→ `focus_ring_layer`（`1px`）→ 前景内容。
- **核心尺寸基准**：控件圆角 `5px`、容器圆角 `10px`、开关 `40×20px`（关闭态 `1.1px` 边框、恒定 `12px` 弹簧圆点）、卡片切缝 `1.5px`、步进器 `26×26px`（三向 `3px` 均匀内距）、下拉框严格等宽。
- **克制桌面动效与交互闭环**：统一使用 `ease_out_curve`（`cubic-bezier(0.23, 1.0, 0.32, 1.0)`）与零回弹临界阻尼 `smooth_spring(1.0)`，紧致位移（弹窗 `8px`、子页 `-14/+12px`），并纳入高频动作减法门禁、无障碍键盘焦点闭环与 CLS/极端数据验收清单。
- **工程门禁**：强制 `cx.theme()` Token 隔离、编译前交互式预览流程（`8.3` 节）与 `scripts/audit.ps1` 一键静态门禁。

## 安装作为 Antigravity Skill

```powershell
# 全局安装（对所有项目生效）
git clone https://github.com/M1styuki/win11-fluent-gpui.git "$HOME\.gemini\config\skills\win11-fluent-gpui"

# 或仅安装到当前工作区
git clone https://github.com/M1styuki/win11-fluent-gpui.git ".agents\skills\win11-fluent-gpui"
```

## 目录结构

| 路径 | 说明 |
| :--- | :--- |
| [SKILL.md](SKILL.md) | Skill 入口、规范优先级声明、强制不变量与门禁索引 |
| [references/spec.md](references/spec.md) | 完整 `UI-SPEC-WIN11-GPUI v1.2` RFC-2119 规范文档 |
| [scripts/audit.ps1](scripts/audit.ps1) | 颜色字面量、`paint_quad` 圆角、`.bg + .rounded` 与 UI 阻塞睡眠静态审计脚本 |
| [examples/theme.rs](examples/theme.rs) | DWM Mica 初始化与深/浅回退基线语义 Token 配置 |
| [examples/shape.rs](examples/shape.rs) | `ContinuousCorners`、`HighlightRing`（`0.65px`）、`offset_radius` 及三层图层原语 |
| [examples/motion.rs](examples/motion.rs) | `pointer_feedback*`、`entrance`、`slide_entrance`、`reveal_row`、`SmoothScroll` |
| [examples/shell.rs](examples/shell.rs) | 窗口启动激活、`titlebar`、弹簧 `sidebar_nav`、面包屑子页与 `modal_dialog` |
| [examples/controls_primitives.rs](examples/controls_primitives.rs) | `card_rows`、`navigation_row`、`win11_switch`、`win11_slider` 及连续曲率按钮包装器 |
| [examples/dropdown.rs](examples/dropdown.rs) | 严格等宽 `Dropdowns`、CJK 宽度估算、视口翻转与 CAD 等距选项行 |
| [examples/inputs_stepper.rs](examples/inputs_stepper.rs) | 无原生框 `ring_input` / `ring_textarea` 与 `26×26px` 步进器 |

## 自动化静态审计

在项目中引用本规范后，可直接运行自带审计脚本检查违规项：

```powershell
powershell -ExecutionPolicy Bypass -File scripts/audit.ps1 -SrcDir <项目_src_或_ui_目录>
```

通过时输出 `WIN11_GPUI_AUDIT_OK` 且退出码为 `0`。

## 参考落地项目

- [M1styuki/RadeonTuner-zh](https://github.com/M1styuki/RadeonTuner-zh)
- [M1styuki/LiveCaptions-TranslatorTray](https://github.com/M1styuki/LiveCaptions-TranslatorTray)
