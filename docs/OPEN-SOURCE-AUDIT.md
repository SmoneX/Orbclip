# Orbclip 开源前审计记录

日期：2026-12-25  
审计对象：当前仓库工作区源码及其导出副本（不含 `node_modules/`、`dist/`、`target/`、`.git/` 等构建产物与私有历史）

## 1. 结论摘要

| 审计项 | 结果 |
|---|---|
| 主许可证 | **Apache-2.0**，`LICENSE` 全文在仓库根目录；`NOTICE` 列明主要第三方组件 |
| 第三方依赖许可 | `THIRD-PARTY-LICENSES.md` 联集覆盖 Windows（x86_64）与 Linux（x86_64）目标，共 **492** 个组件；无 GPL / AGPL / SSPL / 非商业（NC）/ UNKNOWN 组件 |
| 强 copyleft 依赖 | 未发现 GPL/AGPL 代码；Tauri 传递依赖中的 4 个 MPL-2.0 crate（`cssparser`、`selectors`、`dtoa-short`、`option-ext`）保留许可全文与源码链接，未修改其文件 |
| 系统库（Linux） | GTK / WebKitGTK / libayatana-appindicator3 为系统发行的 LGPL 动态库，不静态链接、不打包源码；`NOTICE`、`docs/COMPLIANCE.md` 已声明 |
| 源码来源 | 项目为原创实现；未包含 GPL 截图工具源码或其改写；图标由 `scripts/make_icon.py` 程序化生成，无第三方图片/字体素材 |
| 敏感内容 | 源码、文档、脚本中未见 API Key / Token / 私钥 / 密码 / 个人邮箱 / 手机号 / 敏感截图 / 模型权重 / 本机绝对路径；图片仅程序生成的 5 个图标与 `docs/images/overview.jpg`（Ubuntu 虚拟机演示截图，无个人信息）；导出副本无构建产物与 `.git` |
| 运行时网络 | 源码无 HTTP/TCP 请求、遥测、崩溃上报、更新检查或模型下载；唯一与网络相关的机制为系统组件或用户自行构建 Windows 安装包时的 WebView2 下载 |
| 数据落盘与系统侵入 | 仅写用户目录（截图、配置、拖拽图标、可选的自启项）；Linux 不需要 root、不写 `/etc`、不安装 systemd 服务、不改 dconf/gsettings；X11 热键为进程内抓取、退出即释放 |
| 法律文案一致性 | 应用内《使用前请知悉》**1.5**、`PRIVACY.md`、`README.md`、`docs/COMPLIANCE.md` 中的路径、来源、责任限制、许可证优先条款已逐项核对；不改变 Apache-2.0 授予的权利，保留依法不可排除的责任 |
| 分发政策 | **仅发布源码**，不提供预编译安装包或二进制；文档与界面文案已同步该政策 |

## 2. 检查方法与命令

- 敏感信息/路径扫描：在导出目录运行正则扫描（私钥头、GitHub/OpenAI/AWS 等 Token 模式、邮箱、手机号、开发机路径、内部项目名、旧功能关键字）
- 许可清单：`node scripts/generate-licenses.mjs --check`
- 前端：`npm run check`、`npm run build`
- Rust：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --lib`
- Linux：Ubuntu 24.04.5（GNOME Xorg，1280×800）虚拟机内构建并实测截图/活动窗口识别/标注/保存/剪贴板/托盘/设置/自启/热键/点击穿透；`cargo test --lib` 通过（详见 `docs/TESTING.md` 末尾）
- 产物检查：导出副本与仓库逐文件比对；图片资源仅 5 个程序生成的 PNG/ICO 图标与 `docs/images/overview.jpg`（Ubuntu 虚拟机演示截图，无个人/敏感信息）

## 3. 发现与处理

1. **源码注释含内部参考稿文件名**（`src/app.css`）：已移除具体参考来源字样，改为中性设计说明，避免对外暗示使用了第三方美术资源。
2. **`NOTICE` 含无关第三方产品名**：已删除该名称，并补充 Linux 绑定与系统库说明。
3. **早期私有 git 历史曾出现开发机绝对路径**：当前工作区与导出副本已无此内容；**公开时须从干净源码目录重新初始化仓库，不要直接推送现有私有历史**（已写入 `docs/COMPLIANCE.md` 发布清单）。
4. **“仅提供源码”政策同步**：更新 `README.md`、`PRIVACY.md`、`NOTICE`、`docs/COMPLIANCE.md`、应用内条款（升至 1.5）与设置页摘要，明确不发布预编译安装包/二进制。
5. **代码审计中修复并回归验证的问题**：
   - 拖拽选区在松开时因派生状态被清空而被误判为点击（改为直接读取原始坐标）
   - Linux 取景层被 GNOME 限制在工作区且无法获得焦点（改用全屏窗口并主动聚焦 WebKit/窗口）
   - Linux 裁剪坐标受窗口阴影偏移（改用 `inner_position()`）
   - Linux 活动窗口高亮误命中 Orbclip 自身窗口（按 `_NET_WM_PID` 排除自身）
   - GTK 将不可缩放窗口冻结在 200×200（Linux 保持可缩放，其他平台启动时关闭缩放）

## 4. 发布前仍需人工完成

- **商标检索与注册**：`Orbclip` 名称与图标当前以 ™ 标注、尚未注册；完成检索/注册后再更新为 ® 并 bump `LEGAL_VERSION`
- **法务审阅**：本审计与合规文档为工程检查，不构成法律意见
- **核对公开仓库地址与联系方式**：当前按 GitHub 账号 `SmoneX` 与仓库名 `Orbclip` 写入；如仓库地址不同需统一修改 `src/lib/legal.ts` 的 `LEGAL_REPO_URL` 及 README / PRIVACY / SECURITY / CONTRIBUTING
- **Linux 已知边界**：Wayland、HiDPI 分数缩放、多显示器、从轮盘拖出到文件管理器尚未验证（已在 README 声明）
- **若未来改变政策发布二进制/安装包**：需另行完成安装包内容验收、签名与对应平台合规检查

## 5. 复现检查

```bash
npm run check && npm run build && npm run licenses:check
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --lib
```
