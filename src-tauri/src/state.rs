use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::SystemTime;

/// Screenshots kept in the wheel. The wheel itself is unbounded in rotation
/// (it wraps), so this is the *history depth*: 20 captures ≈ 20 thumbnails,
/// which is what the carousel is tuned for.
pub const MAX_RECENT: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureRecord {
    pub id: String,
    pub path: String,
    pub sidecar: String,
    pub width: u32,
    pub height: u32,
    pub created_at: String,
    /// "region" | "window" | "full"
    pub source: String,
    pub scale_factor: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
/// `default` on every field: a settings.json written by an older build must
/// keep loading after new fields are added, instead of silently resetting.
#[serde(default)]
pub struct Settings {
    pub hotkey_capture: String,
    pub hotkey_toggle: String,
    /// Two-key combo that opens / closes the wheel UI (independent of the
    /// orb's visibility toggle, which stays on `hotkey_toggle`).
    pub hotkey_menu: String,
    pub auto_clipboard: bool,
    pub capture_dir: String,
    pub orb_opacity: f64,
    /// Keep the wheel open so several files can be dragged out in a row.
    pub pin_menu: bool,
    /// Start Orbclip when the user signs in (HKCU\...\Run).
    pub auto_start: bool,
    /// An autostart launch passes `--silent`: no orb, no tray, no taskbar
    /// button. Only the global hotkeys are live, so the desktop stays clean.
    /// Off by default: a covert autostart is both a misuse risk and an
    /// antivirus/EDR false-positive magnet.
    pub start_silent: bool,
    /// Version of the in-app legal notice the user accepted; empty = never.
    pub legal_accepted_version: String,
    /// RFC3339 timestamp of that acceptance.
    pub legal_accepted_at: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey_capture: "Alt+S".into(),
            hotkey_toggle: "Alt+O".into(),
            hotkey_menu: "Alt+Q".into(),
            auto_clipboard: true,
            capture_dir: String::new(),
            orb_opacity: 0.92,
            pin_menu: false,
            auto_start: false,
            start_silent: false,
            legal_accepted_version: String::new(),
            legal_accepted_at: String::new(),
        }
    }
}

/// Rebuild the recent-file list from disk so the single-level thumbnail menu
/// is populated after a restart, not only during the current session.
fn scan_recent(dir: &Path) -> Vec<CaptureRecord> {
    let mut files: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension().and_then(|x| x.to_str()) == Some("png")
                    && p.file_name()
                        .and_then(|x| x.to_str())
                        .is_some_and(|n| n.starts_with("orbclip_"))
            })
            .collect(),
        Err(_) => return Vec::new(),
    };

    files.sort_by(|a, b| {
        let stamp = |p: &PathBuf| {
            p.metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH)
        };
        stamp(b).cmp(&stamp(a))
    });

    files
        .into_iter()
        .take(MAX_RECENT)
        .filter_map(|path| {
            let sidecar = path.with_extension("json");
            let v: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&sidecar).ok()?).ok()?;
            Some(CaptureRecord {
                id: v["id"].as_str()?.to_string(),
                path: path.to_string_lossy().into_owned(),
                sidecar: sidecar.to_string_lossy().into_owned(),
                width: v["width"].as_u64()? as u32,
                height: v["height"].as_u64()? as u32,
                created_at: v["createdAt"].as_str().unwrap_or("").to_string(),
                source: v["source"].as_str().unwrap_or("region").to_string(),
                scale_factor: v["scaleFactor"].as_f64().unwrap_or(1.0),
            })
        })
        .collect()
}

/// (window outer position, orb centre) captured at pointer-down. Dragging is
/// driven by absolute offsets from this snapshot so out-of-order IPC messages
/// cannot accumulate drift.
pub type DragOrigin = ((i32, i32), (i32, i32));

/// One monitor's pixels, frozen BEFORE the selection overlay is shown.
///
/// Why this exists: screen capture APIs return the *composited* desktop, so any
/// pixel we paint (the 30% blue selection veil, the orb, the annotation canvas)
/// would be baked into every screenshot. Measuring the veil proved it exactly —
/// dst = 0.7·src + 0.3·(126,172,234) — and on this machine the transparent
/// WebView surface could even come out as flat white. Grabbing the desktop
/// once, with our window hidden, removes both failure modes.
pub struct Frozen {
    pub image: image::RgbaImage,
    /// Monitor top-left in physical virtual-desktop coordinates.
    pub origin: (i32, i32),
}

