<script lang="ts">
  import type { Settings } from './types';
  import LegalText from './LegalText.svelte';
  import { LEGAL_VERSION } from './legal';

  interface Props {
    settings: Settings;
    onClose: () => void;
    onSave: (next: Settings) => void | Promise<void>;
    onOpenDir: () => void;
  }

  let { settings, onClose, onSave, onOpenDir }: Props = $props();
  // svelte-ignore state_referenced_locally
  let draft = $state<Settings>({ ...settings });

  let saving = $state(false);

  /** Cloud-synced capture folders silently upload screenshots. This is a
   *  string check on purpose: the path comes from Rust's `picture_dir()`, and
   *  known-folder redirection makes the OneDrive prefix visible here. */
  function isSyncedDir(path: string): boolean {
    const p = (path || '').toLowerCase();
    return [
      'onedrive',
      'dropbox',
      'google drive',
      'googledrive',
      'icloud',
      'nutstore',
      '坚果云',
      '百度网盘',
      'baidunetdisk',
      'weiyun',
      '微云'
    ].some((key) => p.includes(key));
  }

  function acceptedAtText(iso: string): string {
    if (!iso) return '未记录';
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? iso : d.toLocaleString();
  }

  function openLegal() {
    const el = document.querySelector<HTMLDetailsElement>('details.legal-more');
    if (!el) return;
    el.open = true;
    el.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  }

  async function save() {
    if (saving) return;
    saving = true;
    try {
      await onSave(draft);
    } finally {
      saving = false;
    }
  }
</script>

<div class="scrim" role="presentation" onclick={onClose}></div>

