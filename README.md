# Orbclip

**一个悬浮球，只做截图。** 框选 → 标注 → 自动进剪贴板 → 原生拖进任何智能体窗口。

面向教师与桌面 AI 用户：把「截图给 AI 看」这一步压缩到一次拖拽。不录屏、不识别文字、不翻译、不带模型，应用运行时只在本地工作。

- 许可证：Apache-2.0（见 `LICENSE`、`NOTICE`）
- 平台：Windows 10/11（x64）；Linux（Ubuntu 24.04 GNOME Xorg 已验证，Wayland 未验证）；macOS 未验证。
- 分发方式：**仅提供源码，不提供预编译安装包或二进制**；请按第 4 节自行构建。
- 当前版本：**0.2.0 · 仅截图**（2026-11-15 从 0.1.0 精简而来）

---

## 1. 功能

| 能力 | 说明 |
|---|---|
| 区域截屏 | `Alt+S` 全屏取景层：启动时自动识别并框出当前**活动窗口**，单击框内或 `Enter` 直接截取整个窗口；也可拖动任意区域自由框选；`Enter` 确认 / `Esc` 取消 |
| 标注 | 画笔、边框、画圈、箭头、文字、马赛克（真像素化），颜色与线宽可选，`Ctrl+Z` 撤销 |
| 自动剪贴板 | 确认后立即写入剪贴板，可直接 `Ctrl+V` 粘进对话 |
| 原生拖出 | 按住缩略图拖到任意 Agent 窗口、资源管理器或任何目标，落点是**真文件**（CF_HDROP），不是路径文本 |
| 侧边扇形轮盘 | 悬浮球左侧紧贴着球扇开**最近 20 张**截图：最新的在弧中心（正左、最大），越往两端越倾斜、越小、越淡。卡片为纯白边框、图片原色显示，不再有玻璃条衬底。**20 张是轮盘显示上限，不是自动清理**：截图文件会一直保留在保存目录，直到手动删除 |
| 指针即速度 | 指针指向中心卡**之外第 2 层起**的卡片时轮盘**自动滚动**：中心卡与其上下紧邻的各 1 张是死区（永不触发，避免误触）；越靠边滚得越快；指针离开扇区或移回死区即磁性吸附到整张 |
| 贴边放置 | 悬浮球可拖到屏幕任意角落（含贴住右缘）；展开轮盘时按**内容实际范围**钳位——扇形完整在屏内，窗口多余部分允许悬出屏幕；关闭设置面板后球回到你放的位置，不漂移 |
| 悬停放大预览 | 指针悬停任一卡片：拉正并**放大 1.5 倍**（最外层小卡至少 1.25 倍），卡片下方挂蓝色「拖我到 Agent」角标；缩略图以 256px 解码保证放大后依然清晰；放大后的卡片本身可直接拖出（无独立预览面板） |
| 高清大图预览 | **单击选中**一张卡片（蓝色描边），**再单击同一张** → 弹出**原图级**高清预览（无边框，最大 400px，自动适配屏幕可见区域——球贴边时也不会被裁）；点图片、点空白或按 Esc 关闭 |
| 打开文件位置 | 右键任一缩略图 →「打开文件位置」，在资源管理器中选中该 PNG |
| 隐藏 | 右键 →「隐藏悬浮球」或 `Alt+O`：只藏球，托盘图标保留 |
| 不占任务栏 | 球本身不注册任务栏按钮（`skipTaskbar: true`），任务栏永远干净；找回入口是托盘图标、右键菜单和 `Alt+O` |
| 仅热键模式 | 右键 →「仅热键模式」：**球与托盘图标一起消失**，只剩热键常驻；进入前需二次确认并勾选合法使用承诺 |
| 开机自启 | 设置里勾选；默认**不隐藏界面**，可另选「仅热键运行」；Windows 写 `HKCU\...\Run`，Linux 写用户级 `~/.config/autostart/orbclip.desktop`；都不需要管理员权限 |
| 结构化 sidecar | 每张截图旁写一个同名 JSON（`orbclip.capture/v1`），智能体可读尺寸、来源、缩放比 |

### 1.1 交互速查

