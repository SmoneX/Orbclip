//! Tauri IPC commands. Keep this layer thin: no drawing, no platform specifics.

use crate::capture::{self, GrabResult};
use crate::state::{AppState, CaptureRecord, DragOrigin, Settings};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use image::{ImageEncoder, RgbaImage};
use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, LogicalSize, PhysicalPosition, PhysicalSize, Position, Size, State, WebviewWindow,
};

/// Idle: a small square that only contains the ball.
pub const IDLE_SIZE: u32 = 120;
/// P0.4 SQUARE board: the orb sits at the exact CENTRE of both presets, so
/// idle 120x120 and menu 480x480 share ONE coordinate system. Two concentric
/// arcs grow out of that centre: an inner half-ring of small action icons on
/// the right, and the outer fan of finished-file thumbnails on the left.
/// Sizes are LOGICAL (CSS) pixels so 125% / 150% displays get the same layout.
pub const MENU_W: f64 = 480.0;
pub const MENU_H: f64 = 480.0;
/// Logical position of the orb centre INSIDE the menu window.
/// Must stay in sync with `CX` / `CY` in `src/lib/Orb.svelte`.
pub const MENU_ANCHOR: (f64, f64) = (240.0, 240.0);
pub const IDLE_ANCHOR: (f64, f64) = (IDLE_SIZE as f64 / 2.0, IDLE_SIZE as f64 / 2.0);

fn anchor_for(state: &AppState) -> (f64, f64) {
    if state.menu() {
        MENU_ANCHOR
    } else {
        IDLE_ANCHOR
    }
}

/// Which UI view is up. Decides how close the orb centre may sit to the
/// monitor edges — the board is a 480px SQUARE, but its visible content is an
/// ARC (the fan reaches ~150px to the LEFT of the ball, the action ring only
/// ~80px to the RIGHT), so clamping the whole box was what permanently kept
/// the workspace away from the right screen edge.
#[derive(Clone, Copy, PartialEq)]
pub enum View {
    /// 120x120 ball box.
    Idle,
    /// 480x480 wheel board, no panel on top.
    Menu,
    /// 480x480 board with the settings panel (412x458, centred): its close
    /// button sits in the panel's top-RIGHT corner, so the FULL box must stay
    /// on-screen while settings are open.
    Settings,
}

/// Margins (LOGICAL px) between the orb centre and each work-area edge:
/// (left, top, right, bottom).
fn center_margins(view: View) -> (f64, f64, f64, f64) {
    #[cfg(target_os = "linux")]
    {
        let _ = view;
        // GNOME/Mutter keeps normal windows fully on-screen and the window is
        // permanently 480x480 on Linux, so always reserve the whole board.
        (
            MENU_ANCHOR.0 + 8.0,
            MENU_ANCHOR.1 + 8.0,
            MENU_W - MENU_ANCHOR.0 + 8.0,
            MENU_H - MENU_ANCHOR.1 + 8.0,
        )
    }
    #[cfg(not(target_os = "linux"))]
    match view {
        // Keep the 120x120 ball box on-screen, 8px breathing room.
        View::Idle => (
            IDLE_ANCHOR.0 + 8.0,
            IDLE_ANCHOR.1 + 8.0,
            IDLE_ANCHOR.0 + 8.0,
            IDLE_ANCHOR.1 + 8.0,
        ),
        // Wheel content extents incl. hover pop and the drag badge:
        // fan front card ~150px left, topmost card ~140px up, bottom card +
        // badge ~130px down, action ring ~80px right.
        View::Menu => (155.0, 145.0, 82.0, 135.0),
        // Half the square box: identical to the old whole-window clamp.
        View::Settings => (
            MENU_ANCHOR.0 + 8.0,
            MENU_ANCHOR.1 + 8.0,
            MENU_W - MENU_ANCHOR.0 + 8.0,
            MENU_H - MENU_ANCHOR.1 + 8.0,
        ),
    }
}

