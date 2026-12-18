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
    shot("welcome");
    st.invoke_act("start".into(), 0);
    shot("home");
    for (i, n) in ["home", "goals", "targets", "stats", "profile"].iter().enumerate().skip(1) {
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
}