<div class="panel glass">
  <header>
    <div>
      <div class="title">Orbclip 设置</div>
      <div class="sub tiny muted">0.2.0 · 仅截图 · Apache-2.0</div>
    </div>
    <button class="close" onclick={onClose} aria-label="关闭">×</button>
  </header>

  <div class="body">
    <section class="wide">
      <h3>快捷键</h3>
      <label class="row">
        <span>区域截屏</span>
        <input class="hk" bind:value={draft.hotkeyCapture} placeholder="Alt+S" spellcheck="false" autocomplete="off" />
      </label>
      <label class="row">
        <span>显示 / 隐藏悬浮球</span>
        <input class="hk" bind:value={draft.hotkeyToggle} placeholder="Alt+O" spellcheck="false" autocomplete="off" />
      </label>
      <label class="row">
        <span>展开 / 收起轮盘</span>
        <input class="hk" bind:value={draft.hotkeyMenu} placeholder="Alt+Q" spellcheck="false" autocomplete="off" />
      </label>
      <p class="note">须含 <b>Ctrl / Alt / Shift</b>，如 <b>Ctrl+Shift+A</b>；保存即生效，仅热键模式下同样有效。</p>
    </section>

    <section class="wide">
      <h3>悬浮球与轮盘</h3>
      <label class="row col">
        <span>不透明度 <b>{Math.round(draft.orbOpacity * 100)}%</b></span>
        <input type="range" min="0.3" max="1" step="0.02" bind:value={draft.orbOpacity} />
      </label>
      <label class="row">
        <span>保持轮盘展开（连续拖出多张）</span>
        <input type="checkbox" bind:checked={draft.pinMenu} />
      </label>
      <p class="note">轮盘保留最近 <b>20</b> 张，最新的一张在弧心；指针停在中层 / 外层卡片上时轮盘自动转动，越靠边越快，悬停的卡片放大预览并可拖出。</p>
    </section>

    <section>
      <h3>截图</h3>
      <label class="row">
        <span>确认后自动复制到剪贴板</span>
        <input type="checkbox" bind:checked={draft.autoClipboard} />
      </label>
      <p class="note">截图会进入系统剪贴板，其他应用可能读取；Windows 剪贴板历史 / 云同步可能留存。敏感内容请先关闭相关功能。</p>
      <div class="row static">
        <span>保存目录</span>
        <button class="link" onclick={onOpenDir}>打开目录</button>
      </div>
      <p class="path tiny muted" title={draft.captureDir || 'Pictures/Orbclip'}>{draft.captureDir || 'Pictures/Orbclip'}</p>
      {#if isSyncedDir(draft.captureDir)}
        <p class="note warn">该目录可能在网盘 / 云同步范围内，截图会自动上传。处理敏感内容前请调整同步设置。</p>
      {/if}
    </section>

    <section>
      <h3>启动</h3>
      <label class="row">
        <span>开机自启（登录后运行）</span>
        <input type="checkbox" bind:checked={draft.autoStart} />
      </label>
      <label class="row" class:muted={!draft.autoStart}>
        <span>自启动时仅热键运行（无界面）</span>
        <input type="checkbox" bind:checked={draft.startSilent} disabled={!draft.autoStart} />
      </label>
      <p class="note">仅热键模式下<b>无悬浮球、无托盘、无任务栏按钮</b>，按 <b>{draft.hotkeyToggle}</b> 唤回。请勿用于未经他人同意的截取或监控。</p>
    </section>

    <section class="wide about">
      <h3>关于 · 许可与说明</h3>
      <p class="note legal">
        Orbclip v0.2.0 · 仅截图 · <b>Apache-2.0</b>（第三方组件见 NOTICE，许可证全文见 THIRD-PARTY-LICENSES.md）。
        运行时只在本机工作：不联网、不上传、无遥测（如需自行构建 Windows 安装程序，缺少 WebView2 时可能从微软下载运行时）。轮盘显示最近 20 张，<b>截图文件不会自动删除</b>；卸载通常不删除截图，建议先关闭开机自启。
        请只截取你有权处理的内容，不得用于偷拍、未经同意的监控或侵犯他人隐私、肖像、著作权。本项目仅提供源码，不提供预编译安装包；详见下方完整条款与 PRIVACY.md。
      </p>
      <details class="legal-more">
        <summary>查看完整条款</summary>
        <div class="legal-scroll"><LegalText /></div>
      </details>
      <p class="note tiny muted">条款版本 {LEGAL_VERSION} · 同意时间：{acceptedAtText(settings.legalAcceptedAt)}</p>
    </section>
  </div>

  <footer>
    <button class="link left" onclick={openLegal}>查看完整条款</button>
    <span class="tiny muted">改完点保存立即生效</span>
    <button class="primary" onclick={save} disabled={saving}>{saving ? '保存中…' : '保存'}</button>
  </footer>
</div>

<style>
  /* A compact centred CARD instead of `inset:12px` filling the whole window:
     less screen occupation, and it can never leave the (clamped) window. */
  .scrim {
    position: fixed; inset: 0; z-index: 60;
    background: rgba(140, 180, 235, 0.10);
    pointer-events: auto;
  }
  .panel {
    position: fixed; left: 50%; top: 50%;
    transform: translate(-50%, -50%);
    width: 412px; height: 458px;
    max-width: calc(100vw - 20px); max-height: calc(100vh - 20px);
    border-radius: 18px;
    display: flex; flex-direction: column; overflow: hidden;
    color: var(--ob-ink);
    z-index: 61;
    /* Fully opaque on purpose. The window is transparent, so a translucent
       card lets the desktop text bleed through and the labels become
       unreadable — the one place where "frosted" loses to legibility. */
    background: linear-gradient(160deg, #fdfeff 0%, #f0f7ff 62%, #e6f1ff 100%);
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }
  header {
    display: flex; justify-content: space-between; align-items: flex-start;
    padding: 11px 15px 8px;
    border-bottom: 1px solid rgba(43,124,246,0.16);
    flex: none;
  }
  .title { font-size: 14px; font-weight: 700; }
  .sub { margin-top: 2px; }
  .close {
    width: 26px; height: 26px; border-radius: 8px; font-size: 19px; line-height: 1;
    color: var(--ob-ink-soft); flex: none;
  }
  .close:hover { background: rgba(43,124,246,0.12); }

  /* Two columns: the long groups (hotkeys, orb/wheel) get the full width, the
     two short ones (capture, startup) share a row. That is what keeps all five
     groups readable inside a 480x480 window without scrolling. */
  .body {
    flex: 1; min-height: 0; overflow-y: auto; padding: 2px 16px 2px;
    display: grid; grid-template-columns: 1fr 1fr;
    column-gap: 18px; align-content: start;
  }
  section { padding: 5px 0 3px; border-bottom: 1px solid rgba(43,124,246,0.10); }
  section.wide { grid-column: 1 / -1; }
  section:last-child { border-bottom: none; }
  .about .legal {
    font-size: 10.5px;
    line-height: 1.55;
    padding: 6px 8px;
    border-radius: 8px;
    background: rgba(43, 124, 246, 0.06);
    border: 1px solid rgba(43, 124, 246, 0.16);
  }
  .legal-more { margin-top: 5px; }
  .legal-more summary {
    cursor: pointer;
    font-size: 10.5px;
    font-weight: 650;
    color: var(--ob-blue-deep);
    padding: 2px 0;
  }
  .legal-scroll {
    max-height: 230px;
    overflow-y: auto;
    margin-top: 4px;
    padding: 7px 9px;
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.68);
    border: 1px solid rgba(43, 124, 246, 0.16);
  }
  h3 {
    font-size: 11px; font-weight: 700; letter-spacing: .5px;
    color: var(--ob-blue-deep); margin: 0 0 2px;
  }

  .row {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 3.5px 0; font-size: 11.5px; cursor: pointer;
  }
  .row.col { display: block; }
  .row.col > span { display: flex; justify-content: space-between; margin-bottom: 4px; }
  .row.static { cursor: default; }
  .row.muted { opacity: .5; }
  .row b { color: var(--ob-blue-deep); }

  .hk {
    width: 116px; flex: none; padding: 4px 8px;
    border-radius: 7px; font-size: 11.5px; font-family: var(--font-mono, monospace);
    color: var(--ob-blue-deep); text-align: center;
    background: rgba(255,255,255,0.72);
    border: 1px solid rgba(43,124,246,0.26);
    outline: none;
  }
  .hk:focus { border-color: var(--ob-blue); box-shadow: 0 0 0 2px rgba(43,124,246,0.18); }

  input[type='checkbox'] { accent-color: var(--ob-blue); width: 15px; height: 15px; flex: none; }
  input[type='checkbox']:disabled { cursor: not-allowed; }
  input[type='range'] { width: 100%; accent-color: var(--ob-blue); }

  .note { font-size: 10px; line-height: 1.45; color: var(--ob-ink-soft); margin: 4px 0 1px; }
  .note b { color: var(--ob-blue-deep); }
  .note.warn {
    color: #8a5200;
    background: rgba(255, 176, 60, 0.14);
    border: 1px solid rgba(255, 176, 60, 0.32);
    border-radius: 6px;
    padding: 4px 6px;
  }
  /* One line + ellipsis: a break-all path splits "Orbclip" itself and reads
     worse than a truncated one. The full path is in the tooltip. */
  .path {
    font-size: 10px; margin: 1px 0 2px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .link {
    font-size: 11px; color: var(--ob-blue-deep); text-decoration: underline;
    padding: 2px 0; flex: none;
  }
  .link.left { text-align: left; }

  footer {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 7px 14px; flex: none;
    border-top: 1px solid rgba(43,124,246,0.16);
    background: rgba(255,255,255,0.40);
  }
  .primary {
    padding: 6px 16px; border-radius: 9px;
    font-size: 12px; font-weight: 650; color: #fff; flex: none;
    background: linear-gradient(135deg, #4b93ff, #2b6fe4);
    box-shadow: 0 4px 12px rgba(43,124,246,0.32);
  }
  .primary:hover { filter: brightness(1.08); }
  .primary:disabled { opacity: .6; }
</style>
