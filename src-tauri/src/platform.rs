//! Platform abstraction seams.
//!
//! These traits are the contract that the macOS (P5) and Ubuntu (P6) ports must
//! implement. P0 targets Windows only, but the seams are declared now so that
//! platform-specific code never leaks into commands.rs or the Svelte frontend.
//!
//! Six capabilities are expected:
//!   1. Screen capture       - xcap / ScreenCaptureKit / xdg-desktop-portal
//!   2. Screen recording     - MediaFoundation / VideoToolbox / VA-API (P1)
//!   3. Native drag-out      - CF_HDROP / NSURL / URI list
//!   4. Global shortcuts     - RegisterHotKey / Carbon / XGrabKey
//!   5. OCR                  - Windows.Media.Ocr / Vision / system OCR (P2)
//!   6. Glass blur           - Acrylic/Mica / NSVisualEffectView / CSS fallback
//!
//! Coordinate rule: everything crossing this boundary uses PHYSICAL virtual
//! desktop pixels; the logical<->physical conversion lives in capture.rs.

#![allow(dead_code)]

use image::RgbaImage;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub struct CaptureFrame {
    pub image: RgbaImage,
    pub scale_factor: f64,
}

pub trait ScreenCapturer: Send + Sync {
    fn monitors(&self) -> Result<Vec<String>, String>;
    fn capture_region(&self, rect: PhysicalRect) -> Result<CaptureFrame, String>;
}

pub trait ScreenRecorder: Send + Sync {
    fn start(&self, rect: PhysicalRect, output: PathBuf) -> Result<(), String>;
    fn stop(&self) -> Result<PathBuf, String>;
    /// P0 default: MP4 / H.264 produced by the OS hardware encoder.
    fn container(&self) -> &'static str {
        "mp4/h264"
    }
}

pub trait FileDragOut: Send + Sync {
    fn drag_files(&self, files: Vec<PathBuf>, preview: PathBuf) -> Result<(), String>;
}

pub trait OcrProvider: Send + Sync {
    fn recognize(&self, png: &[u8], language: &str) -> Result<String, String>;
}

pub trait GlassEffect: Send + Sync {
    fn apply(&self) -> Result<(), String>;
    fn clear(&self) -> Result<(), String>;
}
