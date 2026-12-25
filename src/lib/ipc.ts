import { invoke } from '@tauri-apps/api/core';
import type { CaptureRecord, GrabResult, OverlayInfo, Region, Settings, Thumbnail } from './types';

/** True when running inside the Tauri shell (plain browser = UI preview mode). */
export const isTauri = (): boolean =>
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

const call = async <T>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
  if (!isTauri()) throw new Error('Tauri runtime unavailable');
  return invoke<T>(cmd, args);
};

export const api = {
  getRecent: () => call<CaptureRecord[]>('get_recent'),
  getSettings: () => call<Settings>('get_settings'),
  updateSettings: (settings: Settings) =>
    call<Settings>('update_settings', { settings }),
  /** Idle 120x120 <-> square menu 480x480 (orb centred in both). `panel`
   *  marks the settings view, which clamps the FULL box on-screen. */
  setMenu: (active: boolean, panel = false) =>
    call<void>('set_menu', { active, panel }),
  /** Manual window dragging: absolute offsets from the pointer-down snapshot. */
  beginOrbDrag: () => call<void>('begin_orb_drag'),
  moveOrb: (dx: number, dy: number) => call<void>('move_orb', { dx, dy }),
  endOrbDrag: () => call<void>('end_orb_drag'),
  /** Re-assert OS keyboard focus so the annotation text input / IME works. */
  focusWindow: () => call<void>('focus_window'),
  /** Rebuild thumbnails for captures saved in previous sessions. */
  loadThumbnails: () => call<Thumbnail[]>('load_thumbnails'),
  /** Full-resolution data URL for the click-to-zoom HD preview (one image,
   *  loaded on demand — never preloaded for the whole shelf). */
  loadFullImage: (path: string) => call<string>('load_full_image', { path }),
  prepareOverlay: (active: boolean) => call<OverlayInfo>('prepare_overlay', { active }),
  /** Collapse the selection overlay and re-open the finished-file shelf. */
  finishOverlay: (menu: boolean) => call<void>('finish_overlay', { menu }),
  grabRegion: (region: Region) => call<GrabResult>('grab_region', { region }),
  commitCapture: (
    pngBase64: string,
    width: number,
    height: number,
    source: string,
    scaleFactor: number
  ) =>
    call<CaptureRecord>('commit_capture', {
      pngBase64,
      width,
      height,
      source,
      scaleFactor
    }),
  startDragFile: (path: string) => call<void>('start_drag_file', { path }),
  /** Open the file manager with ONE capture selected. */
  revealCapture: (path: string) => call<void>('reveal_capture', { path }),
  openCapturesDir: () => call<void>('open_captures_dir'),
  hideApp: () => call<void>('hide_app'),
  showApp: () => call<void>('show_app'),
  /** Rust is the single source of truth for real window visibility. */
  toggleOrb: () => call<boolean>('toggle_orb'),
  orbVisible: () => call<boolean>('orb_visible'),
  /** Silent run: hides orb + tray + taskbar button, keeps hotkeys alive. */
  setSilent: (on: boolean) => call<boolean>('set_silent', { on }),
  quitApp: () => call<void>('quit_app')
};
