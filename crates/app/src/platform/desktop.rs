//! Desktop stand-in used for development and screenshots. There are no real sensors:
//! pressing "Start counting steps" simulates a walking cadence so the UI can be tested.

use super::{AccelSink, GpsSink, Platform};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct DesktopPlatform {
    running: Arc<AtomicBool>,
}

impl Platform for DesktopPlatform {
    fn data_dir(&self) -> PathBuf {
        if let Some(p) = std::env::var_os("LAZBORING_DATA") {
            return PathBuf::from(p);
        }
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(std::env::temp_dir);
        base.join("lazboring")
    }

    fn vibrate(&self, _ms: u32) {}

    fn start_accel(&self, sink: AccelSink) -> Result<(), String> {
        if std::env::var_os("LAZBORING_SIMULATE_STEPS").is_none() {
            return Err("No motion sensor here — open this app on your phone".into());
        }
        self.running.store(true, Ordering::SeqCst);
        let running = self.running.clone();
        std::thread::spawn(move || {
            let t0 = Instant::now();
            while running.load(Ordering::SeqCst) {
                let t = t0.elapsed().as_secs_f64();
                let z = 9.8 + 3.0 * (t * std::f64::consts::TAU * 1.8).sin();
                sink((t * 1000.0) as i64, 0.0, 0.0, z);
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        Ok(())
    }

    fn stop_accel(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    fn start_gps(&self, _sink: GpsSink) -> Result<(), String> {
        Err("GPS not available on desktop".into())
    }

    fn stop_gps(&self) {}
    fn request_notification_permission(&self) {}

    fn notify(&self, title: &str, body: &str) {
        println!("[notification] {title}: {body}");
    }

    fn copy_text(&self, text: &str) -> bool {
        println!("[clipboard] {text}");
        false
    }

    fn share_text(&self, text: &str) -> bool {
        println!("[share] {text}");
        false
    }
}