| 操作 | 结果 |
|---|---|
| `Alt+S` | 开始截屏（仅热键模式下会自动唤回界面） |
| `Alt+O` | 显示 / 隐藏悬浮球；**仅热键模式下用它唤回全部入口** |
| `Alt+Q` | 展开 / 收起轮盘界面（球隐藏时先唤回再展开） |
| 单击悬浮球 | 展开 / 收起轮盘 |
| 双击悬浮球 | 直接截屏 |
| 右键悬浮球 | 截屏 / 打开目录 / 设置 / 隐藏 / 仅热键模式 / 退出 |
| 右键任一缩略图 | 「打开文件位置」：资源管理器打开并选中该文件 |
| 指针指向中心卡上/下第 2 层起的卡片 | 自动滚动：越靠边速度越快；中心卡与紧邻的上下各 1 张不触发（防误触）；移回死区或离开扇区即吸附到整张 |
| 滚轮悬停扇形 | 一次转一格 |
| 点击任一缩略图 | 该图转到弧心并以高亮描边固定（再点取消） |
| 拖动悬浮球 | 移动位置（窗口自动钳制在显示器内） |

---

## 2. 为什么删掉了录屏、文字识别、翻译

0.1.0 里这三项都做过（录屏只有热键占位；文字识别用 `Windows.Media.Ocr`；翻译用进程内 candle 跑 `LMT-60-0.6B` Q4_K_M）。0.2.0 全部移除，原因按权重排序：

1. **每个功能都要为它承担全部成本。** 翻译一项带来 473MB 模型、`candle`/`tokenizers`/`gemm` 三个重依赖和一条独立的内存回收线程；OCR 带来 WinRT 绑定与四轮图像预处理。它们的收益都停留在「偶尔用一次」，而截图是每天几十次的动作。
2. **开源合规成本不对称。** 模型权重即使许可是 Apache-2.0，也要单独维护 `CREDITS.md`、`MANIFEST.json`、SHA-256 与 NOTICE 条目，还要向用户解释「lite 版要额外下 496MB」。删掉之后仓库里**没有任何第三方权重**，`cargo deny` 的检查面也小了一圈。
3. **诚实比功能数量重要。** 录屏一直只有提示没有编码器；留着占位项等于在每个用户面前挂一个假按钮。

因此 `MAX_RECENT` 从 8 提到 20，把省下来的体积和注意力都放在轮盘上。

---

## 3. 结构

```
src/                    Svelte 5 + TS 前端
  App.svelte            状态机：idle / capturing / settings
  lib/Orb.svelte        悬浮球 + 扇形轮盘 + 半圈动作 + 右键菜单
  lib/Annotator.svelte  全屏取景与标注编辑器
  lib/Settings.svelte   单页五组设置
  lib/Icon.svelte       内联 SVG 图标（无图标字体、无外部资源）
  lib/ipc.ts            invoke 封装
  lib/types.ts          与 Rust 侧 Settings 一一对应

src-tauri/src/
  lib.rs                窗口/托盘/热键/仅热键模式
  commands.rs           IPC 命令层（薄）
  config.rs             settings.json 持久化 + 热键注册 + 开机自启
  state.rs              AppState 与 Settings 定义
  capture.rs            抓屏、PNG 编码、剪贴板、sidecar
  dragout.rs            原生拖出（Windows OLE / Linux GTK drag）
  window_detect.rs      活动窗口识别（Windows DWM / Linux X11）
  platform.rs           平台 trait seam（跨平台约定文档）

docs/OVERVIEW.md        项目简介（中文，对外说明）
docs/OVERVIEW.en.md     项目简介（English）
docs/OPEN-SOURCE-AUDIT.md  开源前审计记录
docs/TESTING.md         手工验收清单（含设置完整性、Linux 验证记录）
docs/COMPLIANCE.md      开源合规说明
PRIVACY.md              数据与隐私说明（与条款第 1、3 节一致）
SECURITY.md             漏洞与安全问题报告
CONTRIBUTING.md         贡献流程、DCO 与法务文案纪律
THIRD-PARTY-LICENSES.md 第三方许可证全文（随源码仓库提供，构建安装包时也会附带）
scripts/generate-licenses.mjs  生成并校验第三方许可证清单
scripts/orbclip.ps1     Windows 构建脚本（dev/build/check/compile/exe/test）
scripts/make_icon.py    程序化生成应用图标（无第三方素材）
```

