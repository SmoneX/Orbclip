//! Locate the active top-level window frame so the capture overlay can offer
//! one-click whole-window capture. Only the bounds are returned — no pixels,
//! titles or content leave this module.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[cfg(target_os = "windows")]
pub fn active_window_bounds(monitor: (i32, i32, u32, u32)) -> Option<WindowBounds> {
    win::active_window_bounds(monitor)
}

#[cfg(target_os = "linux")]
pub fn active_window_bounds(monitor: (i32, i32, u32, u32)) -> Option<WindowBounds> {
    x11::active_window_bounds(monitor)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn active_window_bounds(_monitor: (i32, i32, u32, u32)) -> Option<WindowBounds> {
    None
}

#[cfg(target_os = "windows")]
mod win {
    use super::WindowBounds;
    use windows_sys::Win32::Foundation::{FALSE, HWND, LPARAM, RECT, TRUE};
    use windows_sys::Win32::Graphics::Dwm::{
        DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetAncestor, GetClassNameW, GetForegroundWindow, GetWindowLongW,
        GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, GA_ROOT, GWL_EXSTYLE,
        WS_EX_TOOLWINDOW,
    };

    type Mon = (i64, i64, i64, i64);

    /// Desktop, taskbar and shell-hosted popups are not capturable "windows".
    const IGNORED_CLASSES: &[&str] = &[
        "Progman",
        "WorkerW",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "Windows.UI.Core.CoreWindow",
        "ApplicationManager_ImmersiveShellWindow",
        "MultitaskingViewFrame",
        "ForegroundStaging",
        "Xaml_WindowedPopupClass",
    ];

    pub(super) fn active_window_bounds(monitor: (i32, i32, u32, u32)) -> Option<WindowBounds> {
        let own_pid = std::process::id();
        let mon: Mon = (
            monitor.0 as i64,
            monitor.1 as i64,
            monitor.0 as i64 + monitor.2 as i64,
            monitor.1 as i64 + monitor.3 as i64,
        );
        unsafe {
            let fg = GetForegroundWindow();
            let fg = if fg.is_null() {
                fg
            } else {
                GetAncestor(fg, GA_ROOT)
            };
            if !fg.is_null() {
                let mut pid = 0u32;
                GetWindowThreadProcessId(fg, &mut pid);
                if pid == own_pid {
                    // The orb / wheel was focused (e.g. clicked to capture):
                    // fall back to the topmost other app window on this monitor.
                    return topmost_other_window(own_pid, mon);
                }
                // Foreground shell surfaces (desktop, taskbar, Start) are not
                // capturable windows — do NOT guess some background app.
                return candidate_bounds(fg, own_pid, mon, true);
            }
            topmost_other_window(own_pid, mon)
        }
    }

    unsafe fn candidate_bounds(
        hwnd: HWND,
        own_pid: u32,
        mon: Mon,
        allow_tool: bool,
    ) -> Option<WindowBounds> {
        if hwnd.is_null() || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == own_pid || is_ignored(hwnd) || is_cloaked(hwnd) {
            return None;
        }
        if !allow_tool {
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            if ex_style & WS_EX_TOOLWINDOW != 0 {
                return None;
            }
        }
        let (left, top, right, bottom) = frame_bounds(hwnd)?;
        let ix0 = (left as i64).max(mon.0);
        let iy0 = (top as i64).max(mon.1);
        let ix1 = (right as i64).min(mon.2);
        let iy1 = (bottom as i64).min(mon.3);
        if ix1 - ix0 < 40 || iy1 - iy0 < 40 {
            return None;
        }
        Some(WindowBounds {
            x: left,
            y: top,
            width: (right - left) as u32,
            height: (bottom - top) as u32,
        })
    }

    unsafe fn is_ignored(hwnd: HWND) -> bool {
        let mut buf = [0u16; 128];
        let n = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if n <= 0 {
            return true;
        }
        let class = String::from_utf16_lossy(&buf[..n as usize]);
        IGNORED_CLASSES
            .iter()
            .any(|c| class.eq_ignore_ascii_case(c))
    }

    unsafe fn is_cloaked(hwnd: HWND) -> bool {
        let mut cloaked: u32 = 0;
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            &mut cloaked as *mut u32 as *mut _,
            std::mem::size_of::<u32>() as u32,
        );
        hr >= 0 && cloaked != 0
    }

    unsafe fn frame_bounds(hwnd: HWND) -> Option<(i32, i32, i32, i32)> {
        let mut rect: RECT = std::mem::zeroed();
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut rect as *mut RECT as *mut _,
            std::mem::size_of::<RECT>() as u32,
        );
        let valid = |r: &RECT| r.right > r.left && r.bottom > r.top;
        if (hr < 0 || !valid(&rect)) && (GetWindowRect(hwnd, &mut rect) == 0 || !valid(&rect)) {
            return None;
        }
        Some((rect.left, rect.top, rect.right, rect.bottom))
    }

    struct EnumCtx {
        own_pid: u32,
        mon: Mon,
        found: Option<WindowBounds>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> windows_sys::core::BOOL {
        let ctx = &mut *(lparam as *mut EnumCtx);
        if let Some(b) = candidate_bounds(hwnd, ctx.own_pid, ctx.mon, false) {
            ctx.found = Some(b);
            return FALSE;
        }
        TRUE
    }

    unsafe fn topmost_other_window(own_pid: u32, mon: Mon) -> Option<WindowBounds> {
        let mut ctx = EnumCtx {
            own_pid,
            mon,
            found: None,
        };
        EnumWindows(Some(enum_proc), &mut ctx as *mut EnumCtx as LPARAM);
        ctx.found
    }
}

