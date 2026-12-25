//! Orbclip - application entry point.
//!
//! ONE transparent always-on-top window, resized on demand:
//!   120x120 idle (just the orb) -> 480x480 SQUARE menu (orb dead centre;
//!   an inner right-hand half-ring of small action icons + an outer LEFT-hand
//!   WHEEL of finished screenshots) -> full monitor during region selection.
//!   Sizes are LOGICAL so the WebView always gets the exact CSS pixel count on
//!   high-DPI displays. The orb's physical screen centre is tracked in
//!   `AppState` (it follows user drags) and window origins are clamped to the
//!   monitor so no panel can ever spill off-screen.
//!
//! Screenshot-only by design: recording, OCR and translation were removed so
//! the binary, the settings panel and the mental model all stay small.

pub mod capture;
pub mod commands;
pub mod config;
pub mod dragout;
pub mod platform;
pub mod state;
pub mod window_detect;

use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Builder as ShortcutBuilder, ShortcutState};

/// Two-key global shortcuts. Chosen to avoid the usual conflicts:
///   WeChat Alt+A · QQ Ctrl+Alt+A · Windows Win+Shift+S · Snipaste F1 ·
///   DingTalk Ctrl+Shift+A · browsers Ctrl+S / Ctrl+R / Ctrl+O.
const HK_CAPTURE: &str = "Alt+S";
const HK_TOGGLE: &str = "Alt+O";
/// Opens / closes the wheel UI (480x480 board) without touching the orb's
/// visibility — that stays on Alt+O.
const HK_MENU: &str = "Alt+Q";

const TRAY_ID: &str = "orbclip-tray";

/// Place the orb near the top-right corner and remember its PHYSICAL SCREEN
/// CENTRE. Idle / square menu / full-screen overlay all derive their window
/// position from this one point, so the ball never jumps when resizing.
fn place_orb(window: &tauri::WebviewWindow) -> Result<(i32, i32), String> {
    let monitor = window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no monitor detected".to_string())?;
    let size = monitor.size();
    let pos = monitor.position();
    let scale = window.scale_factor().unwrap_or(1.0);

    // Linux (GNOME/X11) keeps normal windows fully on-screen — a 480x480 board
    // cannot hang off the right/top edge like on Windows (Mutter repositions
    // it). Keep the window permanently at board size on Linux so the orb never
    // jumps between idle / wheel / settings.
    #[cfg(target_os = "linux")]
    let (win_size, anchor, cx, cy) = {
        let _ = (size, pos);
        let wa = monitor.work_area();
        let ax = commands::MENU_ANCHOR.0 * scale;
        let ay = commands::MENU_ANCHOR.1 * scale;
        let pad = 8.0 * scale;
        (
            commands::MENU_W,
            commands::MENU_ANCHOR,
            wa.position.x + wa.size.width as i32 - (ax + pad).round() as i32,
            wa.position.y + (ay + pad).round() as i32,
        )
    };
    #[cfg(not(target_os = "linux"))]
    let (win_size, anchor, cx, cy) = {
        // Windows: only the idle ball footprint. The larger board may hang
        // off-screen beyond content, clamped by visible margins.
        let gap = (commands::IDLE_ANCHOR.0 * scale).ceil() as i32 + 16;
        (
            commands::IDLE_SIZE as f64,
            commands::IDLE_ANCHOR,
            pos.x + size.width as i32 - gap,
            pos.y + gap,
        )
    };
    window
        .set_size(tauri::Size::Logical(tauri::LogicalSize::new(
            win_size, win_size,
        )))
        .map_err(|e| e.to_string())?;
    let half_x = (anchor.0 * scale).round() as i32;
    let half_y = (anchor.1 * scale).round() as i32;
    window
        .set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
            cx - half_x,
            cy - half_y,
        )))
        .map_err(|e| e.to_string())?;
    Ok((cx, cy))
}

/// Enter / leave hotkey-only mode (the UI calls it「仅热键模式」): no orb, no
/// tray icon, no taskbar button.
///
/// Silent mode is NOT a hidden background process that nobody can reach: the
/// global hotkeys stay registered, and `Alt+O` (or starting a capture) brings
/// the whole UI back. That single recovery path is why hiding the tray icon is
/// safe in the first place.
///
/// The orb itself never owns a taskbar button (`skipTaskbar: true`): a 120x120
/// floating ball with a permanent taskbar entry is clutter, and the tray icon,
/// the right-click menu and `Alt+O` already cover every way back to it. Both
/// branches therefore pin `skip_taskbar` to true, so a round-trip through
/// silent mode can never resurrect a stale taskbar entry.
pub fn set_silent_mode(app: &tauri::AppHandle, on: bool) {
    if let Some(state) = app.try_state::<state::AppState>() {
        state.set_silent(on);
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_skip_taskbar(true);
        if on {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_always_on_top(true);
        }
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_visible(!on);
    }
    let _ = app.emit("orbclip-silent", on);
}

