# Orbclip 跨平台继续开发交接文档（macOS / Linux）

> 本文档写给将要接手 macOS 与 Linux 移植的开发者或 AI Agent。
> 阅读顺序：先通读本文，再读 `README.md`、`docs/COMPLIANCE.md`、`docs/TESTING.md`，
> 然后按「铁律」一节核对理解，最后按平台任务清单开工。
> 文档对应源码版本 **0.2.0（Windows 已完成）**。

---

## 0. 项目一句话

Orbclip 是一个**仅截图**的桌面工具：悬浮球 + 周期轮盘（最近 20 张），
区域截屏 → 自动复制剪贴板 → 以**真实文件**（非路径文本）原生拖出到任意 Agent /
资源管理器；支持打开文件位置、高清预览、全局热键、托盘、仅热键模式、开机自启。
无录屏、无 OCR、无翻译、无模型文件、无遥测。

技术栈：**Tauri 2 + Rust + Svelte 5（ runes：`$state`/`$derived`/`$effect` ）+ TypeScript + Vite 7**。
截图引擎：**xcap**。拖出：**drag (drag-rs)**。许可：**Apache-2.0**（DCO 贡献）。

## 1. 源码目录结构

```
Orbclip/
├─ src/                      # 前端（WebView 内运行）
│  ├─ App.svelte             # 模式机 idle|capturing|settings + IPC 胶水 + 热键事件分发
│  ├─ lib/
│  │  ├─ Orb.svelte          # 悬浮球 + 480x480 轮盘板：扇形几何、指针速度滚动、
│  │  │                      #   单击选中/再击高清预览、右键打开文件位置、拖出门控
│  │  ├─ Annotator.svelte    # 截屏取景覆盖层（框选、尺寸条、Enter/Esc）
│  │  ├─ Settings.svelte     # 设置面板（含关于/使用条款）
│  │  ├─ ipc.ts              # 全部 invoke 封装（唯一 IPC 入口）
│  │  ├─ types.ts            # 前后端共享类型（字段 camelCase 对应 Rust serde rename）
│  │  └─ Icon.svelte         # 内联 SVG 图标
├─ src-tauri/
│  ├─ tauri.conf.json        # 单窗口 main（120x120→480x480→全屏），透明无边框置顶
│  ├─ Cargo.toml             # 平台依赖集中在 [target.'cfg(windows)']
│  ├─ capabilities/default.json
│  └─ src/
│     ├─ main.rs             # 5 行入口
│     ├─ lib.rs              # setup：窗口初始摆放、托盘、热键注册与分发
│     │                      #   （事件 'orbclip-hotkey'，payload: capture|toggle|menu）
│     ├─ commands.rs         # 全部 #[tauri::command]（~800 行，见 §4 IPC 清单）
│     ├─ capture.rs          # xcap 冻结帧（防滤镜根因，见 §3）
│     ├─ dragout.rs          # drag crate 封装；Linux 已留 GTK seam
│     ├─ config.rs           # 热键解析/校验/注册、settings.json 读写、开机自启
│     ├─ state.rs            # AppState（center/menu/overlay/frozen/recent/settings）
│     ├─ window_detect.rs    # 活动窗口识别（Windows DWM；Linux X11 _NET_ACTIVE_WINDOW）
│     └─ platform.rs         # 跨平台 trait seam（契约文档，当前允许 dead_code）
├─ docs/  COMPLIANCE.md · TESTING.md · HANDOFF.md（本文）
├─ LICENSE（Apache-2.0） · NOTICE（第三方组件）
└─ README.md
```

数据位置（Windows 现状，其他平台按 XDG/Apple 惯例落位）：
- 截图：`Pictures/Orbclip/*.png` + 同名 sidecar JSON（宽高、来源、缩放、时间——**本地时间**）
- 设置：`%APPDATA%/app.orbclip.desktop/settings.json`

## 2. 架构铁律（违反任何一条都会回归 Windows 已验证行为）

1. **单窗口方案**：只有一个 `main` 窗口，悬浮球（120×120 逻辑px）↔ 轮盘（480×480）↔
   截屏取景层（整屏）都是**同一个窗口 resize**，球心在两种尺寸下都精确居中
   （anchor 60/60 与 240/240），所以球永不跳。macOS/Linux 不许改成多窗口。
