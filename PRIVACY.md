# Orbclip 隐私说明

本文件与应用内《使用条款与免责声明》一致（数据与网络行为见第 1 节、第三方风险见第 3 节）；两者冲突时，以应用内条款为准。
它不是法律意见，也不改变 Apache-2.0 授予你的代码权利。

## 1. 开发者收集什么

**不收集。** 应用运行时没有账号、遥测、崩溃上报、更新检查、模型下载或任何网络请求。
截图内容只在你的电脑上处理，开发者无法访问。

## 2. 应用写入了哪些数据

| 数据 | 位置 | 说明 |
|---|---|---|
| 截图 PNG | Windows：`%USERPROFILE%\Pictures\Orbclip`；Linux：`~/Pictures/Orbclip`（或系统图片目录下的 `Orbclip`） | 只在确认截图后写入；取消不落盘 |
| sidecar JSON | 与 PNG 同名 | 记录时间、尺寸、来源、缩放比例；不含绝对路径 |
| 配置 | Windows：`%APPDATA%\app.orbclip.desktop\settings.json`；Linux：`~/.config/app.orbclip.desktop/settings.json` | 热键、目录、不透明度、自启、条款同意版本与时间；**含本机路径** |
| 拖拽图标 | 应用数据目录：Windows `%APPDATA%\app.orbclip.desktop\`；Linux `~/.local/share/app.orbclip.desktop/` 下的 `orbclip-drag-icon.png` | 原生拖出所需的临时图标 |
| 开机自启 | Windows：`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Orbclip`；Linux：`~/.config/autostart/orbclip.desktop` | 仅在你主动开启时写入一个用户级自启项 |

**轮盘只显示最近 20 张，但截图文件不会自动删除。** 旧文件会一直保留，直到你手动清理。

## 3. 网络行为

- 应用运行时**不发起网络请求**，CSP 也只允许本地资源与 Tauri IPC。
- 本项目仅提供源码，不提供预编译安装包；若自行构建 Windows 安装程序，目标机缺少 WebView2 时可能从微软下载该运行时。
- WebView2、Windows 更新等系统组件可能按各自策略联网；这不属于本应用的行为。
- Windows 搜索索引、缩略图缓存、错误报告（WER）等操作系统级机制可能自行记录、索引或上传文件信息与崩溃数据，这些行为由操作系统控制，不属于本应用；如介意请在系统设置中关闭相关功能。
- Linux 下截图通过本机 X11（或 Wayland 合成器）接口完成，WebKitGTK 等系统库由发行版包管理器提供；系统自身的日志、缩略图缓存与更新机制同样不属于本应用。

## 4. 可能离开本机的内容

以下操作会让截图离开本机，由你自行判断并承担相应责任：

- 自动复制到剪贴板后，其他应用、剪贴板历史或云同步工具可能读取/留存。
- 把文件拖入 AI 服务、即时通讯、网盘、邮件等第三方后，内容由该第三方按其条款处理，可能被存储、传输或用于模型训练；向境外服务上传还可能构成数据出境。
- 截图目录位于 OneDrive、坚果云等同步目录时，文件可能被自动上传。

## 5. 卸载与删除

- 卸载**不会**自动删除截图与 `settings.json`；请手动清理。
- 可能残留拖拽图标文件与 WebView2 用户数据/缓存（Linux 下为 WebKitGTK 缓存目录）。
- 若开启过开机自启，自启项可能残留；**建议卸载前先在设置中关闭开机自启**。
- sidecar 与 PNG 需分别删除；文件名本身也包含截图时间。

## 6. 联系方式

隐私问题请通过项目仓库 <https://github.com/SmoneX/Orbclip> 的 Issue 或发布页反馈（仓库公开前可通过发放渠道联系维护者）。安全漏洞请按
[SECURITY.md](SECURITY.md) 私下报告。

本文件对应应用内条款版本 1.5；两者冲突时，以应用内条款为准。