窗口只有一个，按需改尺寸（Windows）：**120×120**（只有球）↔ **480×480**（正方形菜单，球在正中，左侧轮盘 + 右侧动作半圈）↔ 全屏（取景层）。球心物理坐标存在 `AppState` 里，窗口原点按显示器钳制，所以球在缩放和拖动时不会跳。Linux 下 GNOME 不允许窗口悬出屏幕，窗口固定 480×480（见已知边界）。

### 3.1 截图像素为什么必须是「冻结帧」

屏幕捕获 API 返回的是**合成后**的桌面，我们自己画上去的任何东西都会被一起截进去。取景层那张 30% 蓝色遮罩曾经就是这样被烘进每张截图的（实测 `dst = 0.7·src + 0.3·(126,172,234)`，白色区域会变成 216/230/249），在透明 WebView 表面下甚至整张变成纯白。

所以流程改成三段：`prepare_overlay` 先把窗口隐藏 → 隔一帧用 xcap 抓一次整屏存进 `AppState.frozen` → 再铺开取景层。之后 `grab_region` 只从这份冻结帧里裁切，**颜色与按下热键那一刻的屏幕逐像素一致**（验证方法：同一区域截图与屏幕抓图的 MD5 相同）。裁完在 `finish_overlay` 里立即释放，1080p 约 8 MB、4K 约 33 MB。

---

## 4. 构建

```powershell
npm install
npm run build                       # 前端 → dist/
node scripts/generate-licenses.mjs  # 依赖变化后重新生成许可证清单
cd src-tauri; cargo build --release # → target/release/orbclip.exe（内嵌前端资源）
```

一键脚本（会解析 MSVC 与 Windows SDK 路径；安装包仅供本地自行构建，本项目不发布预编译安装包）：

```powershell
npm run win:exe      # release exe，不打包安装器
npm run win:build    # NSIS/MSI 安装包
npm run win:test     # cargo test
```

Linux（Ubuntu 24.04 / X11 Xorg；不需要 root）：

```bash
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev \
  libxdo-dev libssl-dev libpipewire-0.3-dev libxcb1-dev libxcb-randr0-dev libgbm-dev \
  libclang-dev pkg-config
npm install
npm run build
cd src-tauri && cargo build --release --features tauri/custom-protocol
# 产物：src-tauri/target/release/orbclip
```

Linux 版只写入用户目录（`~/.config/app.orbclip.desktop/`、`~/.local/share/app.orbclip.desktop/`、`~/Pictures/Orbclip/`、可选的 `~/.config/autostart/orbclip.desktop`），
不写 `/etc`、不安装 systemd 服务、不改 dconf/gsettings；GTK/WebKitGTK 等系统库由发行版提供（详见 `PRIVACY.md` 与 `docs/COMPLIANCE.md`）。

---

## 5. 数据与隐私

- 截图只写到本机图片目录下的 `Orbclip/`（Windows `%USERPROFILE%\Pictures\Orbclip`，Linux `~/Pictures/Orbclip`），sidecar JSON 与之同名。轮盘只显示最近 20 张，**旧文件不会自动删除**。
- 配置在应用配置目录 `settings.json`（Windows `%APPDATA%\app.orbclip.desktop\settings.json`，Linux `~/.config/app.orbclip.desktop/settings.json`）；开机自启只写一个用户级自启项（Windows `HKCU` 的 Run 值，Linux `~/.config/autostart/orbclip.desktop`）。该配置含本机保存路径，反馈问题时请脱敏。
- **应用运行时不发起任何网络请求**：没有遥测、没有更新检查、没有模型下载。断网可正常使用。安装程序在目标机缺少 WebView2 运行时时，可能从微软下载该运行时；WebView2、Windows 更新等系统组件也可能按自身策略联网。
- 首次启动展示《使用前请知悉》摘要，勾选后点「开始使用」；设置页可展开完整条款，版本号与时间写入 `settings.json`，条款更新后会重新提示。完整第三方许可证见仓库内 `THIRD-PARTY-LICENSES.md`（`LICENSE`、`NOTICE`、`PRIVACY.md`、`SECURITY.md` 同在仓库根目录）。
- 「自启动时仅热键运行」默认关闭；进入仅热键模式前还有一次带勾选承诺的二次确认。
- 自动剪贴板、拖出文件、云同步目录都有界面提示：内容可能被其他应用或第三方服务读取、留存、上传。
- 卸载通常不会删除截图与 `settings.json`，也可能留下拖拽图标；若开启过开机自启，卸载前请先关闭，否则 Run 值 / XDG autostart 文件可能残留。

