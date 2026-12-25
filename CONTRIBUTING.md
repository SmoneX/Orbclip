# Contributing to Orbclip

感谢你愿意贡献。Orbclip 目前以 **Windows 0.2.x** 为受支持平台；macOS / Linux 的移植在
`docs/HANDOFF.md` 中描述，属于实验性工作，不得破坏 Windows 构建与验收清单。

## 1. 开发与检查

```powershell
npm install
npm run check          # svelte-check：0 errors / 0 warnings
npm run build          # 前端产物
cargo test --manifest-path src-tauri/Cargo.toml --lib
node scripts/generate-licenses.mjs          # 依赖变化后重新生成
node scripts/generate-licenses.mjs --check  # CI 校验
# 或：npm run licenses / npm run licenses:check
```

提交前请至少跑完 `npm run check`、`npm run build` 和 `cargo test --lib`。

## 2. DCO（必须）

所有提交必须签名，表示你同意 [DCO 1.1](DCO)：

```bash
git commit -s -m "fix: ..."
```

提交信息中会出现 `Signed-off-by: Your Name <you@example.com>`。不能签署你无权提交的代码。

## 3. 代码来源与许可证

- 本项目是原创实现。**不要复制** GPL / AGPL / SSPL / 非商业许可项目的代码、图标或文案。
- 引用公开算法或小片段时，必须在 PR 中说明来源与许可证，并确认与 Apache-2.0 兼容。
- 新增依赖前先确认许可证在 `Apache-2.0 / MIT / BSD / ISC / MPL-2.0 / Zlib / Unlicense`
  范围内；引入 GPL/AGPL 依赖的 PR 会被拒绝。
- 新增或升级依赖后运行 `node scripts/generate-licenses.mjs`，并把生成结果一起提交。

## 4. 法务文案纪律

`src/lib/legal.ts` 是应用内条款的唯一来源。

- 修改实质条款（义务、责任、隐私、数据留存、网络行为）时，**必须同时 bump `LEGAL_VERSION`**，
  否则老用户不会重新确认。
- 同步检查 `PRIVACY.md`、`docs/COMPLIANCE.md`、`docs/TESTING.md` 与 README 的对应表述。
- 不要把“免责声明”写成绝对化的“一切后果自负”；保留依法不能排除的责任。
- 界面文案避免“无痕”“隐蔽”“不被发现”等表述；仅热键模式必须同时给出唤回方式。

## 5. 隐私与测试素材

- 不要在 Issue / PR 中上传真实聊天记录、身份证件、医疗信息、学生信息或未脱敏截图。
- 复现截图请使用自造内容，并遮挡用户名、路径、头像等可识别信息。
- `settings.json` 含本机路径，贴出前请删除或替换。

## 6. 平台与架构约束

- 一个透明窗口、三种尺寸（120 / 480 / 全屏）；不要引入第二个常驻窗口。
- 截图必须来自“先隐藏自身、再冻结桌面”的帧；不要把遮罩或悬浮球烘进成品。
- 空闲态点击穿透、`skipTaskbar`、仅热键模式的唤回路径不能被破坏。
- 拖出、打开位置、加载大图只允许操作截图目录内的文件。
- 新增 IPC 命令必须做参数校验；前端只通过 `src/lib/ipc.ts` 调用。

## 7. PR 检查清单

- [ ] `npm run check` 0/0
- [ ] `npm run build` 通过
- [ ] `cargo test --lib` 通过
- [ ] 依赖变化时许可证清单已重新生成
- [ ] 法律文本变化时 `LEGAL_VERSION` 已 bump，相关文档已同步
- [ ] 没有提交 `node_modules/`、`dist/`、`target/`、真实截图或本机路径
- [ ] 改动涉及 UI 时，附上脱敏后的前后截图或说明手动验证步骤