/// Clamp the orb's PHYSICAL screen centre so the view's visible content stays
/// inside the monitor work area. The WINDOW may hang off-screen beyond the
/// content — that is exactly what lets the ball rest against the right edge
/// while the (left-reaching) fan still opens fully on-screen.
fn clamp_center(window: &WebviewWindow, center: (i32, i32), view: View, scale: f64) -> (i32, i32) {
    if let Ok(Some(monitor)) = window.current_monitor() {
        let (ml, mt, mr, mb) = center_margins(view);
        #[cfg(target_os = "linux")]
        let (mp, ms) = {
            let wa = monitor.work_area();
            (wa.position, wa.size)
        };
        #[cfg(not(target_os = "linux"))]
        let (mp, ms) = (*monitor.position(), *monitor.size());
        let min_x = mp.x + (ml * scale).round() as i32;
        let min_y = mp.y + (mt * scale).round() as i32;
        let max_x = mp.x + ms.width as i32 - (mr * scale).round() as i32;
        let max_y = mp.y + ms.height as i32 - (mb * scale).round() as i32;
        let cx = if max_x >= min_x {
            center.0.clamp(min_x, max_x)
        } else {
            min_x
        };
        let cy = if max_y >= min_y {
            center.1.clamp(min_y, max_y)
        } else {
            min_y
        };
        (cx, cy)
    } else {
        center
    }
}

/// Resize in LOGICAL pixels and place the window so that the orb's physical
/// screen centre stays put (clamped for the view's visible content).
///
/// The clamped centre is deliberately NOT written back to `AppState`: the
/// stored centre is the USER's orb position. A window shift forced by an edge
/// clamp (e.g. settings' full box) is temporary — collapsing back to idle
/// puts the ball exactly where the user left it, instead of dragging it away
/// from the screen edge forever (the old "workspace can't reach the right
/// side" drift).
fn apply_window_preset(
    window: &WebviewWindow,
    center: (i32, i32),
    w: f64,
    h: f64,
    anchor: (f64, f64),
    view: View,
) -> Result<(), String> {
    window
        .set_size(Size::Logical(LogicalSize::new(w, h)))
        .map_err(|e| e.to_string())?;
    let scale = window.scale_factor().unwrap_or(1.0);
    let c = clamp_center(window, center, view, scale);
    let ax = (anchor.0 * scale).round() as i32;
    let ay = (anchor.1 * scale).round() as i32;
    window
        .set_position(Position::Physical(PhysicalPosition::new(
            c.0 - ax,
            c.1 - ay,
        )))
        .map_err(|e| e.to_string())?;
    // Other topmost windows (and Win+D) can silently drop this flag.
    let _ = window.set_always_on_top(true);
    Ok(())
}

fn preset_for(state: &AppState, menu: bool) -> (View, f64, f64, (f64, f64)) {
    #[cfg(target_os = "linux")]
    {
        // Linux always uses the 480x480 board window (idle / menu / settings),
        // so the orb's screen position never changes between states.
        state.set_menu(menu);
        (
            if menu { View::Menu } else { View::Idle },
            MENU_W,
            MENU_H,
            MENU_ANCHOR,
        )
    }
    #[cfg(not(target_os = "linux"))]
    {
        if menu {
            state.set_menu(true);
            (View::Menu, MENU_W, MENU_H, MENU_ANCHOR)
        } else {
            state.set_menu(false);
            (View::Idle, IDLE_SIZE as f64, IDLE_SIZE as f64, IDLE_ANCHOR)
        }
    }
}

/// Base64 data URLs for captures saved in earlier sessions.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Thumbnail {
    pub id: String,
    pub thumb: String,
}

fn png_data_url(img: &RgbaImage) -> Result<String, String> {
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| e.to_string())?;
    Ok(format!("data:image/png;base64,{}", B64.encode(&out)))
}

/// Logical (CSS) pixels relative to the overlay window client area.
#[derive(Debug, Deserialize, Serialize)]
pub struct Region {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// What the overlay needs to know when it opens: the active window frame
/// detected before our orb was hidden, converted to overlay CSS pixels.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayInfo {
    pub window_region: Option<Region>,
}

