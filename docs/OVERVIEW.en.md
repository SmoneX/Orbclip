# Orbclip Overview

[中文](OVERVIEW.md) | English

Orbclip is a floating-orb desktop screenshot tool: press a global hotkey to capture the entire active window or any region, add lightweight annotations, copy the result to the clipboard automatically, and drag the screenshot file into any desktop app or AI chat window.

![Orbclip running on an Ubuntu 24.04 (GNOME Xorg) desktop: floating orb, recent-screenshot wheel and save notification](images/overview.jpg)

*Screenshot from the Ubuntu 24.04 · GNOME Xorg test run: the orb opens a fan-shaped wheel of recent captures; the freshly saved screenshot and its save notification appear on the left.*

## What it does

- **Region capture**: the full-screen overlay detects and outlines the foreground active window — click the outline or press `Enter` to capture the whole window; you can also drag to select any region
- **Annotation**: pen, frame, ellipse, arrow, text, and mosaic (true pixelation), with undo and clear
- **Clipboard & drag-out**: copies the image to the clipboard on confirm; captures in the wheel can be dragged out as real files; right-click to reveal the file or open the HD preview
- **Fan wheel**: shows the most recent 20 screenshots (20 is only the display cap; files are never deleted automatically)
- **Desktop integration**: global hotkeys `Alt+S` / `Alt+O` / `Alt+Q` (remappable), tray and context menus, hotkey-only mode (no UI; double confirmation required), optional autostart on login
- **Notice before use**: first launch shows the Notice Before Use; the accepted version and timestamp are stored locally, and the full text is available from Settings

## What it deliberately leaves out

No screen recording, OCR, translation, embedded models, network access, telemetry, update checks, or accounts. At runtime the app reads and writes only on the local machine: screenshots go to an `Orbclip` folder under the user's Pictures directory, and settings go to the app config directory.

## Platform support

| Platform | Status |
|---|---|
| Windows 10/11 (x64) | Verified |
| Linux (Ubuntu 24.04, X11 / Xorg) | Initial port verified; Wayland not supported yet |
| macOS | Not ported yet |

On Linux, GNOME/Mutter does not allow windows to hang off-screen, so the window stays a fixed 480×480 board inside the top-right of the work area. The app writes only to user directories, needs no root, never touches `/etc`, and does not install systemd services. Wayland, HiDPI fractional scaling, multi-monitor setups, and dragging from the wheel into a file manager have not been verified yet.

## Building

Requires Node 22 and Rust 1.90+; Windows uses the MSVC toolchain, and Linux needs GTK/WebKitGTK development packages. See the Build section of [README](../README.md) (Chinese) and [docs/HANDOFF.md](HANDOFF.md) for detailed dependencies and commands.

## License & compliance

- Main license: Apache-2.0; third-party components are listed in [NOTICE](../NOTICE), with full license texts in [THIRD-PARTY-LICENSES.md](../THIRD-PARTY-LICENSES.md)
- Privacy notice: [PRIVACY.md](../PRIVACY.md); security policy: [SECURITY.md](../SECURITY.md)
- Contributing and DCO: [CONTRIBUTING.md](../CONTRIBUTING.md), [DCO](../DCO)
- Compliance checklist: [docs/COMPLIANCE.md](COMPLIANCE.md); pre-release audit record: [docs/OPEN-SOURCE-AUDIT.md](OPEN-SOURCE-AUDIT.md)
- The name “Orbclip” and the scissors icon are currently marked ™ and have not been registered as trademarks; they are not granted by the Apache-2.0 code license. Modified builds must replace the name and icon and must not imply official endorsement

## Feedback

- Questions and suggestions: <https://github.com/SmoneX/Orbclip/issues> (available once the repository is public)
- Security issues: report privately per [SECURITY.md](../SECURITY.md); do not disclose details in a public issue
