// Orbclip - native entry point.
// `windows_subsystem = "windows"` prevents a console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    orbclip_lib::run();
}
