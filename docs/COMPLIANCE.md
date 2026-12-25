# Orbclip 合规清单

主许可证：**Apache-2.0**。所有贡献默认遵循 DCO（Developer Certificate of Origin）。
本文档是工程 checklist，不构成法律意见。

**0.2.0 的关键变化：仓库内不再包含任何模型权重。** 录屏、文字识别、离线翻译及其 473MB 的
`LMT-60-0.6B` 权重已整体移除，因此不再需要权重级的 `CREDITS.md` / `MANIFEST.json` /
SHA-256 清单，也不再有「lite 版额外下载 496MB」的告知义务。

## 1. 依赖白名单

| 类别 | 组件 | 许可证 | 用途 |
|---|---|---|---|
| 框架 | tauri 2 / tauri-build | Apache-2.0 OR MIT | 窗口、IPC、打包 |
| 插件 | tauri-plugin-global-shortcut | Apache-2.0 OR MIT | 全局热键 |
| 抓屏 | xcap | Apache-2.0 | 区域截取 |
| 图像 | image | MIT OR Apache-2.0 | PNG 编解码、缩略图 |
| 剪贴板 | arboard | MIT OR Apache-2.0 | 图片进剪贴板 |
| 拖出 | drag (drag-rs) | Apache-2.0 OR MIT | 原生 OLE 拖放（CF_HDROP） |
| 序列化 | serde / serde_json | MIT OR Apache-2.0 | 配置与 sidecar |
| 时间/ID | chrono / uuid | Apache-2.0 OR MIT | 文件名与时间戳 |
| 前端 | svelte / vite / typescript / @tauri-apps/api | MIT / Apache-2.0 | 界面与构建 |
| Linux 抓屏/窗口查询 | xcb 1.7 / ashpd 0.14 / pipewire 0.10 / libwayshot-xcap 0.3 | MIT / MIT / MIT / BSD-2-Clause | X11 / Wayland 截屏、活动窗口查询 |
| Linux 界面绑定 | gtk / gdk / gdkx11 / gio / glib / webkit2gtk / javascriptcore-rs / soup3 | MIT（仅 Rust 绑定） | 通过系统 GTK/WebKitGTK 动态库工作 |

**不使用**：任何 GPL / AGPL / SSPL / 非商业（NC）许可的源码或权重。Linux 版不静态链接 GTK/WebKitGTK，
也不把其源码纳入本仓库。

依赖图中存在少量 **MPL-2.0** 传递依赖（`cssparser`、`selectors`、`dtoa-short`、`option-ext`，经
`tauri-utils` / `dirs` 引入）。MPL-2.0 是文件级弱 copyleft，不与 Apache-2.0 冲突，但分发二进制时
必须保留其许可文本并提供源码获取方式——由 `THIRD-PARTY-LICENSES.md` 覆盖。

**分发要求**：`THIRD-PARTY-LICENSES.md` 由 `node scripts/generate-licenses.mjs` 生成并随源码仓库发布
（本地构建安装包时 `bundle.resources` 也会把它打进安装包）；CI 用 `--check` 防止清单与依赖漂移。
MIT 类组件必须附版权行与许可全文，不能只列组件名。本项目只分发源码，不发布预编译安装包或二进制。

## 2. 运行时不打包、不分发的系统组件

| 组件 | 说明 |
|---|---|
| Microsoft WebView2 Runtime | 由操作系统或微软分发，Orbclip 不随包分发 |
| Windows OLE / CF_HDROP | 系统 API，仅调用 |
| Linux WebKitGTK / GTK 3 | 系统包提供的 LGPL 动态库，通过 Rust 绑定调用，Orbclip 不打包其源码 |
| Linux libayatana-appindicator3 | 系统托盘库（LGPL），动态链接，不随源码分发 |
| Linux libxcb / X11 / PipeWire | 系统库（MIT 等宽松许可），动态链接；Wayland 下由合成器/Portals 机制提供抓屏能力 |

## 3. 平台 API 的调用边界

- 只用**公开文档化**的 Win32 / COM / Tauri / X11 EWMH API；不注入其它进程、不挂钩（hook）输入法。
- **Linux 不侵入系统**：运行与安装都不需要 root/sudo；不写 `/etc`、不装 systemd 服务、不加开机脚本、不改 dconf/gsettings、不加载内核模块。只在用户目录写：`~/.config/app.orbclip.desktop/`（配置）、`~/.local/share/app.orbclip.desktop/`（拖拽图标/数据）、`~/Pictures/Orbclip/`（截图）、`~/.config/autostart/orbclip.desktop`（仅用户主动开启自启时）。全局热键在 X11 下通过 XGrabKey 临时抓取，进程退出即释放；Wayland 下不做侵入式替代。
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 下只写**一个**值 `Orbclip`，用于用户主动开启的开机自启；Linux 对应只写一个 XDG autostart 文件；删除由同一开关完成，不留残留。
- 开机自启默认不隐藏界面（`startSilent` 默认 `false`）；进入「仅热键模式」前有带合法使用承诺的二次确认，避免被误认为隐蔽采集工具。
- 全局热键默认为 `Alt+S`（截屏）/ `Alt+O`（显示/隐藏）/ `Alt+Q`（展开/收起轮盘），可在设置中改键，避让微信、QQ、系统截图等常见组合；被占用时提示并回退。

## 4. 数据与隐私（发布说明必须保留这段）

