export interface CaptureRecord {
  id: string;
  path: string;
  sidecar: string;
  width: number;
  height: number;
  createdAt: string;
  source: string;
  scaleFactor: number;
}

/** Base64 data URLs generated on the Rust side for captures from older sessions. */
export interface Thumbnail {
  id: string;
  thumb: string;
}

/** Screenshot-only settings. Keep this in sync with `state::Settings` in Rust. */
export interface Settings {
  hotkeyCapture: string;
  hotkeyToggle: string;
  /** Two-key combo that opens / closes the wheel UI. */
  hotkeyMenu: string;
  autoClipboard: boolean;
  captureDir: string;
  orbOpacity: number;
  pinMenu: boolean;
  /** Launch Orbclip when the user signs in (HKCU Run key). */
  autoStart: boolean;
  /** An autostart launch stays in hotkey-only mode: no orb, no tray, no taskbar button. */
  startSilent: boolean;
  /** Version of the in-app legal notice the user accepted; empty = never. */
  legalAcceptedVersion: string;
  /** RFC3339 timestamp of the acceptance. */
  legalAcceptedAt: string;
}

export interface GrabResult {
  pngBase64: string;
  width: number;
  height: number;
  scaleFactor: number;
}

/** Active-window bounds detected when the capture overlay opened, in
 *  overlay-relative CSS pixels; null when no usable window was found. */
export interface OverlayInfo {
  windowRegion: Region | null;
}

export type CaptureSource = 'region' | 'window';

/** A just-finished capture that is animating into the shelf. */
export interface FlightItem {
  id: string;
  /** data URL for the flying thumbnail. */
  image: string;
}

export interface Region {
  x: number;
  y: number;
  width: number;
  height: number;
}

export type Tool = 'pen' | 'rect' | 'ellipse' | 'arrow' | 'text' | 'mask';

export interface Point { x: number; y: number; }

export interface Shape {
  tool: Tool;
  color: string;
  width: number;
  from: Point;
  to: Point;
  text?: string;
  /** Freehand polyline, in physical canvas pixels. */
  points?: Point[];
}
