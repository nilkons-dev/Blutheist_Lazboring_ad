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
    slint::android::init(app.clone()).expect("failed to init the Android backend");
    platform::android::init(app);
    run();
}