/// Convert physical virtual-desktop window bounds into CSS pixels relative to
/// the overlay window. Clamped to the frozen monitor; None when too little of
/// the window is visible on it.
fn overlay_region_from_bounds(
    bounds: crate::window_detect::WindowBounds,
    origin: (i32, i32),
    size: (u32, u32),
    scale: f64,
) -> Option<Region> {
    let mx0 = origin.0 as i64;
    let my0 = origin.1 as i64;
    let mx1 = mx0 + size.0 as i64;
    let my1 = my0 + size.1 as i64;
    let bx0 = bounds.x as i64;
    let by0 = bounds.y as i64;
    let bx1 = bx0 + bounds.width as i64;
    let by1 = by0 + bounds.height as i64;
    let ix0 = bx0.max(mx0);
    let iy0 = by0.max(my0);
    let ix1 = bx1.min(mx1);
    let iy1 = by1.min(my1);
    if ix1 - ix0 < 40 || iy1 - iy0 < 40 {
        return None;
    }
    let s = if scale > 0.0 { scale } else { 1.0 };
    Some(Region {
        x: (ix0 - mx0) as f64 / s,
        y: (iy0 - my0) as f64 / s,
        width: (ix1 - ix0) as f64 / s,
        height: (iy1 - iy0) as f64 / s,
    })
}

#[tauri::command]
pub fn get_recent(state: State<'_, AppState>) -> Vec<CaptureRecord> {
    state
        .recent
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state
        .settings
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    crate::config::validate_hotkeys(&settings)?;
    if !(0.3..=1.0).contains(&settings.orb_opacity) {
        return Err("悬浮球不透明度必须在 30%–100% 之间".into());
    }
    let old = state
        .settings
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let hotkeys_changed = old.hotkey_capture != settings.hotkey_capture
        || old.hotkey_toggle != settings.hotkey_toggle;
    let autostart_changed = old.auto_start != settings.auto_start
        || (settings.auto_start && old.start_silent != settings.start_silent);

    // Register FIRST: a chord already owned by another app must abort the save
    // and leave both the live state and the file untouched.
    if hotkeys_changed {
        crate::config::apply_hotkeys(&app, &settings)?;
    }
    if autostart_changed {
        crate::config::apply_autostart(settings.auto_start, settings.start_silent)?;
    }
    if let Err(e) = crate::config::persist(&state.config_path, &settings) {
        if hotkeys_changed {
            let _ = crate::config::apply_hotkeys(&app, &old);
        }
        if autostart_changed {
            let _ = crate::config::apply_autostart(old.auto_start, old.start_silent);
        }
        return Err(e);
    }
    *state.settings.lock().unwrap_or_else(|e| e.into_inner()) = settings.clone();
    Ok(settings)
}

/// Idle <-> portrait menu. Called BEFORE the frontend switches layout so the
/// orb keeps the exact same physical screen position. `panel` marks the
/// settings view, whose full 480px box must stay on-screen (the panel's
/// close button is in its top-right corner).
#[tauri::command]
pub fn set_menu(
    window: WebviewWindow,
    state: State<'_, AppState>,
    active: bool,
    panel: Option<bool>,
) -> Result<(), String> {
    let center = state.center();
    #[cfg(target_os = "linux")]
    let (view, w, h, anchor) = {
        state.set_menu(active);
        let v = if active && panel.unwrap_or(false) {
            View::Settings
        } else if active {
            View::Menu
        } else {
            View::Idle
        };
        (v, MENU_W, MENU_H, MENU_ANCHOR)
    };
    #[cfg(not(target_os = "linux"))]
    let (view, w, h, anchor) = if active {
        state.set_menu(true);
        let v = if panel.unwrap_or(false) {
            View::Settings
        } else {
            View::Menu
        };
        (v, MENU_W, MENU_H, MENU_ANCHOR)
    } else {
        state.set_menu(false);
        (View::Idle, IDLE_SIZE as f64, IDLE_SIZE as f64, IDLE_ANCHOR)
    };
    apply_window_preset(&window, center, w, h, anchor, view)
}

/// Decode every recent PNG once and hand the WebView ready-to-use data URLs.
/// This avoids the asset protocol / filesystem scope configuration entirely.
///
/// Async + `spawn_blocking`: decoding up to 20 full-resolution PNGs is tens to
/// hundreds of milliseconds of pure CPU. As a sync command it would run on the
/// main thread and stall the event loop (window dragging, tray, hotkeys) for
/// that whole time every time the wheel opens.
#[tauri::command]
pub async fn load_thumbnails(state: State<'_, AppState>) -> Result<Vec<Thumbnail>, String> {
    let records = state
        .recent
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        records
            .iter()
            .filter_map(|r| {
                let bytes = std::fs::read(&r.path).ok()?;
                let img = image::load_from_memory(&bytes).ok()?;
                // 256px, not 96px: the hovered card pops to ~84x99 CSS px and
                // a 96px thumb reads as an unrecognisable blur there.
                let thumb = img.thumbnail(256, 256).to_rgba8();
                Some(Thumbnail {
                    id: r.id.clone(),
                    thumb: png_data_url(&thumb).unwrap_or_default(),
                })
            })
            .collect()
    })
    .await
    .map_err(|e| format!("thumbnail decode failed: {e}"))
}

