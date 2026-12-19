//! Headless screenshot tool (development only):
//!   LAZBORING_DATA=/tmp/lazboring cargo run -p lazboring --example shot -- out_dir
use slint::{platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel}, ComponentHandle, PhysicalSize};
use std::{cell::RefCell, rc::Rc};
use lazboring::{AppState, MainWindow};

struct P(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "shots".into());
    std::fs::create_dir_all(&out).unwrap();
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(win.clone()))).unwrap();
    let (w, h) = (390u32, 844u32);
    win.set_size(PhysicalSize::new(w, h));
    let ui = MainWindow::new().unwrap();
    ui.set_splash(false);
    lazboring::controller::start(&ui);
    ui.show().unwrap();
    let st = ui.global::<AppState>();
    let shot = |name: &str| {
        slint::platform::update_timers_and_animations();
        let mut buf = vec![slint::platform::software_renderer::PremultipliedRgbaColor::default(); (w * h) as usize];
        let _ = Rgb565Pixel::default();
        for _ in 0..3 {
            win.draw_if_needed(|r| { r.render(&mut buf, w as usize); });
            std::thread::sleep(std::time::Duration::from_millis(900));
            slint::platform::update_timers_and_animations();
        }
        win.request_redraw();
        win.draw_if_needed(|r| { r.render(&mut buf, w as usize); });
        let mut raw = Vec::with_capacity(buf.len() * 4);
        for p in &buf { raw.extend_from_slice(&[p.red, p.green, p.blue, p.alpha]); }
        std::fs::write(format!("{out}/{name}.rgba"), raw).unwrap();
    };
    let _ = RefCell::new(0);
    shot("login");
    st.invoke_act("auth-mode".into(), 1);
    shot("signup");
    st.invoke_act("auth-mode".into(), 0);
    st.invoke_act("guest".into(), 0);
    shot("home");
    for (i, n) in ["home", "goals", "train", "targets", "stats", "profile"].iter().enumerate().skip(1) {
        st.invoke_tab(i as i32);
        shot(n);
    }
    st.invoke_nav("settings".into());
    shot("settings");
    st.invoke_nav("reminders".into());
    shot("reminders");
    st.invoke_tab(1);
    st.invoke_nav("detail".into());
    shot("detail");
    st.invoke_tab(0);
    st.invoke_act("sheet-journal".into(), 0);
    shot("sheet-journal");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_tab(2);
    st.invoke_act("sheet-plans".into(), 0);
    shot("sheet-plans");
    st.invoke_act("plan-add".into(), 0);
    shot("train-planned");
    st.invoke_nav("library".into());
    shot("library");
    st.invoke_act("lib-open".into(), 2);
    shot("exercise");
    st.invoke_back();
    st.invoke_back();
    st.invoke_act("routine-edit".into(), 0);
    shot("sheet-routine");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_act("day-open".into(), 2);
    shot("sheet-day");
    st.invoke_act("day-set".into(), 0);
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_act("routine-new".into(), 0);
    st.invoke_act("re-add".into(), 0);
    shot("pick-library");
    st.invoke_act("lib-open".into(), 1);
    shot("pick-back");
    st.invoke_act("routine-save".into(), 0);
    shot("pick-save-empty-name");
    // ---- active workout ----
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_tab(2);
    let rid = st.get_train_today_id();
    st.invoke_act("wk-start".into(), rid);
    for n in 0..4 {
        for _ in 0..4 { st.invoke_act("wk-set".into(), n * 100 + 1); }
        st.invoke_act("wk-set".into(), n * 100 + 4);
    }
    st.invoke_act("wk-set".into(), 100 * 0 + 5);
    shot("workout-1");
    st.invoke_act("wk-finish".into(), 0);
    shot("summary-1");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_act("wk-start".into(), rid);
    st.invoke_act("wk-set".into(), 4);
    shot("workout-2-pr");
    st.invoke_act("wk-discard-ask".into(), 0);
    shot("discard");
}