2. **物理像素契约**：一切跨边界坐标（Rust ↔ 前端、显示器、xcap）用**物理像素**；
   逻辑↔物理换算只发生在明确标注处（`scale_factor`）。HiDPI 下错用逻辑 px 是
   历史上最大的 bug 源。
3. **钳位不写回**：`clamp_center` 按内容感知边距钳位窗口（`View::{Idle,Menu,Settings}`），
   钳位结果**不得写回** `AppState.center` ——存储的球心是用户的球位置，钳位偏移是
   临时的，收起后球必须精确回原位（「贴边漂移」教训）。
4. **冻结帧防滤镜**：截屏前 `hide → sleep 90ms → xcap 冻结整屏 → 铺取景层`，
   `grab_region` 从冻结帧裁切。这是「截图带蓝色滤镜」bug 的修复方案，
   因为 xcap 抓的是 DWM 合成后桌面，取景层遮罩会被烘进成品。
5. **路径 containment**：所有接收文件路径的 IPC（`start_drag_file` / `reveal_capture` /
   `load_full_image`）必须先 canonicalize 并校验在截图目录内。新增 IPC 一律照此办理。
6. **不抢焦点**：窗口 `focus:false`。悬浮球/轮盘不得偷当前应用焦点（副作用之一：
   WebView 收不到键盘事件，Esc 等热键全走全局热键或点击路径）。
7. **CSP 最小化**：见 tauri.conf.json；缩略图与高清图都是 data URL（`img-src data:`）。
8. **前端改动必须 `npm run build`** 再 cargo 编译——Tauri 在编译期嵌入 dist，
   只跑 cargo 会得到旧 UI（反复踩过的坑）。
9. **每次提交前**：`cargo test --lib`（当前 8 passed）+ `npx svelte-check`（0/0）。

## 3. 关键实现速查（改前必读对应源码）

| 功能 | 文件 | 要点 |
|---|---|---|
| 窗口预设与钳位 | commands.rs `apply_window_preset` / `clamp_center` | Menu 内容感知边距 L155/T145/R82/B135 逻辑px，窗口允许悬出屏幕 |
| 冻结帧 | capture.rs `freeze_monitor` + commands.rs `prepare_overlay` | hide→sleep→xcap→存 AppState.frozen；`finish_overlay` 释放 |
| 轮盘几何 | Orb.svelte | FAN_R=104、ARC_STEP=22、pos 浮点槽位、SPIN_DEAD=1.5 死区（中心±1 张不滚动） |
| 指针速度滚动 | Orb.svelte `onPointerTrack`/`applySlots` | 指针角度→槽位→速度；hover 边界事件维持静止指针滚动 |
| 高清预览 | Orb.svelte `visibleBoardRect` + commands.rs `load_full_image` | 窗口∩显示器交集，≤400px 自适应；原图≤2048px，按需解码 |
| 原生拖出 | dragout.rs | drag crate；`start_drag` 阻塞式 OLE 循环；前端 pointerdown 触发 |
| 热键 | config.rs `parse/validate_hotkeys/action_for` + lib.rs | 三键（截 Alt+S / 球 Alt+O / 轮盘 Alt+Q），可设置、被占用回退默认 |
| 托盘 | lib.rs `build_tray` | tauri tray；仅热键模式时隐藏（唯一恢复路径之一） |
| 仅热键模式 | lib.rs `set_silent` | 球+托盘+任务栏全隐藏，热键保活；进入前必须二次确认 |

## 4. IPC 命令清单（lib.rs generate_handler）

`get_recent · get_settings · update_settings · set_menu(active,panel) ·
load_thumbnails · load_full_image · prepare_overlay(active) · finish_overlay(menu) ·
begin_orb_drag · move_orb(dx,dy) · end_orb_drag · focus_window · grab_region ·
commit_capture · start_drag_file · reveal_capture · open_captures_dir ·
hide_app · show_app · toggle_orb · orb_visible · set_silent · quit_app`

前端事件：`'orbclip-hotkey'`（payload: `'capture' | 'toggle' | 'menu'`）。

## 5. 平台特定代码现状（移植工作 = 处理这些点）

### 已跨平台（无需改动，但需在目标系统验证）
- `capture.rs`：xcap 支持 Windows(DXI) / macOS(ScreenCaptureKit) / Linux(X11)
- `dragout.rs`：drag crate 非 Linux 走 Tauri 窗口；**Linux GTK 路径已写好**（`window.gtk_window()`）
- `commands.rs reveal_capture`：三分支已齐（Win=SHOpenFolderAndSelectItems，mac=`open -R`，Linux=`xdg-open`）
- 托盘、全局热键插件、窗口管理：Tauri 层面跨平台

