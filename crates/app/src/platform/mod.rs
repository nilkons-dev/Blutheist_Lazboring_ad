//! Everything that touches the operating system: storage location, sensors,
//! GPS, notifications, clipboard and sharing. The controller only sees this trait.

use std::{path::PathBuf, sync::Arc};

#[cfg(target_os = "android")]
pub mod android;
#[cfg(not(target_os = "android"))]
pub mod desktop;

/// Receives sensor events `(kind, timestamp_ms, values, boot_count)`.
pub type SensorSink = Arc<dyn Fn(u32, i64, [f32; 3], u64) + Send + Sync>;
/// Receives GPS fixes `(lat, lon, accuracy_m, timestamp_ms)`.
pub type GpsSink = Arc<dyn Fn(f64, f64, f64, i64) + Send + Sync>;

/// Notification command (0 ask, 1 pause, 2 resume); returns true while paused.
pub type ControlSink = Arc<dyn Fn(i32) -> bool + Send + Sync>;

pub trait Platform {
    /// Folder where the save file lives.
    fn data_dir(&self) -> PathBuf;
    fn vibrate(&self, ms: u32);
    /// Returns the mask of sensors that started (see `lazboring_core::fusion`).
    fn start_steps(&self, sink: SensorSink) -> Result<u32, String>;
    fn stop_steps(&self);
    fn has_location(&self) -> bool;
    /// False while a hardware step sensor exists but activity access is missing.
    fn activity_allowed(&self) -> bool {
        true
    }
    /// Device, sensors and permissions as text.
    fn device_report(&self) -> String {
        "No phone sensors on this platform\n".into()
    }
    /// Save the diagnostics file to Downloads.
    fn save_report(&self, _text: &str) -> bool {
        false
    }
    /// Keep counting while the app is minimised or the screen is off.
    fn keep_alive(&self, on: bool);
    /// Connect the notification buttons.
    fn set_control(&self, sink: ControlSink);
    /// Redraw the tracking notification after a change made inside the app.
    fn refresh_notification(&self);
    fn start_gps(&self, sink: GpsSink) -> Result<(), String>;
    fn stop_gps(&self);
    /// False when Location is switched off in the phone's settings.
    fn gps_enabled(&self) -> bool {
        true
    }
    fn open_location_settings(&self) {}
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