/// Bring the orb back from anywhere: Win+D, a lost always-on-top flag, another
/// fullscreen app, or silent mode. This is the recovery path behind the tray
/// icon, the right-click menu and `Alt+O`.
fn restore_orb(app: &tauri::AppHandle) {
    set_silent_mode(app, false);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_always_on_top(true);
        let _ = window.set_focus();
    }
}

fn toggle_orb_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(true) {
            let _ = window.hide();
        } else {
            restore_orb(app);
        }
    }
}

/// Hit radius of the orb in LOGICAL px: the ball is 56px wide (r=28) plus a
/// small margin so hover feedback and the drag grab area stay comfortable.
const ORB_HIT_RADIUS: f64 = 42.0;

/// Idle-state click-through.
///
/// The idle window is 120x120 but the ball only fills the middle ~56px, so the
/// transparent corners used to swallow clicks meant for the desktop/apps
/// underneath. `WS_EX_TRANSPARENT` (set_ignore_cursor_events) fixes that, but it
/// is one-way from the page's perspective: once the WebView ignores the mouse
/// it can no longer see the cursor come back, so the flip has to be driven from
/// Rust. A 60ms poll is enough to feel instant and costs ~0% CPU.
/// MENU and OVERLAY stay fully interactive; a hidden window keeps its state.
fn spawn_click_through(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let mut ignoring = false;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(60));
            let Some(window) = app.get_webview_window("main") else {
                continue;
            };
            let Some(state) = app.try_state::<state::AppState>() else {
                continue;
            };

            if state.menu() || state.overlay() {
                if ignoring && window.set_ignore_cursor_events(false).is_ok() {
                    ignoring = false;
                }
                continue;
            }
            if !window.is_visible().unwrap_or(true) {
                continue;
            }

            let outside = match window.cursor_position() {
                Ok(p) => {
                    let (cx, cy) = state.center();
                    // Hysteresis: entering the ball uses the tight radius, but
                    // while ignoring we require moving a bit further out before
                    // re-enabling transparency. Without it a cursor resting on
                    // the boundary toggles WS_EX_TRANSPARENT every 60ms.
                    let r = (if ignoring {
                        ORB_HIT_RADIUS + 6.0
                    } else {
                        ORB_HIT_RADIUS
                    }) * window.scale_factor().unwrap_or(1.0);
                    let dx = p.x - cx as f64;
                    let dy = p.y - cy as f64;
                    dx * dx + dy * dy > r * r
                }
                // Cannot read the cursor: stay interactive rather than
                // accidentally making the ball un-clickable.
                Err(_) => false,
            };
            if outside != ignoring && window.set_ignore_cursor_events(outside).is_ok() {
                ignoring = outside;
            }
        }
    });
}

fn open_folder(dir: &std::path::Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(dir).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(dir).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    let _ = dir;
}