---

## 6. 已知边界（不是 bug）

- 单显示器为主：多显示器坐标已统一，但轮盘定位只按「球所在显示器」计算。
- 艺术字/手写体、6–8px 极小字不在能力范围内（文字识别已移除）。
- 首次启动若 `Alt+S` 被其它软件占用，会提示并回退默认组合。
- 本项目不提供预编译安装包；若自行构建 Windows 安装包则未签名，SmartScreen 会提示「未知发布者」。
- **Linux**：已在 Ubuntu 24.04.5（GNOME Xorg，1280×800）验证 截图 / 活动窗口识别 / 标注 / 剪贴板 / 托盘 / 设置 / 自启 / 全局热键 / 点击穿透；Wayland 未验证（全局热键与置顶受限），暂按不支持处理。
- **Linux 窗口差异**：GNOME/Mutter 不允许窗口悬出屏幕，因此窗口固定 480×480，悬浮球位于工作区右上角内侧（约 240px 内缩），不能像 Windows 一样贴到角落；拖出到文件管理器、HiDPI 分数缩放与多显示器尚未完整验证。

## 7. 路线图

| 阶段 | 内容 |
|---|---|
| 0.2.0 | ✅ 仅截图、20 张扇形轮盘、仅热键模式、开机自启、单页设置（滚动截屏占位已移除） |
| 0.3 | 序号/聚光灯/放大镜教学标注 |
| 0.4 | MCP Server / CLI / 本地 HTTP（给智能体直接调用） |
| 0.5 | 敏感信息自动打码 |
| 0.6 | Linux X11 初版（Ubuntu 24.04 已验证；Wayland 与 deb/AppImage 打包待做）/ macOS 移植（见 docs/HANDOFF.md） |

---

## 8. 开源与许可

- 许可证：**Apache-2.0**（含明示专利授权），第三方组件见 `NOTICE`，许可证全文见 `THIRD-PARTY-LICENSES.md`，合规清单见 `docs/COMPLIANCE.md`。
- 项目简介见 `docs/OVERVIEW.md`（[English](docs/OVERVIEW.en.md)）；开源前审计记录见 `docs/OPEN-SOURCE-AUDIT.md`。本项目仅提供源码，不发布预编译安装包或二进制。
- 应用内声明分三层：首次启动勾选知悉 → 设置页摘要 → 应用内完整条款；知悉版本与时间记录在 `settings.json`。声明只约束本项目官方发布的构建，第三方修改版由其发布者负责。
- **跨平台移植（macOS / Linux）**：交接文档 `docs/HANDOFF.md` 面向接手的开发者 /
  AI Agent，覆盖架构铁律、平台差异（TCC 权限、Wayland 限制、打包签名）、
  任务清单、CI 骨架与验收标准。
- **名称与图标**：`Orbclip` 名称、剪刀图标及相关标识当前以 ™ 标注（尚未完成商标注册），不随 Apache-2.0 代码许可一并授予；第三方修改版 / 分支请更换名称与图标，不得暗示官方认可或使用官方发布渠道。注册完成后会更新为 ® 并补充注册号。
- 反馈与联系：项目仓库 <https://github.com/SmoneX/Orbclip> 的 Issue；隐私问题见 `PRIVACY.md`（对应应用内条款 1.5），安全漏洞请按 `SECURITY.md` 私下报告。
- 本软件按「现状」提供，不附带任何明示或默示担保；使用与误用的责任边界见
  LICENSE 与应用内声明。
