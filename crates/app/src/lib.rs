//! Lazboring — Android / desktop app entry points.

slint::include_modules!();

pub mod controller;
pub mod platform;

/// Build the window, wire the controller and run the event loop.
pub fn run() {
    let ui = MainWindow::new().expect("failed to create the window");
    controller::start(&ui);
    ui.run().expect("event loop failed");
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        // This process went on counting after its window was closed, and Slint cannot be
        // initialised twice. Save what only this process has, then start a fresh one.
        controller::save_before_restart();
        if platform::android::restart(&app) {
            for _ in 0..50 {
                app.poll_events(Some(std::time::Duration::from_millis(100)), |_| {});
            }
        }
        std::process::exit(0);
    }
    slint::android::init(app.clone()).expect("failed to init the Android backend");
    platform::android::init(app);
    run();
    // While counting, the foreground service keeps this process and its sensors alive.
    if !controller::counting() {
        std::process::exit(0);
    }
}
