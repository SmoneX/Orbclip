//! Screen capture, PNG encoding, clipboard and sidecar persistence.
//!
//! Coordinate contract (important for HiDPI and multi-monitor):
//!   - The frontend reports CSS/logical pixels relative to the overlay window.
//!   - Rust multiplies by `window.scale_factor()` and offsets by
//!     `window.outer_position()` to obtain physical virtual-desktop pixels.
//!   - xcap captures the physical monitor containing that point and we crop it.
//!
//! This single conversion layer is what the macOS / Ubuntu ports must preserve.

use crate::state::{AppState, CaptureRecord, Frozen};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use image::{ImageEncoder, RgbaImage};
use serde::Serialize;
use std::borrow::Cow;
use tauri::WebviewWindow;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrabResult {
    pub png_base64: String,
    /// Physical pixel size of the cropped image.
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
}

pub fn encode_png(img: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut out);
    encoder
        .write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// Accepts either a raw base64 string or a `data:image/png;base64,...` data URL.
pub fn decode_png_b64(data: &str) -> Result<Vec<u8>, String> {
    let clean = data.rsplit_once(',').map(|(_, b)| b).unwrap_or(data);
    B64.decode(clean).map_err(|e| e.to_string())
}

/// Grab the monitor under `window` ONCE, before the selection overlay is shown.
///
/// The caller must hide its own window first: what we get here is the desktop
/// as the user sees it, with no veil, no orb and no WebView surface on top.
pub fn freeze_monitor(window: &WebviewWindow) -> Result<Frozen, String> {
    // xcap knows nothing about Tauri's Monitor type: resolve the monitor the
    // same way `grab_region` does, from a physical point (here: window centre).
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?;
    let cx = pos.x + (size.width / 2) as i32;
    let cy = pos.y + (size.height / 2) as i32;
    let monitor = xcap::Monitor::from_point(cx, cy).map_err(|e| e.to_string())?;
    let image = monitor.capture_image().map_err(|e| e.to_string())?;
    let origin = (
        monitor.x().map_err(|e| e.to_string())?,
        monitor.y().map_err(|e| e.to_string())?,
    );
    Ok(Frozen { image, origin })
}

/// Crop the frozen frame. Returns None when the region lies outside it, so the
/// caller can fall back to a live grab instead of producing a black image.
fn crop_frozen(f: &Frozen, px: i32, py: i32, pw: u32, ph: u32) -> Option<RgbaImage> {
    let cx = px - f.origin.0;
    let cy = py - f.origin.1;
    if cx < 0 || cy < 0 {
        return None;
    }
    let (cx, cy) = (cx as u32, cy as u32);
    if cx >= f.image.width() || cy >= f.image.height() {
        return None;
    }
    let cw = pw.min(f.image.width() - cx).max(1);
    let ch = ph.min(f.image.height() - cy).max(1);
    Some(image::imageops::crop_imm(&f.image, cx, cy, cw, ch).to_image())
}

pub fn grab_region(
    window: &WebviewWindow,
    frozen: Option<&Frozen>,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> Result<GrabResult, String> {
    if w < 4.0 || h < 4.0 {
        return Err("selection is too small".into());
    }
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    // Linux/X11: outer_position() reflects the WM frame origin, which differs
    // from the client area (the fullscreen overlay is at monitor origin) by
    // GTK frame extents — use the client origin so crops line up with the
    // frozen monitor frame.
    #[cfg(target_os = "linux")]
    let origin = window.inner_position().map_err(|e| e.to_string())?;
    #[cfg(not(target_os = "linux"))]
    let origin = window.outer_position().map_err(|e| e.to_string())?;

    let px = origin.x + (x * scale).round() as i32;
    let py = origin.y + (y * scale).round() as i32;
    let pw = ((w * scale).round() as u32).max(1);
    let ph = ((h * scale).round() as u32).max(1);

    // Preferred path: the frame taken before our overlay appeared. The region is
    // cut from pixels the user actually saw, so colours match the screen.
    if let Some(cropped) = frozen.and_then(|f| crop_frozen(f, px, py, pw, ph)) {
        let png = encode_png(&cropped)?;
        return Ok(GrabResult {
            png_base64: B64.encode(&png),
            width: cropped.width(),
            height: cropped.height(),
            scale_factor: scale,
        });
    }

    // Fallback (no freeze, or region on another monitor): live capture. This is
    // also what a port to macOS / Linux uses until it grows its own freeze step.
    let monitor = xcap::Monitor::from_point(px, py).map_err(|e| e.to_string())?;
    let full = monitor.capture_image().map_err(|e| e.to_string())?;

    let mx = monitor.x().map_err(|e| e.to_string())?;
    let my = monitor.y().map_err(|e| e.to_string())?;
    let cx = (px - mx).max(0) as u32;
    let cy = (py - my).max(0) as u32;
    let cw = pw.min(full.width().saturating_sub(cx)).max(1);
    let ch = ph.min(full.height().saturating_sub(cy)).max(1);

    let cropped = image::imageops::crop_imm(&full, cx, cy, cw, ch).to_image();
    let png = encode_png(&cropped)?;

    Ok(GrabResult {
        png_base64: B64.encode(&png),
        width: cw,
        height: ch,
        scale_factor: scale,
    })
}

/// Put an actual CF_DIB / image/png bitmap on the Windows clipboard so it can be
/// pasted straight into a chat, a document, or an agent input box.
pub fn write_clipboard_png(png: &[u8]) -> Result<(), String> {
    let img = image::load_from_memory(png)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard
        .set_image(arboard::ImageData {
            width: img.width() as usize,
            height: img.height() as usize,
            bytes: Cow::Borrowed(img.as_raw().as_slice()),
        })
        .map_err(|e| e.to_string())
}

/// Persist the final (already annotated) PNG plus a JSON sidecar.
/// The sidecar is the structured hand-off format for OCR / translation / agents.
pub fn persist_capture(
    state: &AppState,
    png: &[u8],
    width: u32,
    height: u32,
    source: &str,
    scale_factor: f64,
) -> Result<CaptureRecord, String> {
    // Use local time so filenames and the sidecar's created_at match the wall clock.
    let now = chrono::Local::now();
    let stamp = now.format("%Y%m%d_%H%M%S").to_string();
    let id = uuid::Uuid::new_v4().simple().to_string();
    let short = &id[..8];
    let filename = format!("orbclip_{stamp}_{short}.png");
    let path = state.captures_dir.join(&filename);
    std::fs::write(&path, png).map_err(|e| e.to_string())?;

    let record = CaptureRecord {
        id: id.clone(),
        path: path.to_string_lossy().into_owned(),
        sidecar: path.with_extension("json").to_string_lossy().into_owned(),
        width,
        height,
        created_at: now.to_rfc3339(),
        source: source.to_string(),
        scale_factor,
    };

    let sidecar = serde_json::json!({
        "schema": "orbclip.capture/v1",
        "id": id,
        "createdAt": record.created_at,
        "image": filename,
        "width": width,
        "height": height,
        "source": source,
        "scaleFactor": scale_factor,
        // Stable shape for agents. OCR / translation blocks were removed with
        // those features; downstream consumers already treat them as optional.
        "annotations": [],
        "agent": {
            "clipboard": "image/png",
            "dragOut": "CF_HDROP",
            "hint": "Drag the thumbnail into any agent window"
        }
    });
    std::fs::write(
        &record.sidecar,
        serde_json::to_string_pretty(&sidecar).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    Ok(record)
}
