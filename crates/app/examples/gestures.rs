//! Headless gesture check (development only): drives the UI with synthetic touches.
//!   LAZBORING_DATA=/tmp/lz-gestures cargo run -p lazboring --example gestures
//! Use a fresh data folder each run. With a path argument it also writes the frame before the hold.
use lazboring::{AppState, MainWindow};
use slint::platform::{
    software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType},
    PointerEventButton, WindowEvent,
};
use slint::{ComponentHandle, LogicalPosition, Model, PhysicalSize};
use std::{cell::RefCell, rc::Rc, time::Duration};

const W: usize = 390;
const H: usize = 844;

struct P(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

struct Driver {
    win: Rc<MinimalSoftwareWindow>,
    buf: RefCell<Vec<PremultipliedRgbaColor>>,
}

impl Driver {
    fn run(&self, ms: u64) -> Vec<PremultipliedRgbaColor> {
        for _ in 0..(ms / 16).max(1) {
            std::thread::sleep(Duration::from_millis(16));
            slint::platform::update_timers_and_animations();
            self.win.request_redraw();
            self.win.draw_if_needed(|r| {
                r.render(&mut self.buf.borrow_mut(), W);
            });
        }
        self.buf.borrow().clone()
    }
    fn send(&self, e: WindowEvent) {
        self.win.dispatch_event(e);
    }
    fn moved(&self, x: f32, y: f32) {
        self.send(WindowEvent::PointerMoved { position: LogicalPosition::new(x, y) });
    }
    fn press(&self, x: f32, y: f32) {
        self.moved(x, y);
        self.send(WindowEvent::PointerPressed { position: LogicalPosition::new(x, y), button: PointerEventButton::Left });
    }
    fn release(&self, x: f32, y: f32) {
        self.send(WindowEvent::PointerReleased { position: LogicalPosition::new(x, y), button: PointerEventButton::Left });
        self.send(WindowEvent::PointerExited);
    }
    fn drag(&self, from: (f32, f32), to: (f32, f32)) {
        self.press(from.0, from.1);
        for i in 1..=10 {
            let k = i as f32 / 10.0;
            self.moved(from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k);
            self.run(16);
        }
        self.release(to.0, to.1);
        self.run(700);
    }
}

fn main() {
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(win.clone()))).unwrap();
    win.set_size(PhysicalSize::new(W as u32, H as u32));
    let ui = MainWindow::new().unwrap();
    ui.set_splash(false);
    lazboring::controller::start(&ui);
    ui.show().unwrap();
    let st = ui.global::<AppState>();
    let d = Driver { win, buf: RefCell::new(vec![PremultipliedRgbaColor::default(); W * H]) };
    let mut fails = 0;
    let mut check = |name: &str, ok: bool, got: String| {
        println!("{} {name} ({got})", if ok { "PASS" } else { "FAIL" });
        if !ok {
            fails += 1;
        }
    };

    d.run(200);
    st.invoke_act("guest".into(), 0);
    if st.get_screen() == "setup" {
        st.set_u_name("Nilkons".into());
        st.set_u_age("25".into());
        st.set_u_ht("172".into());
        st.set_u_wt("70".into());
        st.invoke_act("u-next".into(), 0);
        st.invoke_act("u-next".into(), 0);
        st.invoke_act("u-finish".into(), 0);
    }
    d.run(900);
    // the four Home shortcuts, tapped in the middle of each card
    for (name, x, screen, sheet) in [
        ("Water", 55.0, "progress", ""),
        ("Route", 141.0, "route", ""),
        ("Training", 234.0, "train", ""),
        ("Journal", 330.0, "home", "journal"),
    ] {
        d.press(x, 468.0);
        d.run(32);
        d.release(x, 468.0);
        d.run(700);
        let got = format!("screen={} sheet={}", st.get_screen(), st.get_sheet());
        check(&format!("{name} shortcut opens"), st.get_screen() == screen && st.get_sheet() == sheet, got);
        st.invoke_act("close-sheet".into(), 0);
        st.invoke_tab(0);
        d.run(900);
    }
    // press and hold on the step button
    // simulated sensors may already be counting at launch, so compare with the state before
    let before = st.get_tracking();
    d.press(195.0, 384.0);
    d.run(16);
    d.release(195.0, 384.0);
    d.run(700);
    check("a short tap does not toggle counting", st.get_tracking() == before, st.get_tracking().to_string());
    d.press(195.0, 384.0);
    d.run(1100);
    d.release(195.0, 384.0);
    d.run(700);
    check("holding toggles counting", st.get_tracking() != before, st.get_tracking().to_string());
    d.drag((320.0, 420.0), (80.0, 425.0));
    check("swipe left goes to Goals", st.get_screen() == "challenges", st.get_screen().to_string());
    d.drag((80.0, 420.0), (320.0, 425.0));
    check("swipe right goes back to Home", st.get_screen() == "home", st.get_screen().to_string());
    d.drag((200.0, 600.0), (205.0, 300.0));
    check("vertical scroll keeps the tab", st.get_screen() == "home", st.get_screen().to_string());

    st.invoke_nav("settings".into());
    d.run(900);
    d.drag((5.0, 420.0), (200.0, 422.0));
    check("edge swipe goes back", st.get_screen() == "home", st.get_screen().to_string());

    st.invoke_tab(3);
    st.invoke_act("sheet-target".into(), 0);
    d.run(900);
    // top of the sheet: first run of sheet-coloured rows (#212124) near the left edge
    let img = d.run(16);
    let is_sheet = |y: usize| { let p = img[y * W + 8]; (p.red, p.green, p.blue) == (33, 33, 36) };
    let top = (60..H - 40).find(|&y| (y..y + 30).all(is_sheet)).unwrap_or(H - 1);
    // column 8 starts inside the rounded corner, a little below the real top edge
    let handle = top as f32 - 11.0 + 11.0;
    d.drag((195.0, handle), (195.0, handle + 250.0));
    check("dragging the handle closes the sheet", st.get_sheet() == "", format!("sheet='{}' handle={handle}", st.get_sheet()));

    // hold-to-complete: tick every rule, then look for the orange button
    st.invoke_act("close-sheet".into(), 0);
    st.invoke_tab(0);
    d.run(900);
    for i in 0..st.get_rules().row_count() {
        st.invoke_act("rule-toggle".into(), i as i32);
    }
    d.run(900);
    check("all rules ticked", st.get_complete_enabled(), st.get_complete_label().to_string());
    let orange = |img: &[PremultipliedRgbaColor], y: usize| {
        let p = img[y * W + 60];
        p.red > 230 && p.green > 90 && p.green < 160 && p.blue < 80
    };
    // scroll the orange "Start counting steps" button off screen, it is not the one under test
    for _ in 0..2 {
        d.drag((200.0, 600.0), (200.0, 380.0));
        d.run(900);
    }
    let mut found = None;
    'scroll: for _n in 0..12 {
        let img = d.run(100);
        if let Ok(dir) = std::env::var("DUMP") {
            let raw: Vec<u8> = img.iter().flat_map(|p| [p.red, p.green, p.blue, p.alpha]).collect();
            std::fs::write(format!("{dir}/f{_n:02}.rgba"), raw).unwrap();
        }
        for y in 80..700 {
            if (y..y + 40).all(|y| orange(&img, y)) {
                found = Some((y + 20, img));
                break 'scroll;
            }
        }
        d.drag((200.0, 600.0), (200.0, 380.0));
        d.run(900);
    }
    match found {
        Some((y, img)) => {
            if let Some(path) = std::env::args().nth(1) {
                let raw: Vec<u8> = img.iter().flat_map(|p| [p.red, p.green, p.blue, p.alpha]).collect();
                std::fs::write(path, raw).unwrap();
            }
            d.press(195.0, y as f32);
            d.run(150);
            d.release(195.0, y as f32);
            d.run(300);
            check("a short tap does not complete the day", st.get_complete_enabled(), st.get_complete_label().to_string());
            d.press(195.0, y as f32);
            d.run(1100);
            d.release(195.0, y as f32);
            d.run(300);
            check("holding completes the day", !st.get_complete_enabled(), st.get_complete_label().to_string());
        }
        None => {
            if let Some(path) = std::env::args().nth(1) {
                let raw: Vec<u8> = d.run(100).iter().flat_map(|p| [p.red, p.green, p.blue, p.alpha]).collect();
                std::fs::write(path, raw).unwrap();
            }
            check("find the hold button", false, "not found".into())
        }
    }
    // scrubbing the trend graph must not change the tab (quick drag, and press-and-hold then drag)
    st.invoke_act("stats-open".into(), 1);
    let img = d.run(900);
    let line = (100..760).rev().find(|&y| { let p = img[y * W + 100]; p.red > 230 && p.green > 90 && p.green < 160 && p.blue < 80 });
    match line {
        Some(y) => {
            let y = y as f32 - 30.0;
            d.drag((300.0, y), (80.0, y));
            check("quick graph scrub keeps the tab", st.get_screen() == "progress", format!("{} y={y}", st.get_screen()));
            st.invoke_act("stats-open".into(), 1);
            d.press(80.0, y);
            d.run(300);
            for i in 1..=10 {
                d.moved(80.0 + 22.0 * i as f32, y);
                d.run(16);
            }
            d.release(300.0, y);
            d.run(500);
            check("slow graph scrub keeps the tab", st.get_screen() == "progress", st.get_screen().to_string());
        }
        None => check("find the trend graph", false, "not found".into()),
    }
    std::process::exit(if fails == 0 { 0 } else { 1 });
}
