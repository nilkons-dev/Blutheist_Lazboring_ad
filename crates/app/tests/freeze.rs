//! Regression: the screen thread must never deadlock while counting or showing diagnostics.
use lazboring::{AppState, MainWindow};
use slint::{platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType}, ComponentHandle};
use std::{rc::Rc, sync::mpsc, time::{Duration, Instant}};

struct P(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

#[test]
fn start_counting_and_diagnostics_do_not_freeze() {
    let dir = std::env::temp_dir().join(format!("lz-freeze-{}", std::process::id()));
    std::env::set_var("LAZBORING_DATA", &dir);
    std::env::set_var("LAZBORING_SIMULATE_STEPS", "1");
    std::env::set_var("LAZBORING_SIMULATE_GPS", "1");
    let (done, watch) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        if watch.recv_timeout(Duration::from_secs(30)) == Err(mpsc::RecvTimeoutError::Timeout) {
            eprintln!("FROZEN: the screen thread stopped responding");
            std::process::exit(101);
        }
    });
    slint::platform::set_platform(Box::new(P(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer)))).unwrap();
    let ui = MainWindow::new().unwrap();
    lazboring::controller::start(&ui);
    let st = ui.global::<AppState>();
    st.invoke_act("guest".into(), 0);
    st.invoke_act("track-toggle".into(), 0);
    // Longer than the five ticks after which diagnostics refresh on their own.
    let end = Instant::now() + Duration::from_secs(8);
    while Instant::now() < end {
        slint::platform::update_timers_and_animations();
        std::thread::sleep(Duration::from_millis(50));
    }
    st.invoke_act("diag-refresh".into(), 0);
    assert!(st.get_diag_text().contains("Longest timer gap"));
    assert!(st.get_diag_text().contains("Steps shown on Home today"));
    assert!(st.get_diag_text().contains("Saved route days: "));
    assert!(st.get_tracking(), "counting did not start");

    // A vehicle ride draws a red line and saves it, also when counting is switched off meanwhile.
    st.invoke_act("ride-toggle".into(), 0);
    let end = Instant::now() + Duration::from_secs(8);
    while Instant::now() < end {
        slint::platform::update_timers_and_animations();
        std::thread::sleep(Duration::from_millis(50));
    }
    st.invoke_act("track-toggle".into(), 0);
    st.invoke_act("ride-toggle".into(), 0);
    assert!(st.get_route_vehicle().starts_with("M "), "no vehicle line: {}", st.get_route_vehicle());
    assert!(st.get_route_walk().is_empty());
    assert!(!st.get_route_day().is_empty());
    st.invoke_act("diag-refresh".into(), 0);
    assert!(st.get_diag_text().contains("Saved route days: 1."), "{}", st.get_diag_text());
    st.invoke_act("route-delete".into(), 0);
    assert!(st.get_route_day().is_empty());
    done.send(()).unwrap();
    let _ = std::fs::remove_dir_all(dir);
}