fn build_tray(app: &tauri::AppHandle, captures_dir: &std::path::Path) -> Result<(), String> {
    use tauri::menu::{Menu, MenuItem};

    let item = |id: &str, label: &str| {
        MenuItem::with_id(app, id, label, true, None::<&str>).map_err(|e| e.to_string())
    };
    let show = item("orb_show", "显示悬浮球  Alt+O")?;
    let capture = item("orb_capture", "区域截屏  Alt+S")?;
    let silent = item("orb_silent", "仅热键模式（无界面）")?;
    let folder = item("orb_folder", "打开截图目录")?;
    let quit = item("orb_quit", "退出 Orbclip")?;
    let menu = Menu::with_items(app, &[&show, &capture, &silent, &folder, &quit])
        .map_err(|e| e.to_string())?;

    let dir = captures_dir.to_path_buf();
    tauri::tray::TrayIconBuilder::with_id(TRAY_ID)
        .icon(
            tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png"))
                .map_err(|e| e.to_string())?,
        )
        .tooltip("Orbclip · 截屏拖给智能体")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "orb_show" => toggle_orb_window(app),
            "orb_capture" => {
                restore_orb(app);
                let _ = app.emit("orbclip-hotkey", "capture");
            }
            // Never enter hotkey-only mode straight from the tray: the
            // frontend shows a warning + explicit acknowledgement first, so
            // the hidden-entry mode is always a deliberate, informed choice.
            "orb_silent" => {
                restore_orb(app);
                let _ = app.emit("orbclip-request-silent", ());
            }
            "orb_folder" => {
                open_folder(&dir);
            }
            "orb_quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                restore_orb(tray.app_handle());
            }
        })
        .build(app)
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(
            ShortcutBuilder::new()
                .with_shortcuts([HK_CAPTURE, HK_TOGGLE, HK_MENU])
                .expect("hardcoded shortcuts must parse")
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    // Resolve against the LIVE settings, not hardcoded chords:
                    // the user can remap hotkeys in the settings panel and the
                    // mapping must follow without a restart. `config::same`
                    // compares mods+key only (HotKey's derived PartialEq also
                    // compares the registration id, which never matches a
                    // freshly parsed chord).
                    let (action, silent) = app
                        .try_state::<state::AppState>()
                        .map(|st| {
                            let live = st
                                .settings
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .clone();
                            (config::action_for(&live, shortcut), st.silent())
                        })
                        .unwrap_or(("unknown", false));
                    // An explicit capture is a real interaction: wake the UI so
                    // the finished file has a shelf to fly into.
                    if silent && action == "capture" {
                        set_silent_mode(app, false);
                    }
                    let _ = app.emit("orbclip-hotkey", action);
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle();

            let picture_dir = handle
                .path()
                .picture_dir()
                .unwrap_or_else(|_| std::env::temp_dir());
            let captures_dir = picture_dir.join("Orbclip");
            std::fs::create_dir_all(&captures_dir).map_err(|e| e.to_string())?;

            // `drag::Image::File` needs a real path. Materialise the embedded icon
            // once so the drag preview works in both dev and installed builds.
            let app_data = handle.path().app_data_dir().map_err(|e| e.to_string())?;
            std::fs::create_dir_all(&app_data).map_err(|e| e.to_string())?;
            let drag_icon = app_data.join("orbclip-drag-icon.png");
            std::fs::write(&drag_icon, include_bytes!("../icons/icon.png"))
                .map_err(|e| e.to_string())?;

            let window = handle
                .get_webview_window("main")
                .ok_or_else(|| "main window missing".to_string())?;
            // tauri.conf keeps resizable=true because GTK freezes a
            // non-resizable window at its first (too large) size on Linux and
            // would then refuse programmatic resizes. Windows/macOS stay
            // fixed-size as before.
            #[cfg(not(target_os = "linux"))]
            let _ = window.set_resizable(false);
            let center = place_orb(&window)?;

            // Persistent settings: everything the panel exposes survives a
            // restart. A corrupt file silently falls back to defaults.
            let config_file = config::config_path(handle);
            let settings = config::load(&config_file, &captures_dir.to_string_lossy());

            // A moved binary would leave a stale Run entry pointing at a path
            // that no longer exists, so the value is re-asserted on every boot.
            config::sync_autostart(&settings);

            app.manage(state::AppState::new(
                captures_dir.clone(),
                config_file,
                drag_icon,
                center,
                settings,
            ));

            // Clicks outside the 56px ball must reach the desktop underneath.
            spawn_click_through(handle.clone());

            // Taskbar button + tray icon: if the orb is ever hidden behind a
            // fullscreen window or by Win+D, there is always a way back.
            build_tray(handle, &captures_dir)?;

            // Autostart launches carry `--silent`, which hides all three
            // surfaces (window, tray, taskbar). Only the hotkeys stay live.
            if config::wants_silent_start() {
                set_silent_mode(handle, true);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_recent,
            commands::get_settings,
            commands::update_settings,
            commands::set_menu,
            commands::load_thumbnails,
            commands::load_full_image,
            commands::prepare_overlay,
            commands::finish_overlay,
            commands::begin_orb_drag,
            commands::move_orb,
            commands::end_orb_drag,
            commands::focus_window,
            commands::grab_region,
            commands::commit_capture,
            commands::start_drag_file,
            commands::reveal_capture,
            commands::open_captures_dir,
            commands::hide_app,
            commands::show_app,
            commands::toggle_orb,
            commands::orb_visible,
            commands::set_silent,
            commands::quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Orbclip");
}
