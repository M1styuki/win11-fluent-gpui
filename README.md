# win11-fluent-gpui

Windows 11 Fluent 2 × GPUI Kit 桌面应用界面工程规范与可复用 Rust UI 原语模板（`UI-SPEC-WIN11-GPUI v1.2`），适用于 Windows 10 (18362+) / Windows 11 x64 下的 `gpui-kit 0.11.0` 桌面项目。

仓库结构符合 Antigravity Skill 规范，可直接克隆至全局或工作区目录使用。

## 核心特性

- **Windows 11 DWM Mica 与窗口生命周期**：`DWMSBT_MAINWINDOW` 全局延展、沉浸式深浅模式切换、`WS_SYSMENU` 剥离，以及 `show: false` 初始化后经 `window.activate_window()` 提交窗口几何边界并激活。
- **连续曲率几何与 CAD 等距偏移**：常规圆角矩形统一使用三次贝塞尔连续曲率路径；嵌套子圆角通过 `offset_radius(outer, inset) = (outer - 0.8875552 * inset).max(0.)` 保持法线等距。
- **Preset B 轮廓高光与五步绘制顺序**：`contour_fill*` → `pointer_feedback*` → `ring_highlight`（`0.65px`、`-0.325px` 内缩）→ `focus_ring_layer`（`1.0px`）→ 前景内容。
- **核心尺寸基准**：控件圆角 `5px`、容器圆角 `10px`、开关 `40×20px`（`1.1px` 关闭态边框、`12px` 圆点）、卡片切缝 `1.5px`、步进器 `26×26px`（三向 `3px` 内距）、下拉框严格等宽。
- **桌面动效与交互闭环**：统一采用 `ease_out_curve`（`cubic-bezier(0.23, 1.0, 0.32, 1.0)`）与临界阻尼 `smooth_spring`（`1.0`），内置高频减法门禁、键盘焦点闭环、CLS 防抖与极端数据验收清单。
- **工程门禁**：强制 `cx.theme()` Token 隔离、视觉变更编译前交互预览与 `scripts/audit.ps1` 静态审计。

## 安装为 Antigravity Skill

```powershell
# 全局安装（对所有项目生效）
git clone https://github.com/M1styuki/win11-fluent-gpui.git "$HOME\.gemini\config\skills\win11-fluent-gpui"

# 或仅安装到当前工作区
git clone https://github.com/M1styuki/win11-fluent-gpui.git ".agents\skills\win11-fluent-gpui"
```

## 目录结构

| 路径 | 说明 |
| :--- | :--- |
| [SKILL.md](SKILL.md) | Skill 入口、优先级声明、核心硬性规则与文档路由 |
| [references/spec.md](references/spec.md) | `UI-SPEC-WIN11-GPUI v1.2` 总纲（用语定义、基准与规范索引） |
| [references/window-and-theme.md](references/window-and-theme.md) | DWM Mica、窗口属性、最小 Cargo 依赖与语义 Token 表 |
| [references/geometry-and-layers.md](references/geometry-and-layers.md) | 圆角阶梯、`ContinuousCorners`、`HighlightRing`、五步顺序、卡片与排版 |
| [references/controls.md](references/controls.md) | 按钮、下拉、开关、步进器、输入/滑条、侧栏、子页、弹窗与五类反馈 |
| [references/motion-and-scroll.md](references/motion-and-scroll.md) | 动效参数表、条件显隐、`SmoothScroll` 与减法降级 |
| [references/verification-and-extension.md](references/verification-and-extension.md) | GPUI 禁用条款、静态门禁、编译前预览、极端数据清单与组件推导 |
| [scripts/audit.ps1](scripts/audit.ps1) | 硬编码颜色、`paint_quad(corners)`、`.bg + .rounded` 与 UI 阻塞睡眠审计脚本 |
| [examples/](examples/) | `theme.rs`、`shape.rs`、`motion.rs`、`shell.rs`、`controls_primitives.rs`、`dropdown.rs`、`inputs_stepper.rs` |

## 自动化静态审计

```powershell
powershell -ExecutionPolicy Bypass -File scripts/audit.ps1 -SrcDir <项目_src_或_ui_目录>
```

通过时输出 `WIN11_GPUI_AUDIT_OK` 且退出码为 `0`。

## 参考落地项目

- [M1styuki/RadeonTuner-zh](https://github.com/M1styuki/RadeonTuner-zh)
- [M1styuki/LiveCaptions-TranslatorTray](https://github.com/M1styuki/LiveCaptions-TranslatorTray)