### Windows-only，需要移植
| 位置 | 内容 | macOS 方案 | Linux 方案 |
|---|---|---|---|
| Cargo.toml `[target.'cfg(windows)']` | winreg + windows-sys | 移除依赖（分支已 cfg 隔离） | 同左 |
| config.rs `apply_autostart` | HKCU Run 注册表键 | **待实现**：macOS 13+ 用 SMAppService，旧系统写 `~/Library/LaunchAgents/*.plist` | **已实现**：写用户级 `~/.config/autostart/orbclip.desktop`（XDG，仅当前用户） |
| config.rs 行 159 | 非 Windows 直接返回 Err「仅支持 Windows」 | 实现后删除该守卫 | 已改为仅 Windows / Linux 支持，macOS 仍返回 Err |
| lib.rs 托盘「打开截图目录」 | 硬编码 `explorer` | **待改**：`open` | **已改**：`xdg-open` |

### Linux 当前进度（2026-12-25，Ubuntu 24.04 GNOME Xorg 虚拟机实测）
- ✅ XDG 自启（写/删 `~/.config/autostart/orbclip.desktop`）、托盘目录 `xdg-open`、`xcb` 读取 `_NET_ACTIVE_WINDOW` 活动窗口并提供高亮（用 `_GTK_FRAME_EXTENTS` 裁剪 GTK 阴影）
- ✅ Linux 窗口策略：GNOME/Mutter 不允许窗口悬出屏幕，Linux 固定使用 480×480 板（idle/菜单/设置一致），悬浮球随 `clamp_center` 限制在工作区内；`resizable` 在 Linux 必须为 true（否则 GTK 冻结在首次尺寸，无法程序化缩放），Windows/macOS 在 `setup` 中调用 `set_resizable(false)` 保持固定
- ✅ 取景层用 `set_fullscreen(true)` 覆盖顶栏/Dock 并取得焦点；恢复时先 `set_fullscreen(false)` → hide → 等 WM 状态稳定后重新 `apply_window_preset` 再 show（否则 GTK 会异步恢复成最大化窗口）
- ✅ 焦点：`focus_webkit` 让 WebKitWebView 拿到 GTK 焦点，`force_focus_overlay` 通过 X11 `SetInputFocus` 绕过 GNOME 焦点窃取限制；选区页另提供鼠标「取消」按钮
- ✅ 取景层内 `grab_region` 使用 `inner_position()`（X11 `outer_position` 含 WM 阴影偏移）；选区与裁剪已核对一致
- ✅ `cargo test --lib` 在 Linux 8 passed；`svelte-check`／`vite build`／`cc` 链接通过（VM 的 rustc 1.100.1 会随机崩溃，使用 `rustup` 安装的 1.90.0 + `CARGO_PROFILE_DEV_DEBUG=0` 构建；这是 VM 环境问题）
- ⬜ Wayland（全局热键/置顶/窗口识别未适配）、分数缩放 HiDPI、多显示器、拖出文件到文件管理器手动验收、`.deb`/AppImage 打包（Linux 构建依赖：`libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev libpipewire-0.3-dev libxcb1-dev libxcb-randr0-dev libgbm-dev libclang-dev pkg-config`）

### 平台硬差异（不能只编译，必须行为验证）
| 主题 | macOS | Linux |
|---|---|---|
| **屏幕录制权限** | **TCC 强制**：首次截屏触发「屏幕录制」授权弹窗；需检测 `CGPreflightScreenCaptureAccess` / `CGRequestScreenCaptureAccess`，未授权时给出引导 UI（设置面板提示 + 打开系统设置 deep link）。Info.plist 加 `NSScreenCaptureUsageDescription` | X11 直接可用；**Wayland 下 xcap 不可用**，需 fallback 到 `xdg-desktop-portal` Screenshot DBus 接口 |
| 托盘 | 菜单栏，正常 | 需系统装 `libayatana-appindicator`（deb 依赖声明）；GNOME 需扩展 |
| 全局热键 | Carbon，正常 | X11 正常；**Wayland 不可靠**，评估 GlobalShortcuts portal |
| 置顶窗口 | 正常 | **GNOME Wayland 忽略 alwaysOnTop**——文档里声明限制即可，勿 hack |
| 跳过任务栏 | 等价行为是 Dock 图标：仅热键模式应配合 `NSApplication.activationPolicy(.accessory)`，恢复时切回 `.regular`——注意切回时机，避免窗口失焦 | 各桌面差异大，验证 KDE/GNOME |
| 透明窗口 | 正常 | X11 需合成器（无合成器时透明变黑底——可在文档声明）；Wayland OK |
| 打包 | `.app` + `.dmg`；分发需 **codesign + notarize**（Apple Developer ID，$99/年），否则 Gatekeeper 拦截 | `.deb`（声明 `libwebkit2gtk-4.1-0`、`libayatana-appindicator3-1` 等）+ AppImage |
| HiDPI | Retina 默认 2x，重点回归物理像素契约 | 多数 1x；分数缩放 X11 下测一轮 |

