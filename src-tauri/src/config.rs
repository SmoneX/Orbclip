//! Persisted configuration, global-hotkey (re)registration and autostart.
//!
//! Two rules learned the hard way:
//!   1. NEVER compare `Shortcut` values with `==`. `global_hotkey::HotKey`
//!      derives `PartialEq` over ALL fields including the numeric `id`, so a
//!      freshly parsed shortcut (id = 0) never equals a registered one. Compare
//!      `mods` + `key` only — see [`same`].
//!   2. NEVER parse `shortcut.to_string()`. It renders as `alt+KeyS`, which is
//!      why the old `ends_with("+S")` check mapped every hotkey to "unknown".

use crate::state::Settings;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

pub const FILE_NAME: &str = "settings.json";
/// `HKCU\...\Run` value name. No admin rights, no scheduled task, no service.
#[cfg(target_os = "windows")]
pub const RUN_VALUE: &str = "Orbclip";
/// Command-line flag an autostart launch carries when `startSilent` is on.
pub const SILENT_FLAG: &str = "--silent";

pub fn config_path(app: &AppHandle) -> PathBuf {
    app.path()
        .app_config_dir()
        .unwrap_or_else(|_| std::env::temp_dir())
        .join(FILE_NAME)
}

/// True when this process was started by the autostart entry (or by hand with
/// an explicit `--silent`). Read once in `setup()`.
pub fn wants_silent_start() -> bool {
    std::env::args().any(|a| a == SILENT_FLAG)
}

fn parse(hk: &str) -> Result<Shortcut, String> {
    hk.trim()
        .parse::<Shortcut>()
        .map_err(|_| format!("热键「{hk}」格式无效，示例：Alt+S"))
}

/// Compare only the parts that define a key chord. `HotKey`'s derived
/// `PartialEq` also compares the registration id, which makes `==` useless.
pub fn same(a: &Shortcut, b: &Shortcut) -> bool {
    a.mods == b.mods && a.key == b.key
}

/// A bare `S` would swallow normal typing system-wide, so every hotkey must
/// carry at least one modifier and the three chords must be distinct.
pub fn validate_hotkeys(s: &Settings) -> Result<(), String> {
    let a = parse(&s.hotkey_capture)?;
    let c = parse(&s.hotkey_toggle)?;
    let m = parse(&s.hotkey_menu)?;
    for (name, hk) in [("截屏", &a), ("显示 / 隐藏", &c), ("展开 / 收起轮盘", &m)] {
        if hk.mods.is_empty() {
            return Err(format!(
                "「{name}」热键必须包含 Ctrl / Alt / Shift / Win 修饰键"
            ));
        }
    }
    if same(&a, &c) || same(&a, &m) || same(&c, &m) {
        return Err("快捷键不能重复".into());
    }
    Ok(())
}

/// Which frontend action a pressed chord maps to. Reads the LIVE settings so a
/// user-changed hotkey keeps working without restarting.
pub fn action_for(settings: &Settings, pressed: &Shortcut) -> &'static str {
    let hit = |hk: &str| parse(hk).map(|p| same(&p, pressed)).unwrap_or(false);
    if hit(&settings.hotkey_capture) {
        "capture"
    } else if hit(&settings.hotkey_toggle) {
        "toggle"
    } else if hit(&settings.hotkey_menu) {
        "menu"
    } else {
        "unknown"
    }
}

/// Load settings, falling back to defaults on ANY problem (missing file,
/// corrupt JSON, hand-edited hotkeys). A broken config must never make the app
/// unusable, and `capture_dir` is always re-derived from the real Pictures dir.
///
/// A settings.json written by an older build (which carried record/OCR/translate
/// fields) still loads: `#[serde(default)]` ignores the removed keys.
pub fn load(path: &Path, default_capture_dir: &str) -> Settings {
    let mut settings = std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Settings>(&b).ok())
        .unwrap_or_default();
    settings.capture_dir = default_capture_dir.to_string();
    if validate_hotkeys(&settings).is_err() {
        let d = Settings::default();
        settings.hotkey_capture = d.hotkey_capture;
        settings.hotkey_toggle = d.hotkey_toggle;
        settings.hotkey_menu = d.hotkey_menu;
    }
    settings
}

/// Write via a temp file so a crash mid-write cannot leave a truncated config.
/// `rename` cannot overwrite on Windows, hence the explicit remove first.
pub fn persist(path: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("无法创建设置目录：{e}"))?;
    }
    let json = serde_json::to_vec_pretty(settings).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &json).map_err(|e| format!("无法写入设置：{e}"))?;
    let _ = std::fs::remove_file(path);
    std::fs::rename(&tmp, path).map_err(|e| format!("无法保存设置：{e}"))
}