pub struct AppState {
    pub captures_dir: PathBuf,
    /// Where `settings.json` lives (AppConfig dir).
    pub config_path: PathBuf,
    pub drag_icon: PathBuf,
    /// Physical screen-space centre of the orb. MUTABLE: the orb is draggable.
    /// A frozen centre made every later resize teleport (or delete) the ball.
    pub orb_center: Mutex<(i32, i32)>,
    /// True while the square (480x480) menu is up. Both presets anchor the
    /// orb at the window centre, so `sync_center` only needs the preset anchor.
    pub menu_active: AtomicBool,
    /// True while the full-monitor selection overlay is up. In that state the
    /// window centre is the MONITOR centre, not the orb centre, so it must
    /// never be used to recompute `orb_center`.
    pub overlay_active: AtomicBool,
    pub drag_origin: Mutex<Option<DragOrigin>>,
    pub settings: Mutex<Settings>,
    pub recent: Mutex<Vec<CaptureRecord>>,
    /// True while the app runs with NO orb, NO tray icon and NO taskbar button.
    /// The global hotkeys stay live; `Alt+O` is the way back.
    pub silent: AtomicBool,
    /// Desktop pixels grabbed before the overlay existed (see `Frozen`).
    pub frozen: Mutex<Option<Frozen>>,
}

impl AppState {
    pub fn new(
        captures_dir: PathBuf,
        config_path: PathBuf,
        drag_icon: PathBuf,
        orb_center: (i32, i32),
        mut settings: Settings,
    ) -> Self {
        settings.capture_dir = captures_dir.to_string_lossy().into_owned();
        let recent = Mutex::new(scan_recent(&captures_dir));
        Self {
            captures_dir,
            config_path,
            drag_icon,
            orb_center: Mutex::new(orb_center),
            menu_active: AtomicBool::new(false),
            overlay_active: AtomicBool::new(false),
            drag_origin: Mutex::new(None),
            settings: Mutex::new(settings),
            recent,
            silent: AtomicBool::new(false),
            frozen: Mutex::new(None),
        }
    }

    pub fn center(&self) -> (i32, i32) {
        *self.orb_center.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_center(&self, center: (i32, i32)) {
        *self.orb_center.lock().unwrap_or_else(|e| e.into_inner()) = center;
    }

    pub fn overlay(&self) -> bool {
        self.overlay_active.load(Ordering::Relaxed)
    }

    pub fn set_overlay(&self, active: bool) {
        self.overlay_active.store(active, Ordering::Relaxed);
    }

    pub fn menu(&self) -> bool {
        self.menu_active.load(Ordering::Relaxed)
    }

    pub fn set_menu(&self, active: bool) {
        self.menu_active.store(active, Ordering::Relaxed);
    }

    pub fn silent(&self) -> bool {
        self.silent.load(Ordering::Relaxed)
    }

    pub fn set_silent(&self, on: bool) {
        self.silent.store(on, Ordering::Relaxed);
    }

    /// Replace (or drop) the frozen desktop frame. Dropping it frees a few MB,
    /// so `finish_overlay` does that as soon as a capture is done or cancelled.
    pub fn set_frozen(&self, frame: Option<Frozen>) {
        let mut slot = self.frozen.lock().unwrap_or_else(|e| e.into_inner());
        *slot = frame;
    }

    /// Run `f` with the frozen frame while the lock is held, so a full-monitor
    /// RGBA buffer (8 MB at 1080p, 33 MB at 4K) is never cloned.
    pub fn with_frozen<T>(&self, f: impl FnOnce(Option<&Frozen>) -> T) -> T {
        let slot = self.frozen.lock().unwrap_or_else(|e| e.into_inner());
        f(slot.as_ref())
    }

    pub fn drag_origin(&self) -> Option<DragOrigin> {
        *self.drag_origin.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_drag_origin(&self, origin: Option<DragOrigin>) {
        *self.drag_origin.lock().unwrap_or_else(|e| e.into_inner()) = origin;
    }

    pub fn push_recent(&self, record: CaptureRecord) -> Vec<CaptureRecord> {
        let mut list = self.recent.lock().unwrap_or_else(|e| e.into_inner());
        list.insert(0, record);
        list.truncate(MAX_RECENT);
        list.clone()
    }
}
