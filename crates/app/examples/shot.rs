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
    let h: u32 = std::env::var("SHOT_H").ok().and_then(|v| v.parse().ok()).unwrap_or(844);
    let (w, h) = (390u32, h);
    win.set_size(PhysicalSize::new(w, h));
    let ui = MainWindow::new().unwrap();
    ui.set_splash(false);
    lazboring::controller::start(&ui);
    ui.show().unwrap();
    let st = ui.global::<AppState>();
    let ms: u64 = std::env::var("SHOT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(900);
    let shot = |name: &str| {
        slint::platform::update_timers_and_animations();
        let mut buf = vec![slint::platform::software_renderer::PremultipliedRgbaColor::default(); (w * h) as usize];
        let _ = Rgb565Pixel::default();
        for _ in 0..3 {
            win.draw_if_needed(|r| { r.render(&mut buf, w as usize); });
            std::thread::sleep(std::time::Duration::from_millis(ms));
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
    if st.get_screen() == "setup" {
        st.set_u_name("Nilkons".into());
        st.set_u_age("25".into());
        st.set_u_ht("172".into());
        st.set_u_wt("70".into());
        shot("setup-1");
        st.invoke_act("u-next".into(), 0);
        shot("setup-2");
        st.invoke_act("u-next".into(), 0);
        st.invoke_act("u-inc".into(), 1);
        shot("setup-3");
        st.invoke_act("u-finish".into(), 0);
    }
    shot("home");
    for (i, n) in ["home", "goals", "train", "targets", "stats", "profile"].iter().enumerate().skip(1) {
        st.invoke_tab(i as i32);
        shot(n);
    }
    st.invoke_tab(4);
    st.invoke_act("stats-tab".into(), 1);
    shot("stats-discipline");
    st.set_shot_scroll(500.0);
    shot("stats-discipline-2");
    st.set_shot_scroll(0.0);
    st.invoke_act("stats-tab".into(), 2);
    shot("stats-records");
    st.invoke_act("stats-tab".into(), 0);
    st.invoke_tab(5);
    st.set_shot_scroll(620.0);
    shot("profile-2");
    st.set_shot_scroll(0.0);
    st.invoke_nav("settings".into());
    shot("settings");
    st.invoke_nav("reminders".into());
    shot("reminders");
    st.invoke_tab(1);
    st.invoke_nav("detail".into());
    shot("detail");
    st.invoke_tab(0);
    for n in ["sheet-height", "sheet-goal", "set-accent", "set-plan", "sheet-challenge", "sheet-target", "sheet-abandon", "sheet-share"] {
        st.invoke_act(n.into(), 0);
        shot(n);
        st.invoke_act("close-sheet".into(), 0);
    }
    st.invoke_act("route-open".into(), 0);
    shot("route");
    st.invoke_act("route-period".into(), 1);
    st.set_shot_scroll(560.0);
    shot("route-2");
    st.set_shot_scroll(0.0);
    st.invoke_back();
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
    // Today's routine, or the first starter routine on a rest day, so the flow works on any weekday.
    let rid = match st.get_train_today_id() { 0 => 1, id => id };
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
    // ---- step 4: history, body, calculators ----
    st.invoke_act("wk-discard-yes".into(), 0);
    st.invoke_tab(2);
    shot("train-tools");
    st.invoke_act("tool-history".into(), 0);
    shot("history");
    st.invoke_act("hist-open".into(), 0);
    shot("session");
    st.invoke_act("sess-del-ask".into(), 0);
    shot("sess-del");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_back();
    st.invoke_act("past-open".into(), 0);
    shot("sheet-past");
    st.invoke_act("past-pick".into(), 0);
    shot("session-past");
    st.invoke_back();
    st.invoke_back();
    st.invoke_act("tool-body".into(), 0);
    shot("body");
    st.invoke_act("body-pick".into(), 300);
    shot("body-picked");
    st.invoke_act("body-log-open".into(), 0);
    shot("sheet-body-log");
    st.invoke_act("body-adj".into(), -12);
    st.invoke_act("body-save".into(), 0);
    st.invoke_act("meas-open".into(), 1);
    shot("sheet-measure");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_act("body-goal-open".into(), 0);
    shot("sheet-body-goal");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_back();
    st.invoke_act("tool-plates".into(), 0);
    st.invoke_act("plate-step".into(), 12);
    shot("sheet-plates");
    st.invoke_act("plate-setup".into(), 0);
    shot("sheet-plate-setup");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_act("tool-orm".into(), 0);
    shot("sheet-onerm");
    st.invoke_act("orm-mode".into(), 1);
    shot("sheet-onerm-percent");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_act("set-unit".into(), 0);
    st.invoke_act("tool-plates".into(), 0);
    shot("sheet-plates-lb");
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_nav("settings".into());
    shot("settings-training");
    st.set_shot_scroll(640.0);
    shot("settings-training-scrolled");
    st.set_shot_scroll(0.0);
    st.invoke_act("set-unit".into(), 0); // back to kg
    // training stats, Stats tab card, Home card
    st.invoke_act("tool-trainstats".into(), 0);
    shot("trainstats");
    st.invoke_nav("progress".into());
    shot("stats-training");
    st.invoke_nav("home".into());
    st.set_shot_scroll(1200.0);
    shot("home-train");
    st.set_shot_scroll(0.0);
    // effort module off hides the RIR column in a live workout
    st.invoke_act("wk-start".into(), rid);
    st.invoke_act("set-mod-effort".into(), 0);
    shot("workout-no-effort");
    st.invoke_act("set-mod-effort".into(), 0);
    st.invoke_act("wk-discard-ask".into(), 0);
    st.invoke_act("wk-discard-yes".into(), 0);
    st.invoke_act("set-wrem".into(), 0);
    shot("sheet-workout-reminder");
}
