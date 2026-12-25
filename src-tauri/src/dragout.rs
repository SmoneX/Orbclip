//! Native file drag-out.
//!
//! HTML5 drag & drop can only carry strings, so a thumbnail CANNOT be handed to
//! another application from the WebView. Windows needs a real OLE `CF_HDROP`
//! payload; macOS needs `NSURL`; Linux needs a URI list. The `drag` crate
//! (drag-rs, Apache-2.0 OR MIT) implements exactly that for Tauri v2 windows.

use std::path::PathBuf;
use tauri::WebviewWindow;

pub fn drag_file_out(window: &WebviewWindow, file: PathBuf, icon: PathBuf) -> Result<(), String> {
    let canonical = std::fs::canonicalize(&file).unwrap_or(file);
    let item = drag::DragItem::Files(vec![canonical]);
    let preview = drag::Image::File(icon);
    let options = drag::Options::default();

    // `start_drag` blocks until the drop completes. The frontend calls this from
    // pointerdown so the mouse button is still held during the OLE drag loop.
    // If a future build shows UI-thread affinity issues, dispatch this through
    // `app.run_on_main_thread(...)` instead.
    do_drag(window, item, preview, options)
}

#[cfg(not(target_os = "linux"))]
fn do_drag(
    window: &WebviewWindow,
    item: drag::DragItem,
    preview: drag::Image,
    options: drag::Options,
) -> Result<(), String> {
    drag::start_drag(
        window,
        item,
        preview,
        |_result, _cursor| println!("[orbclip] drag finished"),
        options,
    )
    .map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
fn do_drag(
    window: &WebviewWindow,
    item: drag::DragItem,
    preview: drag::Image,
    options: drag::Options,
) -> Result<(), String> {
    // P6: GTK backend. Requires the Unix window extension trait and a GTK build.
    let gtk = window.gtk_window().map_err(|e| e.to_string())?;
    drag::start_drag(
        &gtk,
        item,
        preview,
        |_result, _cursor| println!("[orbclip] drag finished"),
        options,
    )
    .map_err(|e| e.to_string())
}