/// Full-resolution image for the click-to-zoom HD preview. Loaded ON DEMAND
/// (one image per zoom, never cached here): a 4K full-screen shot decodes to
/// tens of MB, so preloading 20 of them would defeat the memory budget the
/// small thumbnails were designed around. Max edge 2048 bounds extreme
/// captures; ordinary region shots pass through 1:1 with full detail.
#[tauri::command]
pub async fn load_full_image(state: State<'_, AppState>, path: String) -> Result<String, String> {
    let file = std::path::PathBuf::from(&path);
    let target = file
        .canonicalize()
        .map_err(|_| format!("截图不存在：{path}"))?;
    let dir = state
        .captures_dir
        .canonicalize()
        .unwrap_or_else(|_| state.captures_dir.clone());
    if !target.starts_with(&dir) {
        return Err("该文件不在截图目录内".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let img = image::open(&target).map_err(|e| format!("图片解码失败：{e}"))?;
        let img = if img.width().max(img.height()) > 2048 {
            img.thumbnail(2048, 2048)
        } else {
            img
        };
        let rgba = img.to_rgba8();
        png_data_url(&rgba)
    })
    .await
    .map_err(|e| format!("图片加载失败：{e}"))?
}

/// Linux: leave fullscreen and restore the 480x480 board asynchronously.
/// GTK restores the pre-fullscreen geometry when unfullscreening, which would
/// otherwise overwrite a position requested in the same instant. Hide first to
/// avoid showing the wrong spot, then re-apply the board preset and show again.
#[cfg(target_os = "linux")]
fn restore_board_after_fullscreen(
    window: WebviewWindow,
    center: (i32, i32),
    w: f64,
    h: f64,
    anchor: (f64, f64),
    view: View,
) {
    let _ = window.set_fullscreen(false);
    let _ = window.hide();
    std::thread::spawn(move || {
        // GTK/WM restore the pre-fullscreen geometry asynchronously — often
        // as a maximized window, because the overlay had been sized to the
        // monitor. Keep forcing the board preset until the WM settles.
        for i in 0..15 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let fs = window.is_fullscreen().unwrap_or(false);
            let mz = window.is_maximized().unwrap_or(false);
            if fs {
                let _ = window.set_fullscreen(false);
            }
            if mz {
                let _ = window.unmaximize();
            }
            let _ = apply_window_preset(&window, center, w, h, anchor, view);
            if !fs && !mz && i >= 2 {
                break;
            }
        }
        let _ = window.show();
        std::thread::sleep(std::time::Duration::from_millis(80));
        let _ = window.unmaximize();
        let _ = apply_window_preset(&window, center, w, h, anchor, view);
        std::thread::sleep(std::time::Duration::from_millis(120));
        let _ = window.unmaximize();
        let _ = apply_window_preset(&window, center, w, h, anchor, view);
        let _ = window.set_always_on_top(true);
    });
}

