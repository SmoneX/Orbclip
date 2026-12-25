<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import Annotator from './lib/Annotator.svelte';
  import Orb from './lib/Orb.svelte';
  import SettingsPanel from './lib/Settings.svelte';
  import LegalGate from './lib/LegalGate.svelte';
  import ConfirmDialog from './lib/ConfirmDialog.svelte';
  import { LEGAL_VERSION } from './lib/legal';
  import { api, isTauri } from './lib/ipc';
  import type { CaptureRecord, FlightItem, Region, Settings } from './lib/types';

  const defaultSettings: Settings = {
    hotkeyCapture: 'Alt+S',
    hotkeyToggle: 'Alt+O',
    hotkeyMenu: 'Alt+Q',
    autoClipboard: true,
    captureDir: 'Pictures/Orbclip',
    orbOpacity: 0.96,
    pinMenu: false,
    autoStart: false,
    startSilent: false,
    legalAcceptedVersion: '',
    legalAcceptedAt: ''
  };

  let mode = $state<'boot' | 'idle' | 'capturing' | 'settings' | 'legal'>(
    isTauri() ? 'boot' : 'idle'
  );
  /** Browser preview opens the wheel straight away: the preview exists to show
   *  the shelf, and there is no orb click target worth hunting for. */
  let menuOpen = $state(!isTauri());
  let pinned = $state(false);
  let recent = $state<CaptureRecord[]>([]);
  let thumbs = $state<Record<string, string>>({});
  let settings = $state<Settings>({ ...defaultSettings });
  let toast = $state('');
  /** Browser-preview only. In Tauri, real visibility is owned by Rust; keeping
   *  a second boolean here is exactly what used to desync with the tray/Win+D. */
  let orbVisible = $state(true);
  /** A finished file animating into the shelf. */
  let flight = $state<FlightItem | null>(null);
  /** The big preview stays pinned on this file until the orb is clicked. */
  let autoPreviewId = $state('');
  let acceptingLegal = $state(false);
  /** Confirmation for entering hotkey-only mode (no orb / tray / taskbar). */
  let silentConfirm = $state(false);
  /** Active-window frame detected when capture started (overlay CSS px). */
  let windowRegion = $state<Region | null>(null);
  let toastTimer: number | undefined;

  function showToast(message: string) {
    toast = message;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => (toast = ''), 3400);
  }

  /** Resize the transparent window BEFORE switching the DOM layout so the orb
   *  never jumps. Idle = 120x120, square menu = 480x480 (orb centred in both),
   *  capture = full monitor. */
  async function setMenuState(open: boolean, panel = false) {
    if (isTauri()) {
      try {
        await api.setMenu(open, panel);
      } catch (e) {
        showToast(`菜单切换失败：${String(e)}`);
      }
    }
    menuOpen = open;
  }

  function downscale(dataUrl: string, maxEdge: number, quality = 0.88): Promise<string> {
    return new Promise((resolve) => {
      const img = new Image();
      img.onload = () => {
        const c = document.createElement('canvas');
        const s = Math.min(1, maxEdge / Math.max(img.width, img.height));
        c.width = Math.max(1, Math.round(img.width * s));
        c.height = Math.max(1, Math.round(img.height * s));
        const ctx = c.getContext('2d');
        if (!ctx) return resolve('');
        if (maxEdge <= 120) {
          ctx.fillStyle = '#e8f2ff';
          ctx.fillRect(0, 0, c.width, c.height);
        }
        ctx.drawImage(img, 0, 0, c.width, c.height);
        resolve(c.toDataURL(maxEdge <= 120 ? 'image/png' : 'image/jpeg', quality));
      };
      img.onerror = () => resolve('');
      img.src = dataUrl;
    });
  }

  /** 256px: the hovered card pops to ~84x99 CSS px, so a 96px thumb would be
   *  visibly blurry ("what IS this screenshot?"). 256 keeps the pop crisp at
   *  a modest memory cost (~20 × 80KB base64). */
  const makeThumb = (dataUrl: string) => downscale(dataUrl, 256);

  /** Collapse the selection overlay in ONE resize, optionally re-opening the
   *  finished-file shelf. Uses the remembered (user-draggable) orb centre. */
  async function closeOverlay(finalMenu: boolean) {
    mode = 'idle';
    windowRegion = null;
    if (isTauri()) {
      try {
        await api.finishOverlay(finalMenu);
      } catch (e) {
        showToast(`窗口恢复失败：${String(e)}`);
      }
    }
    menuOpen = finalMenu;
  }

  function finishFile(record: CaptureRecord, image: string) {
    flight = { id: record.id, image };
    autoPreviewId = record.id;
  }

  async function startCapture() {
    // Alt+S can fire while the selection overlay is already up (double press,
    // or tray + hotkey in quick succession). Re-entering would freeze a new
    // frame and re-expand the window over a live Annotator. The same guard
    // keeps capture blocked until the first-run legal notice is accepted.
    if (mode !== 'idle') return;
    flight = null;
    autoPreviewId = '';
    if (menuOpen) await setMenuState(false);
    if (!isTauri()) {
      // Browser preview fixture so the window-hint UI can be inspected.
      windowRegion = { x: 360, y: 110, width: 620, height: 360 };
      mode = 'capturing';
      return;
    }
    try {
      const info = await api.prepareOverlay(true);
      windowRegion = info.windowRegion ?? null;
    } catch (e) {
      showToast(`无法展开选取层：${String(e)}`);
      return;
    }
    mode = 'capturing';
  }

  function cancelCapture() {
    return closeOverlay(pinned);
  }

  async function commitCapture(
    dataUrl: string,
    width: number,
    height: number,
    _region: Region,
    scaleFactor: number,
    source: string
  ) {
    if (!isTauri()) {
      showToast('预览模式：保存与剪贴板需要 Tauri 运行时');
      await closeOverlay(pinned);
      return;
    }
    let finished: CaptureRecord | null = null;
    let image = '';
    try {
      const record = await api.commitCapture(dataUrl, width, height, source, scaleFactor);
      recent = [record, ...recent].slice(0, 20);
      const thumb = await makeThumb(dataUrl);
      thumbs = { ...thumbs, [record.id]: thumb };
      finished = record;
      image = thumb;
      showToast(`已保存 ${width}×${height} 截图，并自动复制到剪贴板`);
    } catch (e) {
      showToast(`保存失败：${String(e)}`);
    }
    // A finished capture ALWAYS leaves the shelf open, regardless of Pin.
    await closeOverlay(!!finished);
    if (finished) finishFile(finished, image);
  }

  function handleDragFile(record: CaptureRecord) {
    if (!isTauri()) {
      showToast('预览模式：原生拖出需要 Tauri 运行时');
      return;
    }
    api.startDragFile(record.path).catch((e) => showToast(`拖出失败：${String(e)}`));
  }

  /** Right-click a thumbnail → show that file in the OS file manager. */
  function revealFile(path: string) {
    if (!isTauri()) {
      showToast('预览模式：打开文件位置需要 Tauri 运行时');
      return;
    }
    api.revealCapture(path).catch((e) => showToast(`打开位置失败：${String(e)}`));
  }

  async function toggleOrb() {
    if (mode === 'boot' || mode === 'legal') return;
    if (!isTauri()) {
      orbVisible = !orbVisible;
      showToast(orbVisible ? '悬浮球已显示' : '悬浮球已隐藏');
      return;
    }
    try {
      const visible = await api.toggleOrb();
      showToast(visible ? '悬浮球已显示' : '悬浮球已隐藏（Alt+O 恢复）');
    } catch (e) {
      showToast(String(e));
    }
  }

  /** Hotkey-only mode hides the orb, the tray icon AND the taskbar button. It
   *  is never entered on one click: the confirm dialog asks for an explicit
   *  acknowledgement first, because a hidden-entry capture tool must not look
   *  like a covert one. */
  async function requestSilent() {
    if (mode === 'boot' || mode === 'legal' || mode === 'capturing') return;
    if (!isTauri()) {
      orbVisible = false;
      showToast('预览模式：仅热键模式需要 Tauri 运行时');
      return;
    }
    if (mode === 'settings') {
      // Do not stack the warning on top of a half-configured settings panel.
      mode = 'idle';
    }
    // The 120x120 idle window cannot contain the dialog.
    if (!menuOpen) await setMenuState(true, true);
    silentConfirm = true;
  }

  function confirmSilent() {
    silentConfirm = false;
    void enterSilent();
  }

  /** The toast is shown first and the window hides a beat later, so the user
   *  gets told how to come back instead of watching the app vanish. Resize back
   *  to the 120x120 idle box only after the toast has been readable, so the
   *  next Alt+O restores a correctly sized window. */
  async function enterSilent() {
    if (!isTauri()) {
      orbVisible = false;
      showToast('预览模式：仅热键模式需要 Tauri 运行时');
      return;
    }
    menuOpen = true;
    showToast(`已进入仅热键模式，按 ${settings.hotkeyToggle} 唤回`);
    window.setTimeout(async () => {
      await setMenuState(false);
      void api.setSilent(true).catch((e) => showToast(String(e)));
    }, 1100);
  }

  /** Record the accepted notice version + timestamp. The gate stays up until
   *  the answer is recorded; a disk write failure falls back to an in-memory
   *  acceptance so a config error cannot trap the user. */
  async function acceptLegal() {
    if (acceptingLegal) return;
    acceptingLegal = true;
    const next: Settings = {
      ...settings,
      legalAcceptedVersion: LEGAL_VERSION,
      legalAcceptedAt: new Date().toISOString()
    };
    try {
      settings = isTauri() ? await api.updateSettings(next) : next;
    } catch (e) {
      settings = next;
      showToast(`同意记录未能写入磁盘：${String(e)}`);
    } finally {
      acceptingLegal = false;
    }
    mode = 'idle';
    await setMenuState(false);
  }

  function declineLegal() {
    if (isTauri()) {
      void api.quitApp().catch(() => {});
      return;
    }
    mode = 'idle';
  }

  /** The wheel hotkey (default Alt+Q): open the board if it is closed, close
   *  it if open. When the orb is hidden (Win+D or silent run) it is restored
   *  first — otherwise the resize would happen on an invisible window. When
   *  the orb is already visible nothing steals focus from the active app. */
  async function toggleWheelHotkey() {
    if (mode === 'boot' || mode === 'legal') return;
    if (isTauri()) {
      const visible = await api.orbVisible().catch(() => true);
      if (!visible) await api.showApp().catch(() => {});
    }
    await setMenuState(!menuOpen);
  }

  async function saveSettings(next: Settings) {
    if (isTauri()) {
      try {
        // The backend validates hotkeys, re-registers them, writes the Run key
        // and persists to disk. Only adopt its answer: on failure (e.g. a chord
        // owned by another app) the panel stays open so the user can fix it.
        const saved = await api.updateSettings(next);
        settings = saved;
        pinned = saved.pinMenu;
      } catch (e) {
        showToast(`设置未保存：${String(e)}`);
        return;
      }
    } else {
      settings = next;
      pinned = next.pinMenu;
    }
    showToast('设置已保存');
    mode = 'idle';
    await setMenuState(false);
  }

  /** Browser-preview-only fixture: 20 placeholder captures so the wheel can be
   *  inspected without a Tauri runtime. `isTauri()` is true inside the packaged
   *  app, so this never touches real data. */
  function mockLibrary(n: number) {
    const cards: CaptureRecord[] = [];
    const imgs: Record<string, string> = {};
    for (let i = 0; i < n; i++) {
      const id = `mock-${i}`;
      const hue = (200 + i * 7) % 360;
      const svg =
        `<svg xmlns="http://www.w3.org/2000/svg" width="96" height="112">` +
        `<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">` +
        `<stop offset="0" stop-color="hsl(${hue} 85% 94%)"/>` +
        `<stop offset="1" stop-color="hsl(${hue} 72% 74%)"/>` +
        `</linearGradient></defs><rect width="96" height="112" fill="url(#g)" rx="6"/>` +
        `<text x="48" y="68" font-size="32" font-family="system-ui,sans-serif" ` +
        `fill="hsl(${hue} 55% 38%)" text-anchor="middle">${i + 1}</text></svg>`;
      imgs[id] = `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
      cards.push({
        id,
        path: `orbclip_mock_${i + 1}.png`,
        sidecar: '',
        width: 1280 + i * 3,
        height: 720,
        createdAt: '',
        source: 'region',
        scaleFactor: 1
      });
    }
    recent = cards;
    thumbs = imgs;
  }

  onMount(() => {
    const unlisten: Array<() => void> = [];
    let disposed = false;
    const keep = (fn: () => void) => {
      if (disposed) fn();
      else unlisten.push(fn);
    };

    if (isTauri()) {
      api.getSettings()
        .then(async (s) => {
          settings = s;
          pinned = s.pinMenu;
          if (s.legalAcceptedVersion !== LEGAL_VERSION) {
            // Size the window for the consent card before it is shown.
            mode = 'legal';
            await setMenuState(true, true);
          } else {
            mode = 'idle';
          }
        })
        .catch(() => {
          // A broken config must not trap the user behind a gate whose answer
          // could not be persisted; fall back to the previous behaviour.
          mode = 'idle';
        });
      api.getRecent().then((r) => (recent = r)).catch(() => {});
      // Restore thumbnails for captures made in previous sessions.
      api.loadThumbnails().then((list) => {
        const t: Record<string, string> = {};
        for (const item of list) {
          if (item.thumb) t[item.id] = item.thumb;
        }
        thumbs = { ...t, ...thumbs };
      }).catch(() => {});
      listen<string>('orbclip-hotkey', (event) => {
        switch (event.payload) {
          case 'capture':
            void startCapture();
            break;
          case 'toggle':
            void toggleOrb();
            break;
          case 'menu':
            void toggleWheelHotkey();
            break;
        }
      }).then(keep);
      // The tray cannot show the acknowledgement dialog itself; it asks the
      // frontend, which owns the 480x480 board and the user-facing warning.
      listen('orbclip-request-silent', () => {
        void requestSilent();
      }).then(keep);
    } else {
      mockLibrary(20);
    }
    return () => {
      disposed = true;
      for (const fn of unlisten) fn();
    };
  });
</script>

{#if mode === 'legal'}
  <LegalGate onAccept={acceptLegal} onDecline={declineLegal} />
{:else if mode === 'capturing'}
  <Annotator windowHint={windowRegion} onCancel={cancelCapture} onCommit={commitCapture} onToast={showToast} />
{:else if mode === 'settings'}
  <SettingsPanel
    {settings}
    onClose={() => {
      mode = 'idle';
      void setMenuState(false);
    }}
    onSave={saveSettings}
    onOpenDir={() => api.openCapturesDir().catch((e) => showToast(String(e)))}
  />
{:else if mode === 'idle' && (isTauri() || orbVisible)}
  <Orb
    {recent}
    {thumbs}
    {menuOpen}
    {pinned}
    {flight}
    {autoPreviewId}
    opacity={settings.orbOpacity}
    onFlightDone={() => (flight = null)}
    onOrbClick={() => {
      if (menuOpen) {
        flight = null;
        autoPreviewId = '';
        void setMenuState(false);
      } else {
        void setMenuState(true);
      }
    }}
    onQuickCapture={startCapture}
    onDragFile={handleDragFile}
    onPin={() => {
      pinned = !pinned;
      settings = { ...settings, pinMenu: pinned };
      showToast(pinned ? '轮盘已保持，可连续拖出多张' : '轮盘已取消保持');
    }}
    onSettings={() => {
      // The settings panel needs the 480x480 window (not the 120x120 idle
      // one) AND the full box clamped on-screen — its close button sits in
      // the panel's top-right corner.
      void setMenuState(true, true).then(() => (mode = 'settings'));
    }}
    onOpenDir={() => api.openCapturesDir().catch((e) => showToast(String(e)))}
    onReveal={revealFile}
    onHide={() => toggleOrb()}
    onSilent={requestSilent}
    onQuit={() => api.quitApp().catch((e) => showToast(String(e)))}
    onContextOpen={() => {
      if (!menuOpen) void setMenuState(true);
    }}
  />
{/if}

{#if silentConfirm}
  <ConfirmDialog
    title="进入仅热键模式？"
    message={`将隐藏悬浮球、托盘图标和任务栏按钮，只保留全局热键。请勿在他人不知情的情况下截取、监控或传播其隐私；按 ${settings.hotkeyToggle} 可随时唤回。`}
    ack="我了解该模式会隐藏所有界面入口，并承诺仅用于合法用途"
    confirmLabel="进入仅热键模式"
    onConfirm={confirmSilent}
    onCancel={() => (silentConfirm = false)}
  />
{/if}

{#if toast}
  <div class="toast glass-soft pill">{toast}</div>
{/if}

<style>
  .toast {
    position: fixed;
    left: 50%;
    bottom: 22px;
    transform: translateX(-50%);
    padding: 9px 18px;
    font-size: 12px;
    font-weight: 600;
    color: var(--ob-ink);
    white-space: nowrap;
    z-index: 50;
    pointer-events: none;
  }
</style>
