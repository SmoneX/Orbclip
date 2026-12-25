# Orbclip 项目简介

[中文](OVERVIEW.md) | [English](OVERVIEW.en.md)

Orbclip 是一个悬浮球式的桌面截图工具：按下全局热键截取整个活动窗口或任意区域，做轻量标注，自动复制到剪贴板，并把截图文件拖进任意桌面应用或 AI 对话窗口。

![Orbclip 在 Ubuntu 24.04（GNOME Xorg）桌面运行：悬浮球、最近截图轮盘与保存提示](images/overview.jpg)

*实机截图（Ubuntu 24.04 · GNOME Xorg）：悬浮球展开扇形轮盘，左侧为刚刚完成的截图及保存提示。*

## 做什么

- **区域截屏**：全屏取景层，自动识别并框出前台活动窗口，单击或按 `Enter` 截取整个窗口；也可拖动任意区域
- **标注**：画笔、边框、画圈、箭头、文字、马赛克（真像素化），支持撤销与清除
- **剪贴板与拖出**：确认后写入剪贴板；轮盘中的截图可作为真实文件拖到其他应用；右键可打开文件位置、查看高清预览
- **扇形轮盘**：显示最近 20 张截图（20 只是显示上限，文件不会自动删除）
- **桌面集成**：全局热键 `Alt+S` / `Alt+O` / `Alt+Q`（可改键）、托盘/右键菜单、仅热键模式（无界面，带二次确认）、开机自启（显式可选）
- **使用前知悉**：首次启动展示《使用前请知悉》，版本与时间记录在本地设置；设置页可展开完整说明

## 不做什么（刻意保持精简）

不录屏、不 OCR、不翻译、不内置模型、不联网、无遥测、无更新检查、无账号。应用运行时只在本机读写：截图保存到图片目录下的 `Orbclip`，配置保存到应用配置目录。

## 平台支持

| 平台 | 状态 |
|---|---|
| Windows 10/11（x64） | 已验证 |
| Linux（Ubuntu 24.04，X11 / Xorg） | 初版已验证；Wayland 未适配 |
| macOS | 尚未移植 |

Linux 下窗口固定为 480×480 板并位于工作区右上角内侧（GNOME/Mutter 不允许窗口悬出屏幕），只写用户目录，不需要 root，不写 `/etc`、不安装 systemd 服务。Wayland、HiDPI 分数缩放、多显示器、从轮盘拖出到文件管理器尚未验证。

## 构建

需要 Node 22、Rust 1.90+；Windows 使用 MSVC 工具链，Linux 需要 GTK/WebKitGTK 等系统开发包。详细依赖与命令见 [README「构建」](../README.md) 和 [docs/HANDOFF.md](HANDOFF.md)。

## 许可与合规

- 主许可：Apache-2.0；第三方组件见 [NOTICE](../NOTICE)，许可全文见 [THIRD-PARTY-LICENSES.md](../THIRD-PARTY-LICENSES.md)
- 隐私说明：[PRIVACY.md](../PRIVACY.md)；安全策略：[SECURITY.md](../SECURITY.md)
- 贡献流程与 DCO：[CONTRIBUTING.md](../CONTRIBUTING.md)、[DCO](../DCO)
- 合规清单与发布检查：[docs/COMPLIANCE.md](COMPLIANCE.md)；开源前审计记录：[docs/OPEN-SOURCE-AUDIT.md](OPEN-SOURCE-AUDIT.md)
- “Orbclip”名称与剪刀图标当前以 ™ 标注（尚未完成商标注册），不随 Apache-2.0 代码许可授予；修改版请更换名称与图标，不得暗示官方认可

## 反馈

- 问题与建议：<https://github.com/SmoneX/Orbclip/issues>（仓库公开后可用）
- 安全漏洞：请按 [SECURITY.md](../SECURITY.md) 私下报告，不要在公开 Issue 中披露细节