/// Grow the transparent window to the full monitor while selecting, then restore
/// the orb footprint. The frontend switches layout on the same flag.
#[tauri::command]
pub fn prepare_overlay(
    window: WebviewWindow,
    state: State<'_, AppState>,
    active: bool,
) -> Result<OverlayInfo, String> {
    if active {
        // The stored centre IS the orb's position (single source of truth —
        // presets never drift it), so just freeze it before going full screen.
        // Detect the user's active window BEFORE hiding our own window: the
        // gesture that started capture may have left the orb focused, and
        // hiding changes which window the OS reports as foreground.
        let monitor_info = window.current_monitor().ok().flatten().map(|m| {
            let p = m.position();
            let s = m.size();
            (p.x, p.y, s.width, s.height, m.scale_factor())
        });
        let detected = monitor_info
            .and_then(|(x, y, w, h, _)| crate::window_detect::active_window_bounds((x, y, w, h)));
        state.set_overlay(true);
        // Paint nothing of our own into the pixels we are about to capture:
        // hide the orb, let DWM drop it from the composition, grab the desktop,
        // THEN become the full-screen overlay. Without this step xcap returns
        // the composited screen, so the 30% blue selection veil ended up baked
        // into every screenshot (verified: dst = 0.7·src + 0.3·(126,172,234)).
        state.set_frozen(None);
        let _ = window.hide();
        std::thread::sleep(std::time::Duration::from_millis(90));
        match crate::capture::freeze_monitor(&window) {
            Ok(frame) => state.set_frozen(Some(frame)),
            Err(_) => state.set_frozen(None), // fall back to a live grab
        }
        // Overlay geometry MUST come from the frame we just froze, not from
        // `window.current_monitor()`: for a window straddling a monitor
        // boundary the two can disagree, and then the overlay would cover a
        // different monitor than the pixels we froze — the crop would silently
        // return the WRONG screen's content. The frozen image's dimensions and
        // origin are the exact monitor the capture came from.
        let (size, position) = match state.with_frozen(|f| {
            f.map(|fr| {
                (
                    PhysicalSize::new(fr.image.width(), fr.image.height()),
                    PhysicalPosition::new(fr.origin.0, fr.origin.1),
                )
            })
        }) {
            Some(pair) => pair,
            None => {
                // Freeze failed: fall back to the window's monitor and a
                // live grab, exactly like the pre-freeze builds did.
                let monitor = window
                    .current_monitor()
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "no monitor detected".to_string())?;
                (*monitor.size(), *monitor.position())
            }
        };
        window
            .set_size(Size::Physical(PhysicalSize::new(size.width, size.height)))
            .map_err(|e| e.to_string())?;
        window
            .set_position(Position::Physical(PhysicalPosition::new(
                position.x, position.y,
            )))
            .map_err(|e| e.to_string())?;
        let _ = window.set_always_on_top(true);
        // The idle click-through thread may have left WS_EX_TRANSPARENT on;
        // the full-screen selection must receive the mouse immediately.
        let _ = window.set_ignore_cursor_events(false);
        let _ = window.show();
        // Linux/GNOME constrains normal windows to the work area (the overlay
        // would miss the top bar / dock and lose focus). Fullscreen covers the
        // entire monitor and receives keyboard focus — request it AFTER show,
        // GTK ignores fullscreen on an unmapped window.
        #[cfg(target_os = "linux")]
        let _ = window.set_fullscreen(true);
        let _ = window.set_focus();
        #[cfg(target_os = "linux")]
        {
            focus_webkit(&window);
            force_focus_overlay(&window);
        }
        // Use the frozen monitor's DPI: right after set_position the WebView's
        // own scale factor may still reflect the previous monitor for a frame.
        let scale = monitor_info
            .map(|m| m.4)
            .unwrap_or_else(|| window.scale_factor().unwrap_or(1.0));
        let window_region = detected.and_then(|b| {
            overlay_region_from_bounds(
                b,
                (position.x, position.y),
                (size.width, size.height),
                scale,
            )
        });
        Ok(OverlayInfo { window_region })
    } else {
        state.set_overlay(false);
        state.set_frozen(None);
        let center = state.center();
        let (view, w, h, anchor) = preset_for(&state, false);
        #[cfg(target_os = "linux")]
        restore_board_after_fullscreen(window, center, w, h, anchor, view);
        #[cfg(not(target_os = "linux"))]
        apply_window_preset(&window, center, w, h, anchor, view)?;
        Ok(OverlayInfo {
            window_region: None,
        })
    }
}

