//! Everything that touches the operating system: storage location, sensors,
//! GPS, notifications, clipboard and sharing. The controller only sees this trait.

use std::{path::PathBuf, sync::Arc};

#[cfg(target_os = "android")]
pub mod android;
#[cfg(not(target_os = "android"))]
pub mod desktop;

/// Receives accelerometer samples `(timestamp_ms, x, y, z)` from a sensor thread.
pub type AccelSink = Arc<dyn Fn(i64, f64, f64, f64) + Send + Sync>;
/// Receives GPS fixes `(lat, lon, accuracy_m, timestamp_ms)`.
pub type GpsSink = Arc<dyn Fn(f64, f64, f64, i64) + Send + Sync>;

pub trait Platform {
    /// Folder where the save file lives.
    fn data_dir(&self) -> PathBuf;
    fn vibrate(&self, ms: u32);
    fn start_accel(&self, sink: AccelSink) -> Result<(), String>;
    fn stop_accel(&self);
    fn start_gps(&self, sink: GpsSink) -> Result<(), String>;
    fn stop_gps(&self);
    fn request_notification_permission(&self);
    fn notify(&self, title: &str, body: &str);
    fn copy_text(&self, text: &str) -> bool;
    fn share_text(&self, text: &str) -> bool;
}

#[cfg(target_os = "android")]
pub fn current() -> Box<dyn Platform> {
    Box::new(android::AndroidPlatform)
}

#[cfg(not(target_os = "android"))]
pub fn current() -> Box<dyn Platform> {
    Box::new(desktop::DesktopPlatform::default())
}