- 截图只写入用户本机图片目录下的 `Orbclip`（Windows `Pictures\Orbclip`；Linux `~/Pictures/Orbclip`）；sidecar JSON 与截图同名。轮盘只显示最近 20 张，**旧文件不会自动删除**。
- 配置写入应用配置目录 `settings.json`（Windows `%APPDATA%\app.orbclip.desktop\settings.json`；Linux `~/.config/app.orbclip.desktop/settings.json`，含本机路径，反馈时需脱敏），其中也记录用户同意的条款版本与时间；取消截图不落盘，确认后仅保存最终图，不保留未打码底图。
- **应用运行时不发起网络请求**：无遥测、无崩溃上报、无更新检查、无模型下载。断网全功能可用。本项目仅提供源码，不发布预编译安装包；若自行构建 Windows 安装程序，缺少 WebView2 时可能从微软下载运行时；系统组件自身更新不属于应用行为（Linux 的 WebKitGTK 由系统包管理器维护）。
- 剪贴板、拖出、网盘同步目录均有界面提示：内容可能被其他应用或第三方服务读取、留存、上传；本软件不对截图文件加密。
- 卸载不会自动删除截图与 `settings.json`；可能残留拖拽图标、WebView2 / WebKitGTK 缓存；若开启过开机自启，Run 值 / XDG autostart 文件可能残留，卸载前应先关闭自启。

## 5. 发布前 checklist

- [ ] `npm run check` / `npm run build` / `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` / `cargo test --lib` 全过
- [ ] `node scripts/generate-licenses.mjs --check` 通过，`THIRD-PARTY-LICENSES.md` 与依赖一致（联集覆盖 Windows + Linux 目标）
- [ ] Linux：Ubuntu 24.04 Xorg 构建与 `cargo test --lib` 通过；运行/自启不需要 root，不写 `/etc`，不安装 systemd 服务，不改 dconf/gsettings
- [ ] 源码仓库与发布物包含 LICENSE、NOTICE、THIRD-PARTY-LICENSES.md（MIT 全文、MPL 源码获取方式、Apache 文本）、PRIVACY.md、SECURITY.md；若自行构建/分发二进制或安装包则随包附带
- [ ] 本项目不发布预编译安装包或二进制；对外只发布源码（Release 仅挂源码归档，不挂 exe/msi/deb/AppImage）
- [ ] `NOTICE` 的组件清单与 `Cargo.toml` 一致（无残留的 candle / tokenizers / windows 条目）
- [ ] 仓库中不存在 `*.gguf` / `tokenizer.json` / `models/` 目录
- [ ] `README.md` 与 `docs/OVERVIEW.md` 的功能描述与实现一致（不写未实现的能力；20 张不等于自动删除）
- [ ] 源码与发布物不含开发者个人信息、测试截图、本机绝对路径
- [ ] 首次启动弹出《使用前请知悉》说明，未勾选不得截图或进入主界面
- [ ] 设置页可展开完整条款；知悉版本与时间写入 `settings.json`
- [ ] 改动法律文本时必须同步 bump `LEGAL_VERSION`（当前 1.5），否则老用户不会重新确认
- [ ] 应用内条款、PRIVACY.md、README 中的仓库地址 / 联系方式与实际公开仓库一致
- [ ] 系统级机制（WebView2、搜索索引、缩略图缓存、WER）在 PRIVACY.md 中说明，应用内条款只保留精简表述
- [ ] `startSilent` 默认 `false`；进入仅热键模式前有二次确认
- [ ] 发布源码时从干净目录（`Documents\Orbclip` 导出副本或 git tag 导出）初始化公开仓库；不要直接推送当前私有仓库历史——旧提交包含本机绝对路径；也不要把含 `node_modules/`、`dist/` 的工作目录直接上传
- [ ] 若将来重新引入模型权重，必须同时补：权重许可证全文、`CREDITS.md`、SHA-256、NOTICE 条目、以及界面内的体积告知

## 6. 商标

"Orbclip" 作为项目名使用；不宣称与任何第三方产品存在官方关联。应用图标由
`scripts/make_icon.py` 用标准库程序化生成（PNG/ICO），界面图标为内联 SVG，均无第三方素材。
名称与图标尚未做商标检索，当前在应用条款与 README 中以 ™ 标注、声明「尚未完成商标注册」；
正式发布前应完成检索与注册申请。注册完成后：把 ™ 改为 ®，补充注册号与类别，同步更新
`src/lib/legal.ts` 第 5 节（开源许可与名称）、`README.md` 的名称/图标政策，并 bump `LEGAL_VERSION`。

## 7. 使用条款与用户告知

分三层，缺一不可：

1. **首次启动**：`LegalGate.svelte` 弹出《使用前请知悉》摘要，勾选「我已阅读并知悉以上内容」后点「开始使用」进入；不继续则退出。
2. **设置页**：`Settings.svelte` 的「关于 · 许可与说明」保留精简摘要，并可展开全文。
3. **完整文本**：`src/lib/legal.ts` 是唯一来源，共 6 节：软件说明与数据、合法使用、第三方与风险、无担保与责任、开源许可与名称、变更与联系；系统级机制等细节放在 `PRIVACY.md`。

声明只做风险提示与民事责任分配，**不能免除行政或刑事责任**；「一切后果自负」这类绝对化表述在《民法典》第 497/506 条与《消费者权益保护法》第 26 条下可能无效。本文档与界面文案均不构成法律意见，商用或进校园/进企业前应由律师审核。

声明只约束本项目**官方发布的构建**。Apache-2.0 允许第三方修改与再分发，fork 的行为、功能与声明由其发布者负责；本项目的条款无法约束 fork，也不应被解读为对 fork 的背书。若声明与 Apache-2.0 冲突，以许可证为准。

## 8. 发布口径

商店页、README 与演示视频中避免「无痕」「隐蔽」「后台」「不被发现」等表述；仅热键模式描述为「无界面、仅热键」，并同时给出唤回方式与合法使用承诺。