## 6. 开发与测试环境（回答「是否必须在对应系统上开发」）

- **写代码**：任何机器均可。代码平台分支全部 `cfg` 隔离，Windows 机器能编译
  非目标平台的公共代码（xcap/drag/tauri 均跨平台），只有平台私有 API 段
  （如 SMAppService）需要目标平台或有条件跳过。
- **构建/测试/验收**：**必须**在目标系统。最低成本路径是 GitHub Actions 三平台 CI：

```yaml
# .github/workflows/ci.yml（建议骨架）
name: ci
on: [push, pull_request]
jobs:
  build:
    strategy:
      fail-fast: false
      matrix:
        include:
          - { os: windows-latest, target: x86_64-pc-windows-msvc }
          - { os: macos-latest,   target: aarch64-apple-darwin }
          - { os: ubuntu-22.04,   target: x86_64-unknown-linux-gnu }
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: 22 }
      - run: npm ci
      - run: npx svelte-check
      - run: npm run build
      # Linux 需先装系统依赖：
      #   libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
      - run: cargo test --lib
        working-directory: src-tauri
      - run: cargo build --release --features tauri/custom-protocol
        working-directory: src-tauri
```

- 交互行为（拖出、托盘、热键、权限弹窗）CI 测不了，需要目标系统真机或虚拟机
  跑 `docs/TESTING.md` 全清单（macOS 建议 GitHub Actions 的 macos runner 或
  任意 Mac；Linux 建议一台 Ubuntu 22.04/24.04 真机 + GNOME 与 KDE 各一轮）。
- Rust 工具链：stable ≥ 1.77（tauri 2 要求）；Node ≥ 20（本项目用 22）。

## 7. 各平台验收标准（Definition of Done）

公共（每平台都要过）：
1. `cargo test --lib` 全绿、`svelte-check` 0/0
2. `docs/TESTING.md` 组 1–7 中与平台相关的用例全过，特别是：
   截屏保存 → 剪贴板 → 拖出到资源管理器/Agent → 打开文件位置 → 三热键 →
   首启《使用条款与免责声明》勾选 → 仅热键模式二次确认与唤回 → 开机自启开关幂等
3. 球贴屏幕四边时：轮盘展开内容完整可见、高清预览完整在屏、收起后球零漂移
4. HiDPI（macOS Retina / Linux 分数缩放）下截屏尺寸正确

平台附加：
- **macOS**：TCC 引导闭环（拒绝授权时有明确提示而非黑图）；签名+公证后可分发；
  Dock 行为符合「无界面运行、唤回有入口」
- **Linux**：X11 初版已通过（Ubuntu 24.04 GNOME Xorg：截图/活动窗口/框选/标注/剪贴板/托盘/设置/自启/热键/点击穿透，`cargo test --lib` 8 passed）；Remaining：Wayland 限制清单（置顶/热键/窗口识别明确不支持或后续接 portal）、分数缩放与多显示器、拖出手动验收、`.deb`/AppImage 打包与干净系统安装验收

## 8. 红线（Agent 必须遵守）

- 不破坏 Windows 现有行为：所有平台分支用 `cfg` 隔离，禁止改动公共路径的行为语义
- 不新增 IPC 时跳过路径校验；不放宽 CSP；不把钳位结果写回球心
- 不把 UI 改回竖直列表/玻璃条/蓝色滤镜——视觉与交互以 README 描述为准
- 每个功能点先在目标系统手动复现（TESTING.md 对应用例）再动代码
- 遵守 DCO：commit 加 `Signed-off-by`