/// Collapse the full-monitor selection overlay back to the orb, restoring the
/// remembered (possibly user-dragged) centre in ONE resize. `menu = true`
/// keeps the finished-file shelf open after a capture.
#[tauri::command]
pub fn finish_overlay(
    window: WebviewWindow,
    state: State<'_, AppState>,
    menu: bool,
) -> Result<(), String> {
    state.set_overlay(false);
    // Release the frozen full-monitor buffer (8 MB at 1080p / 33 MB at 4K).
    state.set_frozen(None);
    let center = state.center();
    // Keep `menu_active` in sync: the frontend sets menuOpen directly here,
    // without going through set_menu.
    let (view, w, h, anchor) = preset_for(&state, menu);
    #[cfg(target_os = "linux")]
    {
        restore_board_after_fullscreen(window, center, w, h, anchor, view);
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    apply_window_preset(&window, center, w, h, anchor, view)
}

/// --- Manual orb dragging -------------------------------------------------
/// `data-tauri-drag-region` used Windows' modal SC_MOVE loop, which paints a
/// black drag outline around transparent borderless windows. Moving the window
/// with set_position avoids that entirely. All three commands are idempotent
/// w.r.t. absolute offsets, so out-of-order pointermove IPCs cannot drift.
#[tauri::command]
pub fn begin_orb_drag(window: WebviewWindow, state: State<'_, AppState>) -> Result<(), String> {
    // Derive the window origin from the STORED centre, not from
    // `outer_position()`: an edge clamp may have shifted the window for the
    // current view (temporary, centre untouched), and starting the drag from
    // the shifted origin would make the ball jump on the first pointermove.
    let scale = window.scale_factor().unwrap_or(1.0);
    let (ax, ay) = anchor_for(state.inner());
    let center = state.center();
    let origin = (
        center.0 - (ax * scale).round() as i32,
        center.1 - (ay * scale).round() as i32,
    );
    state.set_drag_origin(Some((origin, center)));
    Ok(())
}

#[tauri::command]
pub fn move_orb(
    window: WebviewWindow,
    state: State<'_, AppState>,
    dx: f64,
    dy: f64,
) -> Result<(), String> {
    let origin: DragOrigin = match state.drag_origin() {
        Some(o) => o,
        None => {
            // Late arrival / missed pointer-down: snapshot lazily, derived
            // from the stored centre (see begin_orb_drag).
            let scale = window.scale_factor().unwrap_or(1.0);
            let (ax, ay) = anchor_for(state.inner());
            let center = state.center();
            let o = (
                (
                    center.0 - (ax * scale).round() as i32,
                    center.1 - (ay * scale).round() as i32,
                ),
                center,
            );
            state.set_drag_origin(Some(o));
            o
        }
    };
    let ((ox, oy), (_cx, _cy)) = origin;
    let scale = window.scale_factor().unwrap_or(1.0);
    let px = (dx * scale).round() as i32;
    let py = (dy * scale).round() as i32;
    let (ax, ay) = anchor_for(state.inner());
    // Clamp the ORB CENTRE (not the window box) so the ball can rest right
    // against the screen edge; the (larger) window is allowed to hang off.
    let center = clamp_center(
        &window,
        (
            ox + px + (ax * scale).round() as i32,
            oy + py + (ay * scale).round() as i32,
        ),
        View::Idle,
        scale,
    );
    window
        .set_position(Position::Physical(PhysicalPosition::new(
            center.0 - (ax * scale).round() as i32,
            center.1 - (ay * scale).round() as i32,
        )))
        .map_err(|e| e.to_string())?;
    state.set_center(center);
    Ok(())
}

#[tauri::command]
pub fn end_orb_drag(state: State<'_, AppState>) -> Result<(), String> {
    state.set_drag_origin(None);
    Ok(())
}

/// Linux/GTK: focusing the top-level window is not enough — WebKitWebView must
/// own GTK keyboard focus or Enter/Esc never reach the page. Called on the
/// main thread straight after focus_window / overlay show.
#[cfg(target_os = "linux")]
fn focus_webkit(window: &WebviewWindow) {
    use gtk::prelude::*;
    fn walk(widget: &gtk::Widget) -> bool {
        if widget.type_().name() == "WebKitWebView" {
            widget.grab_focus();
            return true;
        }
        match widget.downcast_ref::<gtk::Container>() {
            Some(container) => container.children().into_iter().any(|c| walk(&c)),
            None => false,
        }
    }
    if let Ok(win) = window.gtk_window() {
        if let Some(root) = win.child() {
            walk(&root);
        }
    }
}

#[cfg(target_os = "linux")]
fn force_focus_overlay(window: &WebviewWindow) {
    use gtk::prelude::*;
    use xcb::{x, Connection, XidNew};
    if let Ok(gw) = window.gtk_window() {
        if let Some(gdk_win) = gw.window() {
            if let Ok(x11_win) = gdk_win.downcast::<gdkx11::X11Window>() {
                let xid = x11_win.xid() as u32;
                if let Ok((conn, _)) = Connection::connect(None) {
                    let _ = conn.send_request(&x::SetInputFocus {
                        revert_to: x::InputFocus::PointerRoot,
                        focus: x::Window::new(xid),
                        time: x::CURRENT_TIME,
                    });
                    let _ = conn.flush();
                }
            }
        }
    }
}

/// A transparent always-on-top window can lose OS keyboard focus. Re-assert it
/// when the annotation editor (and its text input) needs real keystrokes/IME.
#[tauri::command]
pub fn focus_window(window: WebviewWindow) -> Result<(), String> {
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    {
        focus_webkit(&window);
        force_focus_overlay(&window);
    }
    Ok(())
}

/// Grab a region WITHOUT saving it. The returned PNG is the annotation base
/// layer, cut from the frame that was frozen before the overlay appeared.
#[tauri::command]
pub fn grab_region(
    window: WebviewWindow,
    state: State<'_, AppState>,
    region: Region,
) -> Result<GrabResult, String> {
    state.with_frozen(|frozen| {
        capture::grab_region(
            &window,
            frozen,
            region.x,
            region.y,
            region.width,
            region.height,
        )
    })
}

/// Confirm: write PNG + sidecar, copy the bitmap to the clipboard, add to recents.
#[tauri::command]
pub fn commit_capture(
    state: State<'_, AppState>,
    png_base64: String,
    width: u32,
    height: u32,
    source: String,
    scale_factor: f64,
) -> Result<CaptureRecord, String> {
    let png = capture::decode_png_b64(&png_base64)?;
    let auto_clipboard = state
        .settings
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .auto_clipboard;
    if auto_clipboard {
        if let Err(e) = capture::write_clipboard_png(&png) {
            // A clipboard lock held by another app must not lose the capture.
            eprintln!("[orbclip] clipboard unavailable: {e}");
        }
    }
    let record =
        capture::persist_capture(state.inner(), &png, width, height, &source, scale_factor)?;
    state.push_recent(record.clone());
    Ok(record)
}

/// Start a REAL OS-level drag so the file lands in an agent chat / Explorer / etc.
///
/// Like `reveal_capture`, the path is canonicalised and containment-checked
/// first: a malformed IPC argument must never turn the app into a generic
/// "drag any file on this PC out to someone" tool — only captures may leave.
#[tauri::command]
pub fn start_drag_file(
    window: WebviewWindow,
    state: State<'_, AppState>,
    path: String,
) -> Result<(), String> {
    let file = std::path::PathBuf::from(&path);
    if !file.exists() {
        return Err(format!("capture not found: {}", file.display()));
    }
    let target = file
        .canonicalize()
        .map_err(|_| format!("capture not found: {path}"))?;
    let dir = state
        .captures_dir
        .canonicalize()
        .unwrap_or_else(|_| state.captures_dir.clone());
    if !target.starts_with(&dir) {
        return Err("只能拖出截图目录内的文件".into());
    }
    // Drag with the ORIGINAL path: the `\\?\` verbatim prefix that
    // canonicalize adds is valid but some drop targets dislike it.
    crate::dragout::drag_file_out(&window, file, state.drag_icon.clone())
}

/// Open the file manager with ONE capture selected (right-click on a thumbnail).
///
/// The path is canonicalised and checked against the capture folder first, so a
/// malformed IPC argument can never make the shell open an arbitrary location.
#[tauri::command]
pub fn reveal_capture(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let file = std::path::PathBuf::from(&path);
    let target = file
        .canonicalize()
        .map_err(|_| format!("截图不存在：{path}"))?;
    let dir = state
        .captures_dir
        .canonicalize()
        .unwrap_or_else(|_| state.captures_dir.clone());
    if !target.starts_with(&dir) {
        return Err("该文件不在截图目录内".into());
    }
    #[cfg(target_os = "windows")]
    reveal_in_shell(&file)?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("open")
        .args(["-R", &file.to_string_lossy()])
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    {
        let parent = file.parent().unwrap_or(std::path::Path::new("."));
        std::process::Command::new("xdg-open")
            .arg(parent)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Windows: open the containing folder with the file highlighted.
///
/// `explorer /select,…` cannot be used here — explorer parses its own raw
/// command line and does not honour the `\"` escaping that CreateProcess adds,
/// so the switch degraded to "just open the default folder". The Shell API has
/// no such ambiguity and reports a real HRESULT.
#[cfg(target_os = "windows")]
fn reveal_in_shell(file: &std::path::Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED,
    };
    use windows_sys::Win32::UI::Shell::{ILCreateFromPathW, ILFree, SHOpenFolderAndSelectItems};

    let wide: Vec<u16> = file
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        // A failed CoInitializeEx (RPC_E_CHANGED_MODE when the thread already
        // lives in another apartment) still leaves the shell API usable, so the
        // result is only used to decide whether CoUninitialize is needed.
        let hr_init = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let pidl = ILCreateFromPathW(wide.as_ptr());
        if pidl.is_null() {
            if hr_init >= 0 {
                CoUninitialize();
            }
            return Err("无法定位该截图文件".into());
        }
        let hr = SHOpenFolderAndSelectItems(pidl, 0, std::ptr::null(), 0);
        ILFree(pidl);
        if hr_init >= 0 {
            CoUninitialize();
        }
        if hr < 0 {
            return Err(format!("打开文件位置失败 (0x{hr:08X})"));
        }
    }
    Ok(())
}

#[tauri::command]
pub fn open_captures_dir(state: State<'_, AppState>) -> Result<(), String> {
    let dir = state.captures_dir.clone();
    #[cfg(target_os = "windows")]
    std::process::Command::new("explorer")
        .arg(&dir)
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("open")
        .arg(&dir)
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    std::process::Command::new("xdg-open")
        .arg(&dir)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn hide_app(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn show_app(
    app: AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<(), String> {
    if state.silent() {
        crate::set_silent_mode(&app, false);
        return Ok(());
    }
    window.show().map_err(|e| e.to_string())?;
    let _ = window.set_always_on_top(true);
    let _ = window.set_focus();
    Ok(())
}

/// Single source of truth for visibility. The frontend used to keep its own
/// boolean, which drifted whenever Windows hid the topmost window (Win+D,
/// fullscreen apps, lock screen) and made Alt+O appear to "lose" the orb.
///
/// In SILENT mode this is also the recovery path: there is no tray icon and no
/// taskbar button, so `Alt+O` must bring all three surfaces back, not just the
/// window.
#[tauri::command]
pub fn toggle_orb(
    app: AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<bool, String> {
    if state.silent() {
        crate::set_silent_mode(&app, false);
        return Ok(true);
    }
    let visible = window.is_visible().unwrap_or(true);
    if visible {
        window.hide().map_err(|e| e.to_string())?;
    } else {
        window.show().map_err(|e| e.to_string())?;
        let _ = window.set_always_on_top(true);
        let _ = window.set_focus();
    }
    Ok(!visible)
}

#[tauri::command]
pub fn orb_visible(window: WebviewWindow) -> bool {
    window.is_visible().unwrap_or(true)
}

#[tauri::command]
pub fn quit_app(app: AppHandle) -> Result<(), String> {
    app.exit(0);
    Ok(())
}

/// Enter / leave silent run from the frontend (context menu, settings panel).
/// Delegates to the one implementation in `lib.rs` so the tray, the taskbar
/// button and the window can never drift out of sync.
#[tauri::command]
pub fn set_silent(app: AppHandle, on: bool) -> bool {
    crate::set_silent_mode(&app, on);
    on
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(x: i32, y: i32, width: u32, height: u32) -> crate::window_detect::WindowBounds {
        crate::window_detect::WindowBounds {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn overlay_region_scales_and_clamps_to_monitor() {
        let r =
            overlay_region_from_bounds(b(100, 50, 800, 600), (0, 0), (1920, 1080), 2.0).unwrap();
        assert_eq!((r.x, r.y, r.width, r.height), (50.0, 25.0, 400.0, 300.0));

        // Partially off-screen -> clipped to the monitor.
        let r =
            overlay_region_from_bounds(b(-100, 0, 300, 200), (0, 0), (1920, 1080), 1.0).unwrap();
        assert_eq!((r.x, r.y, r.width, r.height), (0.0, 0.0, 200.0, 200.0));

        // Negative-origin secondary monitor.
        let r =
            overlay_region_from_bounds(b(-1920 + 40, 60, 500, 400), (-1920, 0), (1920, 1080), 1.0)
                .unwrap();
        assert_eq!((r.x, r.y, r.width, r.height), (40.0, 60.0, 500.0, 400.0));

        // Outside or too small -> None.
        assert!(
            overlay_region_from_bounds(b(2000, 0, 400, 300), (0, 0), (1920, 1080), 1.0).is_none()
        );
        assert!(overlay_region_from_bounds(b(10, 10, 20, 20), (0, 0), (1920, 1080), 1.0).is_none());
    }
}