/// Re-register both chords. Windows rejects a chord already owned by another
/// app, so on failure we restore the defaults instead of leaving the user with
/// NO working hotkey at all.
pub fn apply_hotkeys(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let mgr = app.global_shortcut();
    let _ = mgr.unregister_all();
    for hk in [
        &settings.hotkey_capture,
        &settings.hotkey_toggle,
        &settings.hotkey_menu,
    ] {
        if let Err(e) = mgr.register(hk.trim()) {
            let _ = mgr.unregister_all();
            let d = Settings::default();
            for fallback in [&d.hotkey_capture, &d.hotkey_toggle, &d.hotkey_menu] {
                let _ = mgr.register(fallback.trim());
            }
            return Err(format!(
                "热键「{hk}」注册失败（可能被其它软件占用）：{e}，已恢复默认 Alt+S / Alt+O / Alt+Q"
            ));
        }
    }
    Ok(())
}

/* ------------------------------- autostart -------------------------------- */

/// `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` — user scope, so no
/// elevation and no UAC prompt at login.
#[cfg(target_os = "windows")]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// User-level XDG autostart entry (freedesktop spec):
/// `$XDG_CONFIG_HOME/autostart/orbclip.desktop`, defaulting to
/// `~/.config/autostart/orbclip.desktop`. No root, no system-wide files and no
/// systemd unit are touched.
#[cfg(target_os = "linux")]
fn xdg_autostart_path() -> Result<std::path::PathBuf, String> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|h| std::path::PathBuf::from(h).join(".config"))
        })
        .ok_or_else(|| "无法确定用户配置目录".to_string())?;
    Ok(base.join("autostart").join("orbclip.desktop"))
}

#[cfg(target_os = "linux")]
fn desktop_entry(exe: &str, silent: bool) -> String {
    let quoted = format!("\"{}\"", exe.replace('\\', "\\\\").replace('"', "\\\""));
    let mut exec = quoted;
    if silent {
        exec.push(' ');
        exec.push_str(SILENT_FLAG);
    }
    format!(
        "[Desktop Entry]\nType=Application\nName=Orbclip\nComment=Orbclip screenshot tool\nExec={exec}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    )
}

/// Add / remove the login autostart entry for the current user.
///
/// `silent` decides whether the autostart command line carries `--silent`,
/// because Tauri cannot read the settings before the app exists — the flag has
/// to be baked into the registry value / desktop entry.
pub fn apply_autostart(enabled: bool, silent: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        if !enabled {
            // A missing value is exactly the desired state; never fail here.
            if let Ok(key) = hkcu.open_subkey_with_flags(RUN_KEY, KEY_WRITE) {
                let _ = key.delete_value(RUN_VALUE);
            }
            return Ok(());
        }

        let exe = std::env::current_exe().map_err(|e| format!("无法定位程序自身路径：{e}"))?;
        let mut cmdline = format!("\"{}\"", exe.display());
        if silent {
            cmdline.push(' ');
            cmdline.push_str(SILENT_FLAG);
        }
        let key = hkcu
            .open_subkey_with_flags(RUN_KEY, KEY_WRITE)
            .map_err(|e| format!("无法打开开机自启注册表项：{e}"))?;
        key.set_value(RUN_VALUE, &cmdline)
            .map_err(|e| format!("写入开机自启失败：{e}"))
    }

    #[cfg(target_os = "linux")]
    {
        let path = xdg_autostart_path()?;
        if !enabled {
            // Missing file is already the desired state; never fail here.
            return match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(format!("无法移除开机自启项：{e}")),
            };
        }
        let exe = std::env::current_exe().map_err(|e| format!("无法定位程序自身路径：{e}"))?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("无法创建自启目录：{e}"))?;
        }
        std::fs::write(&path, desktop_entry(&exe.to_string_lossy(), silent))
            .map_err(|e| format!("写入开机自启失败：{e}"))
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = (enabled, silent);
        Err("开机自启目前仅支持 Windows 与 Linux".into())
    }
}