#[cfg(target_os = "linux")]
mod x11 {
    use super::WindowBounds;
    use xcb::{x, Connection, Xid};

    fn intern(conn: &Connection, name: &[u8]) -> Option<x::Atom> {
        let cookie = conn.send_request(&x::InternAtom {
            only_if_exists: true,
            name,
        });
        let reply = conn.wait_for_reply(cookie).ok()?;
        let atom = reply.atom();
        if atom == x::ATOM_NONE {
            None
        } else {
            Some(atom)
        }
    }

    fn get_cardinals(conn: &Connection, window: x::Window, name: &[u8]) -> Option<Vec<u32>> {
        let atom = intern(conn, name)?;
        let cookie = conn.send_request(&x::GetProperty {
            delete: false,
            window,
            property: atom,
            r#type: x::ATOM_CARDINAL,
            long_offset: 0,
            long_length: 4,
        });
        let reply = conn.wait_for_reply(cookie).ok()?;
        let vals = reply.value::<u32>().to_vec();
        if vals.len() >= 4 {
            Some(vals)
        } else {
            None
        }
    }

    fn window_pid(conn: &Connection, window: x::Window) -> Option<u32> {
        let atom = intern(conn, b"_NET_WM_PID")?;
        let cookie = conn.send_request(&x::GetProperty {
            delete: false,
            window,
            property: atom,
            r#type: x::ATOM_CARDINAL,
            long_offset: 0,
            long_length: 1,
        });
        let reply = conn.wait_for_reply(cookie).ok()?;
        reply.value::<u32>().first().copied()
    }

    fn get_prop_window(
        conn: &Connection,
        window: x::Window,
        property: x::Atom,
        kind: x::Atom,
    ) -> Option<x::Window> {
        let cookie = conn.send_request(&x::GetProperty {
            delete: false,
            window,
            property,
            r#type: kind,
            long_offset: 0,
            long_length: 1,
        });
        let reply = conn.wait_for_reply(cookie).ok()?;
        reply.value::<x::Window>().first().copied()
    }

    pub(super) fn active_window_bounds(monitor: (i32, i32, u32, u32)) -> Option<WindowBounds> {
        // Only X11: under Wayland the XWayland active window is not
        // authoritative, so report "unknown" instead of a wrong frame.
        if std::env::var("XDG_SESSION_TYPE")
            .map(|v| v.eq_ignore_ascii_case("wayland"))
            .unwrap_or(false)
            || std::env::var_os("WAYLAND_DISPLAY").is_some()
        {
            return None;
        }
        let (conn, _screen) = Connection::connect(None).ok()?;
        let root = conn.get_setup().roots().next()?.root();
        let active_atom = intern(&conn, b"_NET_ACTIVE_WINDOW")?;
        let win = get_prop_window(&conn, root, active_atom, x::ATOM_WINDOW)?;
        if win.is_none() {
            return None;
        }
        // Our own orb/overlay window can be the active X11 window (e.g. when
        // capture was triggered by clicking the orb) — never hint ourselves.
        if window_pid(&conn, win) == Some(std::process::id()) {
            return None;
        }
        let geom = conn
            .wait_for_reply(conn.send_request(&x::GetGeometry {
                drawable: x::Drawable::Window(win),
            }))
            .ok()?;
        let tr = conn
            .wait_for_reply(conn.send_request(&x::TranslateCoordinates {
                src_window: win,
                dst_window: root,
                src_x: 0,
                src_y: 0,
            }))
            .ok()?;
        if !tr.same_screen() {
            return None;
        }
        let mut x0 = tr.dst_x() as i32;
        let mut y0 = tr.dst_y() as i32;
        let mut w = geom.width() as i32;
        let mut h = geom.height() as i32;
        if let Some(g) = get_cardinals(&conn, win, b"_GTK_FRAME_EXTENTS") {
            // GTK client-side decorations: the X window includes transparent
            // shadow margins — shrink to the visible window box.
            x0 += g[0] as i32;
            y0 += g[2] as i32;
            w -= (g[0] + g[1]) as i32;
            h -= (g[2] + g[3]) as i32;
        } else if let Some(e) = get_cardinals(&conn, win, b"_NET_FRAME_EXTENTS") {
            // Server-side WM frame sits outside the client window.
            x0 -= e[0] as i32;
            y0 -= e[2] as i32;
            w += (e[0] + e[1]) as i32;
            h += (e[2] + e[3]) as i32;
        }
        if w < 40 || h < 40 {
            return None;
        }
        // Same monitor-visibility rule as the Windows path.
        let ix0 = (x0 as i64).max(monitor.0 as i64);
        let iy0 = (y0 as i64).max(monitor.1 as i64);
        let ix1 = (x0 as i64 + w as i64).min(monitor.0 as i64 + monitor.2 as i64);
        let iy1 = (y0 as i64 + h as i64).min(monitor.1 as i64 + monitor.3 as i64);
        if ix1 - ix0 < 40 || iy1 - iy0 < 40 {
            return None;
        }
        Some(WindowBounds {
            x: x0,
            y: y0,
            width: w as u32,
            height: h as u32,
        })
    }
}