/// Re-assert the autostart entry at startup. A moved/temporary build would
/// otherwise leave a stale path behind that silently stops launching.
pub fn sync_autostart(settings: &Settings) {
    if settings.auto_start {
        let _ = apply_autostart(true, settings.start_silent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert!(validate_hotkeys(&Settings::default()).is_ok());
        // A fresh install must not start hidden: hotkey-only autostart is an
        // explicit opt-in, not the default.
        assert!(!Settings::default().start_silent);
        assert!(Settings::default().legal_accepted_version.is_empty());
    }

    #[test]
    fn bare_key_is_rejected() {
        let s = Settings {
            hotkey_capture: "S".into(),
            ..Default::default()
        };
        assert!(validate_hotkeys(&s).is_err());
    }

    #[test]
    fn duplicate_chords_are_rejected() {
        let mut s = Settings::default();
        s.hotkey_toggle = s.hotkey_capture.clone();
        assert!(validate_hotkeys(&s).is_err());
    }

    #[test]
    fn action_mapping_follows_settings() {
        let mut s = Settings::default();
        let cap: Shortcut = "Alt+S".parse().unwrap();
        let tog: Shortcut = "Alt+O".parse().unwrap();
        assert_eq!(action_for(&s, &cap), "capture");
        assert_eq!(action_for(&s, &tog), "toggle");
        let menu: Shortcut = "Alt+Q".parse().unwrap();
        assert_eq!(action_for(&s, &menu), "menu");
        s.hotkey_capture = "Ctrl+Shift+K".into();
        let custom: Shortcut = "Ctrl+Shift+K".parse().unwrap();
        assert_eq!(action_for(&s, &custom), "capture");
        assert_eq!(action_for(&s, &cap), "unknown");
    }

    #[test]
    fn menu_hotkey_remaps_and_rejects_duplicates() {
        let mut s = Settings {
            hotkey_menu: "Ctrl+J".into(),
            ..Default::default()
        };
        assert!(validate_hotkeys(&s).is_ok());
        let menu: Shortcut = "Ctrl+J".parse().unwrap();
        assert_eq!(action_for(&s, &menu), "menu");
        // A bare key or a duplicate chord must be rejected.
        s.hotkey_menu = "J".into();
        assert!(validate_hotkeys(&s).is_err());
        s.hotkey_menu = s.hotkey_capture.clone();
        assert!(validate_hotkeys(&s).is_err());
    }

    /// Turning autostart OFF must always succeed, even when no Run value
    /// exists: users flip this switch repeatedly and a stale state must never
    /// block saving the rest of the settings. (Never toggles it ON — a test
    /// must not leave a login entry behind on the developer's machine.)
    #[cfg(target_os = "windows")]
    #[test]
    fn autostart_off_is_idempotent() {
        assert!(apply_autostart(false, true).is_ok());
        assert!(apply_autostart(false, false).is_ok());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_desktop_entry_quotes_exec_and_silent_flag() {
        let entry = desktop_entry("/opt/Orbclip/orbclip", true);
        assert!(entry.contains("Exec=\"/opt/Orbclip/orbclip\" --silent"));
        assert!(entry.contains("Type=Application"));
        assert!(!desktop_entry("/opt/Orbclip/orbclip", false).contains("--silent"));
        let spaced = desktop_entry("/home/a b/orbclip", false);
        assert!(spaced.contains("Exec=\"/home/a b/orbclip\""));
    }

    /// A settings.json from the pre-trim build (record / translate fields) must
    /// still load instead of resetting the user's hotkeys.
    #[test]
    fn legacy_settings_file_still_loads() {
        let legacy = r#"{
            "hotkeyCapture": "Ctrl+Alt+P",
            "hotkeyRecord": "Alt+R",
            "hotkeyToggle": "Alt+O",
            "autoClipboard": false,
            "captureDir": "",
            "orbOpacity": 0.75,
            "pinMenu": true,
            "autoDetectSensitive": true,
            "telemetry": false,
            "translateEngine": "local",
            "translateTarget": "zh-Hans",
            "translateKeepOriginal": true
        }"#;
        let dir = std::env::temp_dir().join("orbclip-legacy-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::write(&path, legacy).unwrap();
        let s = load(&path, "C:/shots");
        assert_eq!(s.hotkey_capture, "Ctrl+Alt+P");
        assert!(!s.auto_clipboard);
        assert!(s.pin_menu);
        assert!((s.orb_opacity - 0.75).abs() < 1e-9);
        assert_eq!(s.capture_dir, "C:/shots");
        // New fields are absent from the old file; they must default cleanly.
        assert!(!s.start_silent);
        assert!(s.legal_accepted_version.is_empty());
        assert!(s.legal_accepted_at.is_empty());
        let _ = std::fs::remove_file(&path);
    }
}
