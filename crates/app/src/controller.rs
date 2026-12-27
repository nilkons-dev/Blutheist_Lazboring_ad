//! Glue between the pure `lazboring-core` engine, the platform layer and the Slint UI.
//!
//! The UI is purely declarative: this controller owns all state, handles every
//! intent coming from `AppState.act(...)` and pushes fresh view-models back.

use crate::platform::{self, Platform};
use crate::*;
use slint::{Model, Color, ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::sync::atomic::AtomicBool;
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc, Mutex,
    },
    time::Duration,
};
use lazboring_core::{auth, 
    clock::{self, Now},
    engine::{DayOutcome, Engine, Period},
    format::{initial, parse_hm, thousands, time_12h},
    model::*,
    fusion::Fusion,
    vehicle::Vehicle,
    storage,
};

const TABS: [&str; 6] = ["home", "challenges", "train", "targets", "progress", "profile"];
const PLANS: [u32; 4] = [7, 30, 90, 0];
const EXPLORE: [&str; 5] = ["Wake up early", "Digital detox", "10,000 steps", "No sugar", "Read every day"];
const EXPLORE_DESC: [&str; 5] = [
    "Rise before 6:30 every day",
    "No social media until noon",
    "Hit the step goal daily",
    "Cut added sugar for 14 days",
    "At least 20 pages, no skips",
];

const PRIVACY: &str = "Lazboring keeps everything on this device. There are no accounts, no servers and no analytics. Step and GPS data fills your activity card and your daily route map. Both stay on this phone and are never uploaded; you can delete a day's route from the route card.";
const TERMS: &str = "Lazboring is a personal habit tracker provided as is. It is not medical advice. Keep moving at a pace that is safe for you.";

/// Monotonic milliseconds for vehicle timing.
fn millis() -> i64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as i64 + 1_000_000
}

/// State shared with the sensor threads.
#[derive(Default)]
struct Shared {
    fusion: Mutex<Fusion>,
    walk: Mutex<lazboring_core::walk::WalkCheck>,
    /// Vehicle change made on the sensor thread, waiting to be shown.
    vehicle_change: Mutex<Option<bool>>,
    vehicle_at: std::sync::atomic::AtomicI64,
    /// Set when the notification paused or resumed; the timer redraws the screen.
    control_changed: std::sync::atomic::AtomicBool,
    resumed: std::sync::atomic::AtomicBool,
    track: Mutex<lazboring_core::route::Track>,
    gps: Mutex<lazboring_core::route::GpsStats>,
    /// Events from other threads, saved by the next timer tick.
    events: Mutex<Vec<String>>,
    vehicle: Mutex<Vehicle>,
    /// Bike distance waiting to be added, in millionths of a kilometre.
    micro_km: AtomicU64,
}

mod body;
mod history;
mod session;
mod stats;
mod tools;
mod train;

pub struct Ctrl {
    ui: slint::Weak<MainWindow>,
    eng: Engine,
    plat: Box<dyn Platform>,
    path: PathBuf,
    stack: Vec<String>,
    screen: String,
    shared: Arc<Shared>,
    tracking: bool,
    /// Start counting as soon as the activity permission is granted.
    awaiting_permission: bool,
    step_error: String,
    /// Longest wait between two timer ticks while counting (diagnostics).
    last_tick: i64,
    longest_gap: i64,
    diag_age: u32,
    /// GPS running for vehicle detection (not a bike ride).
    vehicle_gps: bool,
    /// Steps added to the day total since counting started (for diagnostics).
    added: u32,
    watch: lazboring_core::events::Watch,
    gps_off: bool,
    riding: bool,
    /// How many saved days before the newest one the route card shows.
    route_back: usize,
    period: usize,
    bar_sel: Option<usize>,
    trend_sel: usize,
    ch_tab: usize,
    tg_filter: usize,
    cl_days: u32,
    cat: usize,
    minutes: u32,
    mood: usize,
    height_edit: u32,
    goal_edit: u32,
    exit_armed: Option<std::time::Instant>,
    last_fired: Option<(String, u32)>,
    tr: train::TrainUi,
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// Updates `cur` in place when the row count is unchanged, so the UI keeps its row items
/// and toggles, check marks and progress bars animate instead of being rebuilt.
fn sync<T: Clone + PartialEq + 'static>(cur: ModelRc<T>, v: Vec<T>) -> ModelRc<T> {
    if cur.row_count() == v.len() {
        if let Some(m) = cur.as_any().downcast_ref::<VecModel<T>>() {
            for (i, x) in v.into_iter().enumerate() {
                if m.row_data(i).as_ref() != Some(&x) {
                    m.set_row_data(i, x);
                }
            }
            return cur;
        }
    }
    model(v)
}

fn ss(s: impl AsRef<str>) -> SharedString {
    SharedString::from(s.as_ref())
}

fn hex(c: &str) -> Color {
    let v = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0xD9702D);
    Color::from_rgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn pair(l: &str, v: impl AsRef<str>, s: &str) -> Pair {
    Pair { label: ss(l), value: ss(v), sub: ss(s) }
}

fn field(st: &AppState, k: usize) -> SharedString {
    match k {
        0 => st.get_a_id(),
        1 => st.get_a_user(),
        2 => st.get_a_email(),
        _ => st.get_a_pw(),
    }
}

fn set_error(st: &AppState, k: usize, e: &str) {
    match k {
        0 => st.set_e_id(ss(e)),
        1 => st.set_e_user(ss(e)),
        2 => st.set_e_email(ss(e)),
        _ => st.set_e_pw(ss(e)),
    }
}

fn add_vehicle_metres(sh: &Shared, metres: f64) {
    if metres > 0.0 {
        sh.micro_km.fetch_add((metres * 1000.0) as u64, Relaxed);
    }
}

/// A log line, stamped with the time and the steps counted so far.
fn stamp(counted: u32, what: &str) -> String {
    let now = clock::now();
    format!("{} {:02}:{:02}:{:02} [{counted}] {what}", &now.date.iso()[5..], now.hour, now.minute, now.second)
}

/// 0 asks, 1 pauses, 2 resumes. Returns true while counting is paused.
/// Runs on any thread, so it works while the screen timer is stopped.
fn step_control(sh: &Shared, journal: &std::path::Path, command: i32) -> bool {
    if command == 2 && sh.fusion.lock().unwrap().held {
        sh.vehicle.lock().unwrap().resume();
        sh.fusion.lock().unwrap().held = false;
        *sh.vehicle_change.lock().unwrap() = None;
    }
    let mut f = sh.fusion.lock().unwrap();
    if command != 0 {
        if f.checkpoint.paused != (command == 1) {
            let what = if command == 1 { "Notification: Pause" } else { "Notification: Resume" };
            sh.events.lock().unwrap().push(stamp(f.totals().0, what));
        }
        f.checkpoint.paused = command == 1;
        // Written at once, so the choice survives the process being killed.
        let _ = lazboring_core::journal::write(journal, &f.snapshot());
        sh.control_changed.store(true, Relaxed);
    }
    f.checkpoint.paused || f.held
}

/// Read after the window has closed.
static COUNTING: AtomicBool = AtomicBool::new(false);
type Saver = Box<dyn Fn() + Send>;
static SAVER: Mutex<Option<Saver>> = Mutex::new(None);

pub fn counting() -> bool {
    COUNTING.load(Relaxed)
}

/// Writes the uncollected steps and the route that are still only in memory.
pub fn save_before_restart() {
    if let Some(save) = SAVER.lock().unwrap().as_ref() {
        save();
    }
}

pub fn start(ui: &MainWindow) {
    let plat = platform::current();
    let dir = plat.data_dir();
    let path = dir.join("state.json");
    let loaded = storage::load(&path);
    // The welcome screen is shown exactly once: either the save says it was completed, or the
    // separate marker file does (that one survives even if state.json is lost or damaged).
    let onboarded = loaded.as_ref().is_some_and(|s| s.onb) || storage::is_onboarded(&dir);
    let mut eng = Engine::new(loaded.unwrap_or_default());
    if onboarded && !eng.s.onb {
        eng.start_challenge("", &clock::now());
        eng.s.demo = false;
    }
    let screen = if !storage::is_signed_in(&dir) {
        "login"
    } else if onboarded {
        "home"
    } else {
        "login"
    };
    let ctrl = Rc::new(RefCell::new(Ctrl {
        ui: ui.as_weak(),
        eng,
        plat,
        path,
        stack: vec![],
        screen: screen.into(),
        shared: Arc::new(Shared::default()),
        tracking: false,
        awaiting_permission: false,
        step_error: String::new(),
        diag_age: 0,
        last_tick: 0,
        longest_gap: 0,
        vehicle_gps: false,
        added: 0,
        watch: Default::default(),
        gps_off: false,
        riding: false,
        route_back: 0,
        period: 2,
        bar_sel: None,
        trend_sel: 13,
        ch_tab: 0,
        tg_filter: 0,
        cl_days: 30,
        cat: 0,
        minutes: 540,
        mood: 1,
        height_edit: 170,
        goal_edit: 10000,
        last_fired: None,
        exit_armed: None,
        tr: Default::default(),
    }));
    {
        let c = ctrl.borrow();
        let (sh, journal, routes) = (c.shared.clone(), c.journal_path(), c.routes_dir());
        let state = c.path.clone();
        *SAVER.lock().unwrap() = Some(Box::new(move || {
            sh.track.lock().unwrap().flush(&routes);
            let micro = sh.micro_km.swap(0, Relaxed);
            if micro > 0 {
                storage::add_vehicle_km(&state, &clock::now().date.iso(), micro as f64 / 1_000_000.0);
            }
            let f = sh.fusion.lock().unwrap();
            let _ = lazboring_core::journal::write(&journal, &f.snapshot());
        }));
    }

    {
        let mut c = ctrl.borrow_mut();
        let now = clock::now();
        let _ = c.eng.rollover(&now);
        c.eng.s.sg = if c.eng.s.sg == 0 { 10000 } else { c.eng.s.sg };
        // Tell the UI which screen to open; without this it stays on its default (welcome).
        let first = c.screen.clone();
        c.set_screen(&first);
        c.refresh_all();
    }

    let st = ui.global::<AppState>();
    {
        let c = ctrl.clone();
        st.on_nav(move |s| c.borrow_mut().nav(&s));
        let c = ctrl.clone();
        st.on_back(move || c.borrow_mut().back());
        let c = ctrl.clone();
        st.on_back_key(move || c.try_borrow_mut().map_or(true, |mut c| c.back_key()));
        let c = ctrl.clone();
        st.on_tab(move |i| c.borrow_mut().tab(i as usize));
        let c = ctrl.clone();
        st.on_act(move |n, i| {
            // A property-change callback can fire while the controller is busy; skip that one.
            if let Ok(mut c) = c.try_borrow_mut() {
                c.act(&n, i);
            }
        });
        let c = ctrl.clone();
        st.on_trend_select(move |f| c.borrow_mut().trend_select(f));
        let c = ctrl.clone();
        st.on_bar_select(move |f| c.borrow_mut().bar_select(f));
    }

    // One heartbeat per second: countdown, sensor totals, day rollover, reminders.
    let timer = Timer::default();
    let c = ctrl.clone();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), move || c.borrow_mut().tick());
    // Keep the timer alive for the lifetime of the app.
    std::mem::forget(timer);
}

impl Ctrl {
    // ------------------------------------------------------------------ helpers

    fn with_ui(&self, f: impl FnOnce(&MainWindow)) {
        if let Some(ui) = self.ui.upgrade() {
            f(&ui);
        }
    }

    fn save(&self) {
        let _ = storage::save(&self.path, &self.eng.s);
    }

    fn today(&self) -> clock::Date {
        clock::now().date
    }

    fn buzz(&self, ms: u32) {
        if self.eng.s.hap {
            self.plat.vibrate(ms);
        }
    }

    fn toast(&self, text: &str) {
        let text = text.to_string();
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_toast(ss(&text));
            st.set_toast_visible(true);
        });
        let weak = self.ui.clone();
        Timer::single_shot(Duration::from_millis(2200), move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<AppState>().set_toast_visible(false);
            }
        });
    }

    fn burst(&self) {
        let weak = self.ui.clone();
        self.with_ui(|ui| ui.global::<AppState>().set_burst(0));
        let w2 = weak.clone();
        Timer::single_shot(Duration::from_millis(40), move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<AppState>().set_burst(1);
            }
        });
        Timer::single_shot(Duration::from_millis(2100), move || {
            if let Some(ui) = w2.upgrade() {
                ui.global::<AppState>().set_burst(0);
            }
        });
    }

    fn open_sheet(&self, name: &str) {
        self.with_ui(|ui| ui.global::<AppState>().set_sheet(ss(name)));
    }

    // --------------------------------------------------------------- navigation

    fn set_screen(&mut self, s: &str) {
        self.screen = s.into();
        // Home and Login are roots; returning to an earlier screen drops what came after it.
        if s == "home" || s == "login" {
            self.stack.clear();
        } else if let Some(p) = self.stack.iter().rposition(|x| x == s) {
            self.stack.truncate(p);
        }
        let idx = TABS.iter().position(|t| *t == s);
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_screen(ss(s));
            st.set_show_tabs(idx.is_some());
            if let Some(i) = idx {
                st.set_tab_index(i as i32);
            }
            st.set_sheet(ss(""));
        });
    }

    fn nav(&mut self, s: &str) {
        if s == self.screen {
            return;
        }
        self.stack.push(self.screen.clone());
        self.set_screen(s);
        self.refresh_all();
    }

    /// System back. Returns false only when the app should close.
    fn back_key(&mut self) -> bool {
        let (mut sheet, mut mode) = (false, 0);
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            sheet = !st.get_sheet().is_empty();
            mode = st.get_a_mode();
        });
        if sheet {
            self.act("close-sheet", 0);
        } else if self.screen == "login" && mode != 0 {
            self.act("auth-mode", 0);
        } else if self.screen == "home" || self.screen == "login" {
            if self.exit_armed.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
                return false;
            }
            self.exit_armed = Some(std::time::Instant::now());
            self.toast("Press back again to exit");
        } else {
            self.back();
        }
        true
    }

    fn back(&mut self) {
        let prev = self.stack.pop().unwrap_or_else(|| "home".into());
        self.set_screen(&prev);
        // Leaving the exercise picker returns to the routine draft that asked for it.
        let picking = std::mem::take(&mut self.tr.lib_pick);
        self.refresh_all();
        if picking {
            self.reopen_editor();
        }
    }

    fn tab(&mut self, i: usize) {
        let s = TABS[i.min(5)];
        if s != self.screen {
            self.stack.push(self.screen.clone());
        }
        self.set_screen(s);
        self.refresh_all();
    }

    // ------------------------------------------------------------------ heartbeat

    fn tick(&mut self) {
        let now = clock::now();
        let ms = millis();
        let gap = if self.tracking && self.last_tick > 0 { (ms - self.last_tick) / 1000 } else { 0 };
        if self.tracking && self.last_tick > 0 {
            self.longest_gap = self.longest_gap.max(ms - self.last_tick);
        }
        self.last_tick = ms;
        // Before anything resumes: steps a killed process had not yet saved.
        if !self.shared.resumed.load(Relaxed) {
            self.recover_journal();
        }
        self.flush_old_steps(&now.date);
        self.watch_vehicle();
        if self.shared.control_changed.swap(false, Relaxed) {
            self.refresh_steps();
        }
        self.tick_workout();
        if let Some(out) = self.eng.rollover(&now) {
            self.after_day(out);
            self.save();
            self.refresh_all();
        }
        // Resume counting if the app was closed while it was on.
        if !self.shared.resumed.swap(true, Relaxed) && self.eng.s.step_checkpoint.is_some() {
            self.toggle_tracking();
        }
        if self.awaiting_permission && !self.tracking && self.plat.activity_allowed() {
            self.awaiting_permission = false;
            self.toggle_tracking();
        }
        self.diag_age += 1;
        if self.diag_age >= 5 {
            self.refresh_diagnostics();
            if self.screen == "home" {
                self.refresh_route();
            }
        }
        let (steps, checkpoint) = self.take_steps(&now.date.iso());
        // None means counting is off: a failed resume must not erase the saved one.
        let moved = checkpoint.is_some() && checkpoint != self.eng.s.step_checkpoint;
        if moved {
            self.eng.s.step_checkpoint = checkpoint;
        }
        let micro = self.shared.micro_km.swap(0, Relaxed);
        if steps > 0 || micro > 0 || moved {
            let today = now.date;
            let mut reached = false;
            if steps > 0 {
                reached = self.eng.add_steps(&today, steps);
                self.added += steps;
            }
            if micro > 0 {
                self.eng.activity(&today).bike += micro as f64 / 1_000_000.0;
            }
            if reached {
                self.buzz(60);
                self.burst();
                self.toast("Step goal reached 🎉");
            }
            self.save();
            self.refresh_steps();
        }
        COUNTING.store(self.tracking || self.riding, Relaxed);
        self.record_events(gap);
        let info = if self.tracking {
            let pace = self.shared.walk.lock().unwrap().pace(millis()).map_or(String::new(), |p| format!("Pace: {p}. "));
            format!("{pace}{}", self.shared.fusion.lock().unwrap().diagnostics())
        } else {
            String::new()
        };
        self.with_ui(|ui| ui.global::<AppState>().set_sensor_info(ss(&info)));
        let left = now.countdown_to_midnight();
        self.with_ui(|ui| ui.global::<AppState>().set_warn_countdown(ss(&left)));
        self.check_reminders(&now);
    }

    fn check_reminders(&mut self, now: &Now) {
        if !self.eng.s.rem || !self.eng.s.onb {
            return;
        }
        let key = (now.date.iso(), now.minutes_of_day());
        if self.last_fired.as_ref() == Some(&key) {
            return;
        }
        let due: Vec<String> = self
            .eng
            .s
            .reminders
            .iter()
            .filter(|r| r.on && parse_hm(&r.t) == Some(now.minutes_of_day()) && self.eng.s.train.reminder_due(&r.n, now.date))
            .map(|r| r.n.clone())
            .collect();
        if due.is_empty() {
            return;
        }
        self.last_fired = Some(key);
        for n in due {
            self.plat.notify("Lazboring", &n);
        }
        self.buzz(120);
    }

    fn after_day(&mut self, out: DayOutcome) {
        match out {
            DayOutcome::Completed(n) => {
                self.buzz(80);
                self.burst();
                self.toast(&format!("Day {n} complete 🔥"));
            }
            DayOutcome::Won(n) => {
                self.buzz(200);
                self.burst();
                let (t, b) = if self.eng.lifetime() {
                    (format!("{n}-day milestone!"), format!("You have kept every rule for {n} days. Keep the streak alive."))
                } else {
                    ("Challenge complete!".to_string(), format!("{n} days, every rule, every day. That is real discipline."))
                };
                self.with_ui(|ui| {
                    let st = ui.global::<AppState>();
                    st.set_win_title(ss(&t));
                    st.set_win_body(ss(&b));
                });
                self.open_sheet("win");
            }
            DayOutcome::StrictReset => {
                self.buzz(300);
                self.open_sheet("fail");
            }
            DayOutcome::Missed => {
                self.buzz(150);
                self.toast("Day missed — streak reset");
            }
        }
    }

    // ----------------------------------------------------------------- selections

    fn trend_select(&mut self, f: f32) {
        self.trend_sel = ((f * 13.0).round() as i32).clamp(0, 13) as usize;
        self.refresh_trend();
    }

    fn bar_select(&mut self, f: f32) {
        let n = self.eng.scores(self.period_enum()).len();
        if n == 0 {
            return;
        }
        let i = ((f * n as f32).floor() as i32).clamp(0, n as i32 - 1) as usize;
        self.bar_sel = Some(i);
        self.refresh_progress();
    }

    fn period_enum(&self) -> Period {
        match self.period {
            0 => Period::Week,
            1 => Period::Month,
            _ => Period::Days90,
        }
    }

    // ------------------------------------------------------------------- actions

    fn act(&mut self, name: &str, i: i32) {
        let idx = i.max(0) as usize;
        let today = self.today();
        match name {
            // sheets
            "close-sheet" => {
                self.tr.edit = None;
                self.open_sheet("");
            }
            "sheet-height" => {
                self.height_edit = self.eng.s.h;
                self.open_sheet("height");
            }
            "sheet-goal" | "set-goal" => {
                self.goal_edit = self.eng.s.sg;
                self.open_sheet("goal");
            }
            "goal-step" => self.goal_edit = (self.goal_edit as i32 + i).clamp(1_000, 40_000) as u32,
            "goal-save" => {
                self.eng.set_step_goal(&today, self.goal_edit);
                self.open_sheet("");
                self.toast("Step goal saved");
            }
            "set-accent" => self.open_sheet("accent"),
            "accent-pick" => {
                self.eng.s.acc = idx.min(ACCENTS.len() - 1);
                self.open_sheet("");
                self.toast(&format!("Accent: {}", ACCENT_NAMES[self.eng.s.acc]));
            }
            "set-plan" => {
                self.cl_days = self.eng.default_len();
                self.open_sheet("length");
            }
            "length-save" => {
                self.eng.s.dl = self.cl_days;
                self.open_sheet("");
                self.toast("Default length saved");
            }
            "set-reset" => self.open_sheet("reset"),
            "reset-yes" => {
                self.eng.reset_challenge();
                self.open_sheet("");
                self.toast("Challenge reset to Day 1");
            }
            "sheet-challenge" => {
                self.cl_days = self.eng.default_len();
                self.with_ui(|ui| ui.global::<AppState>().set_f_challenge(ss("")));
                self.open_sheet("challenge");
            }
            "sheet-target" => {
                self.cat = 0;
                self.minutes = 390;
                self.with_ui(|ui| ui.global::<AppState>().set_f_target(ss("")));
                self.open_sheet("target");
            }
            "sheet-reminder" => {
                self.minutes = 1290;
                self.with_ui(|ui| ui.global::<AppState>().set_f_reminder(ss("")));
                self.open_sheet("reminder");
            }
            "sheet-journal" => {
                self.mood = 1;
                self.with_ui(|ui| ui.global::<AppState>().set_f_journal(ss("")));
                self.open_sheet("journal");
            }
            "sheet-profile" => {
                let n = self.eng.s.name.clone();
                self.with_ui(|ui| ui.global::<AppState>().set_f_profile(ss(&n)));
                self.open_sheet("profile");
            }
            "sheet-share" => self.open_sheet("share"),
            "sheet-abandon" => self.open_sheet("abandon"),

            // login: only Guest is live; Google and accounts are added later.
            "auth-mode" => self.with_ui(|ui| {
                let st = ui.global::<AppState>();
                st.set_a_mode(i);
                st.set_a_pw(ss(""));
                st.set_a_show(false);
                st.set_a_strength(0);
                st.set_a_suggest(ss(""));
                for k in 0..4 {
                    set_error(&st, k, "");
                }
            }),
            "auth-edit" => self.with_ui(|ui| {
                let st = ui.global::<AppState>();
                let v = field(&st, idx);
                set_error(&st, idx, "");
                if idx == 3 {
                    st.set_a_strength(auth::strength(&v));
                } else if idx != 1 {
                    st.set_a_suggest(ss(auth::suggest(&v).unwrap_or_default()));
                }
            }),
            "auth-blur" => self.with_ui(|ui| {
                let st = ui.global::<AppState>();
                let v = field(&st, idx);
                if !v.is_empty() {
                    set_error(&st, idx, auth::check(idx, &v, st.get_a_mode() == 1));
                }
            }),
            "auth-suggest" => self.with_ui(|ui| {
                let st = ui.global::<AppState>();
                let v = st.get_a_suggest();
                let k = if st.get_a_mode() == 0 { 0 } else { 2 };
                if k == 0 { st.set_a_id(v) } else { st.set_a_email(v) }
                set_error(&st, k, "");
                st.set_a_suggest(ss(""));
            }),
            "auth-submit" => {
                let ok = self.with_ui_get(|st| {
                    let mode = st.get_a_mode();
                    let fields: &[usize] = match mode { 0 => &[0, 3], 1 => &[1, 2, 3], _ => &[2] };
                    let mut ok = true;
                    for &k in fields {
                        let e = auth::check(k, &field(st, k), mode == 1);
                        set_error(st, k, e);
                        ok &= e.is_empty();
                    }
                    ok
                });
                if ok {
                    self.with_ui(|ui| ui.global::<AppState>().set_a_pw(ss("")));
                    self.toast("Accounts aren’t connected yet — use Guest");
                }
            }
            "google" => self.toast("Google sign-in is coming soon"),
            "legal" => self.toast("This page isn’t ready yet"),
            "guest" => {
                let Some(dir) = self.path.parent().map(|d| d.to_path_buf()) else { return };
                storage::set_guest(&dir);
                self.stack.clear();
                if !self.eng.s.onb {
                    let plan = self.with_ui_get(|st| st.get_a_plan());
                    self.eng.s.plan = PLANS[plan.clamp(0, 3) as usize];
                    self.eng.start_challenge("", &clock::now());
                    self.eng.s.demo = false;
                    storage::set_onboarded(&dir, true);
                    self.plat.request_notification_permission();
                    self.toast("Day 1 — let's go");
                }
                self.set_screen("home");
            }

            // rules / day
            "rule-toggle" => {
                self.eng.toggle_rule(idx);
                self.buzz(20);
            }
            "rule-add" => {
                let t = self.with_ui_get(|st| st.get_f_rule().to_string());
                if self.eng.add_rule(&t) {
                    self.with_ui(|ui| ui.global::<AppState>().set_f_rule(ss("")));
                } else {
                    self.toast("Type a rule first");
                }
            }
            "rule-delete" => self.eng.remove_rule(idx),
            "complete-day" => {
                if self.eng.all_done() {
                    let out = self.eng.end_day();
                    self.after_day(out);
                }
            }
            "demo-end" => {
                let out = self.eng.end_day();
                self.after_day(out);
            }

            // activity
            "track-toggle" => self.toggle_tracking(),
            "diag-refresh" => self.refresh_diagnostics(),
            "diag-save" => {
                let text = self.diagnostics_text();
                let msg = if self.plat.save_report(&text) { "Saved sensor_diagnostics.txt to Downloads" } else { "Could not save the file: use Share" };
                self.toast(msg);
            }
            "diag-share" => {
                let text = self.diagnostics_text();
                if !self.plat.share_text(&text) {
                    self.toast("Sharing is not available");
                }
            }
            "ride-toggle" => self.toggle_ride(),
            "location-settings" => self.plat.open_location_settings(),
            "route-older" => {
                self.route_back += 1;
                self.refresh_route();
            }
            "route-newer" => {
                self.route_back = self.route_back.saturating_sub(1);
                self.refresh_route();
            }
            "route-delete" => self.delete_route(),
            "floor" => {
                let a = self.eng.activity(&today);
                a.floors = (a.floors as i32 + i).max(0) as u32;
            }
            "height-step" => self.height_edit = (self.height_edit as i32 + i).clamp(100, 230) as u32,
            "height-save" => {
                self.eng.s.h = self.height_edit;
                self.open_sheet("");
                self.toast("Height saved");
            }

            // challenges
            "challenges-tab" => self.ch_tab = idx.min(1),
            "cl" => self.cl_days = i.max(1) as u32,
            "challenge-save" => {
                let t = self.with_ui_get(|st| st.get_f_challenge().to_string());
                if self.eng.add_challenge(&t, self.cl_days) {
                    self.open_sheet("");
                    self.toast("Challenge created");
                } else {
                    self.toast("Give it a name");
                }
            }
            "challenge-check" => {
                if let Some((n, d)) = self.eng.toggle_challenge(idx) {
                    self.buzz(30);
                    self.toast(&format!("{n}: day {d}"));
                }
            }
            "explore-join" => {
                let n = EXPLORE.get(idx).copied().unwrap_or("Challenge");
                if self.eng.s.challenges.iter().any(|c| c.n == n) {
                    self.toast("Already joined");
                } else {
                    self.eng.join_challenge(n);
                    self.toast(&format!("Joined {n}"));
                }
            }

            // targets
            "targets-filter" => self.tg_filter = idx.min(2),
            "cat" => self.cat = idx.min(3),
            "tm" => self.minutes = ((self.minutes as i32 + i).rem_euclid(1440)) as u32,
            "target-save" => {
                let t = self.with_ui_get(|st| st.get_f_target().to_string());
                if self.eng.add_target(&t, CATEGORIES[self.cat], self.minutes) {
                    self.open_sheet("");
                    self.toast("Target added");
                } else {
                    self.toast("Give it a name");
                }
            }
            "target-toggle" => {
                self.eng.toggle_target(idx);
                self.buzz(20);
            }
            "target-delete" => self.eng.remove_target(idx),

            // progress
            "period" => {
                self.period = idx.min(2);
                self.bar_sel = None;
            }
            "heat-cell" => {
                let n = self.eng.heatmap_offset() as usize + idx + 1;
                let log = &self.eng.s.log;
                let msg = if n <= log.len() {
                    if log[n - 1] > 0 { format!("Day {n}: {}%", log[n - 1]) } else { format!("Day {n}: missed") }
                } else if n == log.len() + 1 {
                    format!("Day {n}: today")
                } else {
                    format!("Day {n}: upcoming")
                };
                self.toast(&msg);
            }

            // journal / profile
            "mood" => self.mood = idx.min(3),
            "journal-save" => {
                let t = self.with_ui_get(|st| st.get_f_journal().to_string());
                if self.eng.add_journal(self.mood, &t) {
                    self.open_sheet("");
                    self.toast("Saved");
                } else {
                    self.toast("Write something first");
                }
            }
            "profile-save" => {
                let t = self.with_ui_get(|st| st.get_f_profile().to_string());
                let t = t.trim();
                if !t.is_empty() {
                    self.eng.s.name = t.chars().take(18).collect();
                }
                self.open_sheet("");
            }
            "badge" => {
                let d = [7, 30, 90, 180, 365].get(idx).copied().unwrap_or(7);
                let msg = if self.eng.s.best >= d { format!("{d}-day badge unlocked") } else { format!("Reach {d} days to unlock") };
                self.toast(&msg);
            }
            "share-go" => {
                let text = self.eng.share_text();
                if !self.plat.share_text(&text) {
                    let copied = self.plat.copy_text(&text);
                    self.toast(if copied { "Copied to clipboard" } else { "Sharing is not available here" });
                }
                self.open_sheet("");
            }
            "logout" => {
                // Back to the login page; the data on the phone stays.
                if let Some(dir) = self.path.parent() {
                    storage::clear_guest(dir);
                }
                self.stack.clear();
                self.set_screen("login");
            }
            "abandon-yes" => {
                self.eng.reset_challenge();
                self.eng.s.onb = false;
                if let Some(dir) = self.path.parent() {
                    storage::set_onboarded(dir, false);
                }
                self.stack.clear();
                self.set_screen("login");
            }

            // reminders
            "reminder-toggle" => {
                if let Some(r) = self.eng.s.reminders.get_mut(idx) {
                    r.on = !r.on;
                }
            }
            "reminder-delete" => {
                if idx < self.eng.s.reminders.len() {
                    self.eng.s.reminders.remove(idx);
                }
            }
            "reminder-save" => {
                let t = self.with_ui_get(|st| st.get_f_reminder().to_string());
                self.eng.add_reminder(&t, self.minutes);
                self.plat.request_notification_permission();
                self.open_sheet("");
                self.toast("Reminder added");
            }

            // settings rows
            "set-rem" => {
                self.eng.s.rem = !self.eng.s.rem;
                if self.eng.s.rem {
                    self.plat.request_notification_permission();
                }
            }
            "set-hap" => self.eng.s.hap = !self.eng.s.hap,
            "set-sync" => self.eng.s.sync = !self.eng.s.sync,
            "set-strict" => self.eng.s.strict = !self.eng.s.strict,
            "set-height" => {
                self.height_edit = self.eng.s.h;
                self.open_sheet("height");
            }
            "set-reminders" => {
                self.nav("reminders");
            }
            "set-export" => {
                let json = self.eng.export_json();
                let ok = self.plat.copy_text(&json);
                self.toast(if ok { "Data copied to clipboard" } else { "Export is not available here" });
            }
            "set-privacy" | "set-terms" => {
                let (t, b) = if name == "set-privacy" { ("Privacy", PRIVACY) } else { ("Terms", TERMS) };
                self.with_ui(|ui| {
                    let st = ui.global::<AppState>();
                    st.set_legal_title(ss(t));
                    st.set_legal_body(ss(b));
                });
                self.open_sheet("legal");
            }
            _ => {
                if !self.train_act(name, i) {
                    return;
                }
            }
        }
        self.save();
        self.refresh_all();
    }

    fn with_ui_get<R: Default>(&self, f: impl FnOnce(&AppState) -> R) -> R {
        match self.ui.upgrade() {
            Some(ui) => f(&ui.global::<AppState>()),
            None => R::default(),
        }
    }

    // ----------------------------------------------------------------- sensors

    fn watch_vehicle(&mut self) {
        if !self.tracking || self.riding {
            return;
        }
        // The sensor thread pauses and resumes; this only tells the user.
        if let Some(inside) = self.shared.vehicle_change.lock().unwrap().take() {
            let msg = if inside { "Vehicle detected: steps paused. Tap the step button to resume." } else { "Walking again: steps resumed" };
            self.plat.notify("Lazboring", msg);
            self.toast(msg);
            self.plat.refresh_notification();
        }
        // Never prompts: without location permission detection stays off.
        if !self.vehicle_gps && self.plat.has_location() {
            self.vehicle_gps = self.plat.start_gps(self.gps_sink()).is_ok();
            // Location may have been granted after the service started: add that type.
            if self.vehicle_gps {
                self.plat.keep_alive(true);
            }
        }
    }

    /// Vehicle detection, the walk check and the day's route all read the same fixes.
    fn gps_sink(&self) -> platform::GpsSink {
        let sh = self.shared.clone();
        let dir = self.routes_dir();
        *sh.gps.lock().unwrap() = Default::default();
        Arc::new(move |lat, lon, acc, t| {
            sh.gps.lock().unwrap().note(acc, millis());
            sh.vehicle.lock().unwrap().on_fix(lat, lon, acc, millis());
            sh.walk.lock().unwrap().on_fix(lat, lon, acc, millis());
            let (vehicle, recording) = {
                let f = sh.fusion.lock().unwrap();
                (f.held || f.riding, f.riding || !f.checkpoint.paused)
            };
            let mut track = sh.track.lock().unwrap();
            track.open(&dir, &clock::now().date.iso());
            if !recording {
                track.interrupt();
                return;
            }
            add_vehicle_metres(&sh, track.on_fix(lat, lon, acc, t, vehicle));
            // Written from the GPS callback, which runs even while the screen timer does not.
            if track.due(millis()) {
                track.flush(&dir);
            }
        })
    }

    fn stop_vehicle_gps(&mut self) {
        if self.vehicle_gps {
            self.plat.stop_gps();
            self.vehicle_gps = false;
        }
        let dir = self.routes_dir();
        let mut track = self.shared.track.lock().unwrap();
        track.flush(&dir);
        track.interrupt();
    }

    fn reset_vehicle(&mut self) {
        // A vehicle ride started by hand keeps GPS and its route going.
        if !self.riding {
            self.stop_vehicle_gps();
        }
        *self.shared.walk.lock().unwrap() = Default::default();
        *self.shared.vehicle.lock().unwrap() = Vehicle::default();
        *self.shared.vehicle_change.lock().unwrap() = None;
        self.shared.fusion.lock().unwrap().held = false;
    }

    /// Credit a finished day before the rollover closes it.
    fn flush_old_steps(&mut self, today: &lazboring_core::clock::Date) {
        let closed = {
            let mut f = self.shared.fusion.lock().unwrap();
            if self.tracking {
                f.set_day(&today.iso());
            }
            f.take_closed()
        };
        let Some((day, n)) = closed else { return };
        if let Some(date) = lazboring_core::clock::Date::parse_iso(&day) {
            // Never go back: that would wipe the newer day's activity.
            if self.eng.s.act.date <= day {
                self.eng.add_steps(&date, n);
                self.save();
            }
        }
    }

    /// Steps waiting to be added and the checkpoint that matches them.
    fn take_steps(&self, day: &str) -> (u32, Option<lazboring_core::fusion::Checkpoint>) {
        let mut f = self.shared.fusion.lock().unwrap();
        if !self.tracking {
            return (f.take(), None);
        }
        f.set_day(day);
        (f.take(), Some(f.checkpoint.clone()))
    }

    fn journal_path(&self) -> std::path::PathBuf {
        self.path.with_file_name("steps.journal")
    }

    fn recover_journal(&mut self) {
        let path = self.journal_path();
        if let Some(j) = lazboring_core::journal::read(&path) {
            if lazboring_core::journal::apply(&mut self.eng, j) {
                self.save();
                self.refresh_steps();
            }
        }
        let _ = std::fs::remove_file(path);
    }

    fn toggle_tracking(&mut self) {
        let today = clock::now().date;
        let day = today.iso();
        // While auto-paused, the button means "resume".
        if self.tracking && step_control(&self.shared, &self.journal_path(), 0) {
            step_control(&self.shared, &self.journal_path(), 2);
            self.plat.refresh_notification();
            self.refresh_steps();
            self.toast("Step counting resumed");
            return;
        }
        if self.tracking {
            self.reset_vehicle();
            self.plat.stop_steps();
            // A ride being recorded still needs the service.
            if !self.riding {
                self.plat.keep_alive(false);
            }
            self.flush_old_steps(&today);
            self.tracking = false;
            let (steps, _) = self.take_steps(&day);
            self.eng.add_steps(&today, steps);
            self.eng.s.step_checkpoint = None;
            self.save();
            let _ = std::fs::remove_file(self.journal_path());
            self.refresh_steps();
            self.toast("Step counting paused");
            return;
        }
        // The mask is set after registration; early events are still kept.
        self.shared.fusion.lock().unwrap().start(0, self.eng.s.step_checkpoint.clone(), &day);
        let _ = std::fs::remove_file(self.journal_path());
        self.last_tick = 0;
        self.longest_gap = 0;
        self.added = 0;
        let journal = self.journal_path();
        let sh = self.shared.clone();
        let sink: platform::SensorSink = Arc::new(move |kind, t, v, boot| {
            let day = clock::now().date.iso();
            let mut f = sh.fusion.lock().unwrap();
            f.set_day(&day);
            let now = millis();
            f.note(kind, now);
            f.feed(kind, t, v, boot);
            let snapshot = f.journal(now);
            // Vehicle detection once a second, without waiting for the screen timer.
            let motion = (!f.riding && now - sh.vehicle_at.load(Relaxed) >= 1000).then(|| f.motion());
            // Written under the lock: the notification button writes the same file.
            if let Some(j) = snapshot {
                let _ = lazboring_core::journal::write(&journal, &j);
            }
            let paused = f.checkpoint.paused;
            drop(f);
            if motion.is_some() {
                sh.vehicle_at.store(now, Relaxed);
            }
            if let Some(motion) = motion.filter(|_| !paused) {
                let change = sh.vehicle.lock().unwrap().update(now, motion);
                if let Some(inside) = change {
                    sh.fusion.lock().unwrap().held = inside;
                    let metres = sh.track.lock().unwrap().repaint(inside);
                    add_vehicle_metres(&sh, metres);
                    *sh.vehicle_change.lock().unwrap() = Some(inside);
                    let counted = sh.fusion.lock().unwrap().totals().0;
                    let what = if inside { "Vehicle detected" } else { "Walking again" };
                    sh.events.lock().unwrap().push(stamp(counted, what));
                }
            }
        });
        let (sh, path) = (self.shared.clone(), self.journal_path());
        self.plat.set_control(Arc::new(move |command| step_control(&sh, &path, command)));
        match self.plat.start_steps(sink) {
            Ok(m) => {
                self.shared.fusion.lock().unwrap().set_mask(m);
                self.tracking = true;
                self.awaiting_permission = false;
                self.step_error.clear();
                self.plat.request_notification_permission();
                self.plat.keep_alive(true);
                let gps_off = self.plat.has_location() && !self.plat.gps_enabled();
                self.toast(if gps_off { "Counting steps. Turn on Location to draw the route" } else { "Counting steps" });
            }
            Err(e) => {
                self.awaiting_permission = !self.plat.activity_allowed();
                self.step_error = e.clone();
                self.toast(&e);
            }
        }
        // Counting can start from the timer, which redraws only when steps arrive.
        self.refresh_steps();
    }

    fn record_events(&mut self, gap_s: i64) {
        // Asking the phone is slow, so only now and then.
        if self.diag_age == 0 {
            self.gps_off = self.vehicle_gps && !self.plat.gps_enabled();
        }
        let (counted, recovered, held) = {
            let f = self.shared.fusion.lock().unwrap();
            let (counted, recovered) = f.totals();
            (counted, recovered, f.held)
        };
        let seen = lazboring_core::events::Seen {
            counting: self.tracking,
            held_by_vehicle: held,
            gps_off: self.gps_off,
            recovered,
        };
        let mut lines = std::mem::take(&mut *self.shared.events.lock().unwrap());
        lines.extend(self.watch.observe(seen, gap_s).iter().map(|m| stamp(counted, m)));
        if !lines.is_empty() {
            for line in lines {
                lazboring_core::events::push(&mut self.eng.s.events, line);
            }
            self.save();
        }
    }

    fn diagnostics_text(&self) -> String {
        // One lock each, taken once: locking a mutex twice in one statement never returns.
        let shown = self.eng.s.act.steps;
        let pace = self.shared.walk.lock().unwrap().pace(millis()).unwrap_or_else(|| "no fresh GPS".into());
        let device = self.plat.device_report();
        let gps = self.shared.gps.lock().unwrap().report(millis());
        let saved = lazboring_core::route::days(&self.routes_dir()).len();
        let routes = {
            let track = self.shared.track.lock().unwrap();
            let (walk, ride) = track.route.metres();
            format!(
                "Saved route days: {saved}. Current: walking {walk:.0} m, vehicle {ride:.0} m, {} points, {} gaps",
                track.route.points.len(), track.route.gaps()
            )
        };
        // Newest first, so the latest test is at the top.
        let history: Vec<&str> = self.eng.s.events.iter().rev().take(60).map(String::as_str).collect();
        let history = history.join("\n");
        let fusion = self.shared.fusion.lock().unwrap();
        let state = if self.tracking { "on" } else { "off" };
        let pause = if fusion.checkpoint.paused { "you" } else if fusion.held { "vehicle" } else if fusion.riding { "vehicle ride" } else { "none" };
        let error = if self.step_error.is_empty() { "none" } else { &self.step_error };
        format!(
            "{}Counting: {state}, paused by: {pause}\nLast error: {error}\nGPS pace check: {}, pace: {}\nSteps shown on Home today: {}, added since start: {}\n{gps}\n{routes}\nLongest timer gap while counting: {} s\n{}\nEvent log [steps counted]:\n{history}",
            device,
            if self.vehicle_gps { "on" } else { "off" },
            pace,
            shown,
            self.added,
            self.longest_gap / 1000,
            fusion.report(millis())
        )
    }

    fn refresh_diagnostics(&mut self) {
        self.diag_age = 0;
        let text = self.diagnostics_text();
        self.with_ui(|ui| ui.global::<AppState>().set_diag_text(ss(&text)));
    }

    fn routes_dir(&self) -> std::path::PathBuf {
        self.path.with_file_name("routes")
    }

    fn toggle_ride(&mut self) {
        if self.riding {
            self.riding = false;
            self.shared.fusion.lock().unwrap().riding = false;
            if !self.tracking {
                self.stop_vehicle_gps();
                // The service may have been kept only for this ride.
                self.plat.keep_alive(false);
            }
            let dir = self.routes_dir();
            self.shared.track.lock().unwrap().flush(&dir);
            self.toast("Vehicle ride stopped");
        } else {
            self.reset_vehicle();
            match self.plat.start_gps(self.gps_sink()) {
                Ok(()) => {
                    self.vehicle_gps = true;
                    self.riding = true;
                    self.shared.fusion.lock().unwrap().riding = true;
                    // Location may have been granted after the service started: add that type to it.
                    if self.tracking {
                        self.plat.keep_alive(true);
                    }
                    self.toast(if self.tracking {
                        "Vehicle ride started"
                    } else {
                        "Vehicle ride started. Turn on step counting to record with the screen off"
                    });
                }
                Err(e) => self.toast(&e),
            }
        }
        self.refresh_steps();
        self.refresh_route();
    }

    /// Saved days, plus today once it has a line of its own.
    fn route_days(&self) -> Vec<String> {
        let mut days = lazboring_core::route::days(&self.routes_dir());
        let track = self.shared.track.lock().unwrap();
        if track.route.worth_keeping() && !days.contains(&track.day) {
            days.push(track.day.clone());
        }
        days
    }

    fn refresh_route(&mut self) {
        let days = self.route_days();
        self.route_back = self.route_back.min(days.len().saturating_sub(1));
        let day = days.len().checked_sub(1 + self.route_back).map(|i| days[i].clone());
        let route = day.as_ref().map(|day| {
            let track = self.shared.track.lock().unwrap();
            if track.day == *day {
                track.route.clone()
            } else {
                lazboring_core::route::load(&lazboring_core::route::file(&self.routes_dir(), day)).unwrap_or_default()
            }
        });
        let route = route.unwrap_or_default();
        let gps_off = self.vehicle_gps && !self.plat.gps_enabled();
        let status = if gps_off {
            "Phone Location is off: no route and no vehicle detection.".into()
        } else if self.vehicle_gps {
            self.shared.gps.lock().unwrap().status(millis())
        } else {
            String::new()
        };
        let (walk, ride) = route.paths(1000.0, 620.0);
        let (walk_m, ride_m) = route.metres();
        let older = self.route_back + 1 < days.len();
        let newer = self.route_back > 0;
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_route_day(ss(day.as_deref().unwrap_or("")));
            st.set_route_walk(ss(&walk));
            st.set_route_vehicle(ss(&ride));
            st.set_route_walk_km(ss(format!("Walking (GPS) {:.2} km", walk_m / 1000.0)));
            st.set_route_vehicle_km(ss(format!("Vehicle {:.2} km", ride_m / 1000.0)));
            st.set_route_older(older);
            st.set_route_newer(newer);
            st.set_route_status(ss(&status));
            st.set_route_gps_off(gps_off);
        });
    }

    fn delete_route(&mut self) {
        let days = self.route_days();
        let Some(i) = days.len().checked_sub(1 + self.route_back) else { return };
        let dir = self.routes_dir();
        let _ = std::fs::remove_file(lazboring_core::route::file(&dir, &days[i]));
        {
            let mut track = self.shared.track.lock().unwrap();
            if track.day == days[i] {
                *track = Default::default();
            }
        }
        self.refresh_route();
        self.toast("Route deleted");
    }

    // ------------------------------------------------------------------ refresh

    fn refresh_all(&mut self) {
        let now = clock::now();
        let e = &self.eng;
        let accent = ACCENTS[e.s.acc % ACCENTS.len()];
        let Some(ui) = self.ui.upgrade() else { return };
        let k = e.s.acc % ACCENTS.len();
        let th = ui.global::<Theme>();
        th.set_accent(hex(accent));
        th.set_accent_deep(hex(ACCENT_DEEP[k]));
        th.set_accent_light(hex(ACCENT_LIGHT[k]));
        let st = ui.global::<AppState>();

        // ---- welcome ----
        st.set_strict(e.s.strict);
        let (fin_t, fin_h) = if e.lifetime() {
            ("Keep climbing the milestones".to_string(), "There is no finish line — only the next milestone".to_string())
        } else {
            (format!("Finish all {} days", e.s.plan), format!("Reach Day {} to win the challenge", e.s.plan))
        };
        st.set_finish_title(ss(fin_t));
        st.set_finish_hint(ss(fin_h));

        // ---- home ----
        st.set_greeting(ss(format!("{}, {}", now.greeting(), e.s.name)));
        st.set_weekday_line(ss(format!("{} · {} {}", now.date.weekday_name(), now.date.d, now.date.month_long().chars().take(3).collect::<String>()).to_uppercase()));
        st.set_avatar_initial(ss(initial(&e.s.name)));
        st.set_hero_day(ss(e.day().to_string()));
        st.set_hero_of(ss(format!("of {}", e.plan_target())));
        st.set_hero_title(ss(e.title()));
        st.set_hero_rank(ss(e.rank()));
        st.set_mode_text(ss(format!("{} · {}", if e.s.strict { "Strict mode" } else { "Flexible mode" }, e.plan_label())));
        st.set_hero_progress(e.progress() as f32);
        st.set_hero_ring_text(ss(format!("{}%", e.hero_percent())));
        st.set_hero_pct_text(ss(format!("{}% complete", e.hero_percent())));
        st.set_hero_left_text(ss(format!("{} days left", e.days_to_go())));
        st.set_milestones(sync(st.get_milestones(), 
            e.next_milestones()
                .into_iter()
                .map(|m| MilestoneItem { name: ss(&m.name), sub: ss(format!("Day {} · {} to go", m.day, m.to_go)), progress: m.progress })
                .collect(),
        ));
        let tiles = vec![
            StatTile { label: ss("Current streak"), value: ss(e.s.streak.to_string()), unit: ss("days"), icon: ss("fire"), tint: hex("#ff9f43") },
            StatTile { label: ss("Best streak"), value: ss(e.s.best.to_string()), unit: ss("days"), icon: ss("trophy"), tint: hex("#f5c542") },
            StatTile { label: ss("Completion"), value: ss(e.completion().to_string()), unit: ss("%"), icon: ss("ok"), tint: hex(accent) },
            StatTile { label: ss("Days to go"), value: ss(e.days_to_go().to_string()), unit: ss("days"), icon: ss("cal"), tint: hex("#9cc7ff") },
        ];
        st.set_tiles(sync(st.get_tiles(), tiles));
        let left = e.s.rules.len() - e.rules_done();
        st.set_warn_visible(!e.all_done() && !e.s.rules.is_empty());
        st.set_warn_title(ss(if e.s.strict { "Finish before midnight" } else { "Day ends at midnight" }));
        st.set_warn_sub(ss(if e.s.strict { "Strict mode: a missed rule restarts Day 1" } else { "A missed rule breaks your streak" }));
        st.set_warn_countdown(ss(now.countdown_to_midnight()));
        st.set_rules(sync(st.get_rules(), e.s.rules.iter().map(|r| RuleItem { name: ss(&r.n), done: r.d }).collect()));
        st.set_rules_count(ss(format!("{}/{}", e.rules_done(), e.s.rules.len())));
        st.set_rules_progress(e.today_progress() as f32);
        st.set_complete_enabled(e.all_done());
        st.set_complete_label(ss(if e.all_done() { "Complete today ✓".to_string() } else { format!("{left} rule{} left", if left == 1 { "" } else { "s" }) }));
        st.set_demo(e.s.demo);
        match e.s.journal.first() {
            Some(j) => {
                st.set_journal_has(true);
                st.set_journal_text(ss(&j.x));
                st.set_journal_meta(ss(format!("{} · {}", j.m, j.d)));
            }
            None => st.set_journal_has(false),
        }
        st.set_sheet_title(ss(format!("Day {} journal", e.day())));
        st.set_moods(sync(st.get_moods(), MOODS.iter().enumerate().map(|(i, m)| ChoiceItem { label: ss(m), on: i == self.mood }).collect()));
        drop(st);
        drop(ui);

        self.refresh_trend();
        self.refresh_steps();
        self.refresh_challenges();
        self.refresh_targets();
        self.refresh_progress();
        self.refresh_profile();
        self.refresh_settings();
        self.refresh_sheets();
        self.refresh_train();
        self.refresh_history();
        self.refresh_body();
        self.refresh_tools();
        self.refresh_trainstats();
        self.refresh_home_train();
    }

    fn refresh_trend(&self) {
        let e = &self.eng;
        let t = e.trend();
        let pts: Vec<(f32, f32)> =
            t.iter().enumerate().map(|(i, &v)| (i as f32 * 330.0 / 13.0, 5.0 + (100.0 - v.min(100) as f32) * 0.95)).collect();
        let line = pts.iter().enumerate().map(|(i, (x, y))| format!("{} {x:.1} {y:.1}", if i == 0 { "M" } else { "L" })).collect::<Vec<_>>().join(" ");
        let fill = format!("{line} L 330 110 L 0 110 Z");
        let sel = self.trend_sel.min(13);
        let day = e.day() as i64 - (13 - sel as i64);
        let label = if day >= 1 { format!("Day {day}: {}%", t[sel]) } else { "No data yet".to_string() };
        let (fx, fy) = (sel as f32 / 13.0, pts[sel].1 / 110.0);
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_trend_line(ss(&line));
            st.set_trend_fill(ss(&fill));
            st.set_trend_fx(fx);
            st.set_trend_fy(fy);
            st.set_trend_label(ss(&label));
        });
    }

    fn refresh_steps(&mut self) {
        let today = self.today();
        let _ = self.eng.activity(&today);
        let e = &self.eng;
        let a = &e.s.act;
        let goal = e.s.sg.max(1);
        let pct = (a.steps as f64 / goal as f64 * 100.0).round() as u32;
        let to_go = goal.saturating_sub(a.steps);
        let (steps, goal_s) = (thousands(a.steps as i64), thousands(goal as i64));
        let walk = format!("{:.2} km", e.walk_km());
        let bike = format!("{:.2} km", a.bike);
        let stairs = format!("{} floors", a.floors);
        let stride = format!("{:.2} m", e.stride_m());
        let height = format!("{} cm", e.s.h);
        let left = if to_go == 0 { "Goal reached 🎉".to_string() } else { format!("{} to go", thousands(to_go as i64)) };
        let prog = (a.steps as f32 / goal as f32).min(1.0);
        let (tracking, riding) = (self.tracking, self.riding);
        let paused = self.shared.fusion.lock().unwrap().checkpoint.paused;
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_steps_text(ss(&steps));
            st.set_steps_goal(ss(&goal_s));
            st.set_steps_progress(prog);
            st.set_steps_ring_text(ss(format!("{pct}%")));
            st.set_tracking(tracking && !paused);
            st.set_riding(riding);
            st.set_walk_km(ss(&walk));
            st.set_bike_km(ss(&bike));
            st.set_stairs_text(ss(&stairs));
            st.set_steps_pct(ss(format!("{pct}% of goal")));
            st.set_steps_left(ss(&left));
            st.set_stride_text(ss(&stride));
            st.set_height_text(ss(&height));
            st.set_height_sheet(ss(format!("{} cm", self.height_edit)));
        });
    }

    fn refresh_challenges(&self) {
        let e = &self.eng;
        let items: Vec<ChallengeItem> = e
            .s
            .challenges
            .iter()
            .map(|c| ChallengeItem { name: ss(&c.n), sub: ss(format!("{}/{} days", c.d, c.of)), progress: c.d as f32 / c.of.max(1) as f32, checked: c.ck })
            .collect();
        let joined: Vec<bool> = EXPLORE.iter().map(|n| e.s.challenges.iter().any(|c| c.n == *n)).collect();
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_challenges_tab(self.ch_tab as i32);
            st.set_feat_title(ss(e.title()));
            let left = if e.plan_target() == 0 { "no end".to_string() } else { format!("{} days left", e.plan_target().saturating_sub(e.day())) };
            st.set_feat_sub(ss(format!("{} · {}", if e.s.strict { "Strict mode" } else { "Flexible mode" }, left)));
            st.set_feat_progress(e.progress() as f32);
            st.set_feat_pct(ss(format!("{}%", (e.progress() * 100.0).round() as u32)));
            let (active, explore) = if self.ch_tab == 0 { (items, vec![]) } else { (vec![], EXPLORE.iter().map(ss).collect()) };
            st.set_challenges(sync(st.get_challenges(), active));
            st.set_explore(model(explore));
            st.set_explore_desc(model(if self.ch_tab == 0 { vec![] } else { EXPLORE_DESC.iter().map(ss).collect() }));
            st.set_explore_joined(sync(st.get_explore_joined(), joined));
            st.set_cl_days(self.cl_days as i32);
        });
    }

    fn refresh_targets(&self) {
        let e = &self.eng;
        let mut rows = vec![];
        let mut index = vec![];
        for (i, t) in e.s.targets.iter().enumerate() {
            let show = match self.tg_filter {
                0 => true,
                1 => !t.d,
                _ => t.d,
            };
            if show {
                let when = parse_hm(&t.t).map(time_12h).unwrap_or_else(|| t.t.clone());
                rows.push(TargetItem { name: ss(&t.n), meta: ss(format!("{when} · {}", t.c)), done: t.d });
                index.push(i as i32);
            }
        }
        let total = e.s.targets.len().max(1);
        let frac = e.targets_done() as f32 / total as f32;
        let cats: Vec<ChoiceItem> = CATEGORIES.iter().enumerate().map(|(i, c)| ChoiceItem { label: ss(c), on: i == self.cat }).collect();
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            { let d = clock::now().date; st.set_targets_date(ss(format!("{} · {} {}", d.weekday_name(), d.d, d.month_long().chars().take(3).collect::<String>()).to_uppercase())); }
            st.set_targets_progress(frac);
            st.set_targets_pct(ss(format!("{}%", (frac * 100.0).round() as u32)));
            st.set_targets_filter(self.tg_filter as i32);
            st.set_targets(sync(st.get_targets(), rows));
            st.set_target_index(sync(st.get_target_index(), index));
            st.set_categories(sync(st.get_categories(), cats));
            st.set_time_text(ss(time_12h(self.minutes)));
        });
    }

    fn refresh_progress(&self) {
        let e = &self.eng;
        let scores = e.scores(self.period_enum());
        let n = scores.len();
        let sel = self.bar_sel.filter(|&i| i < n).unwrap_or(n.saturating_sub(1));
        let bars: Vec<BarItem> = scores.iter().enumerate().map(|(i, &v)| BarItem { h: v as f32 / 100.0, on: i == sel }).collect();
        let avg = if n == 0 { 0 } else { (scores.iter().sum::<u32>() as f64 / n as f64).round() as u32 };
        let off = e.heatmap_offset() as usize;
        let len = e.heatmap_len() as usize;
        let log = &e.s.log;
        let cells: Vec<CellItem> = (0..len)
            .map(|i| {
                let d = off + i + 1;
                CellItem {
                    kind: if d <= log.len() {
                        if log[d - 1] > 0 { 1 } else { 2 }
                    } else if d == log.len() + 1 {
                        3
                    } else {
                        0
                    },
                }
            })
            .collect();
        let done = (off..(off + len).min(log.len())).filter(|&i| log[i] > 0).count();
        let day_no = e.day() as usize - (n - 1 - sel);
        let tip = format!("Day {day_no} · {}%", scores.get(sel).copied().unwrap_or(0));
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_progress_month(ss(format!("{} {}", clock::now().date.month_long(), clock::now().date.y)));
            st.set_progress_stats(model(vec![
                pair("Day streak", e.s.streak.to_string(), ""),
                pair("Avg score", avg.to_string(), ""),
                pair("Completion", format!("{}%", e.completion()), ""),
            ]));
            st.set_period_index(self.period as i32);
            st.set_chart_avg(ss(format!("avg {avg} · tap a bar")));
            st.set_bars(model(bars));
            st.set_bar_sel(sel as i32);
            st.set_bar_tip(ss(&tip));
            st.set_chart_left_label(ss(format!("{} days ago", n.saturating_sub(1))));
            st.set_map_done(ss(format!("{done} of {len} days")));
            st.set_cells(model(cells));
            st.set_insights(model(vec![
                pair("Best streak", format!("{} days", e.s.best), ""),
                pair("Last 7 days avg", format!("{}%", e.avg_last7()), ""),
                pair("Best score", format!("{}%", e.best_score()), ""),
                pair("Perfect days", e.perfect_days().to_string(), ""),
            ]));
        });
    }

    fn refresh_profile(&self) {
        let e = &self.eng;
        let badges: Vec<BadgeItem> =
            [7u32, 14, 30, 90].iter().map(|&d| BadgeItem { days: ss(d.to_string()), unlocked: e.s.best >= d }).collect();
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_profile_name(ss(&e.s.name));
            st.set_profile_sub(ss(format!("{} · Day {}", e.rank(), e.day())));
            st.set_achievements(model(vec![
                pair("Best streak", e.s.best.to_string(), ""),
                pair("Days done", e.s.log.iter().filter(|&&v| v > 0).count().to_string(), ""),
                pair("Challenges won", e.s.challenges.iter().filter(|c| c.d >= c.of).count().to_string(), ""),
            ]));
            st.set_badges_sub(ss(format!("{} of 4 unlocked", badges.iter().filter(|b| b.unlocked).count())));
            st.set_badges(model(badges));
            st.set_alltime_since(ss(format!("Since {}", e.date_of_day(1).medium())));
            st.set_alltime(model(vec![
                pair("Total days", e.s.log.len().to_string(), "recorded"),
                pair("Check-ins", e.total_checkins().to_string(), "rules done"),
                pair("Completion", format!("{}%", e.completion()), "of days"),
                pair("Challenges", e.s.challenges.len().to_string(), "active"),
            ]));
            st.set_share_day(ss(format!("Day {}", e.day())));
            st.set_share_sub(ss(format!("{} day streak · {}", e.s.streak, e.rank())));
            st.set_detail_title(ss(e.title()));
            st.set_detail_center(ss(format!("{}%", e.hero_percent())));
            st.set_detail_center_sub(ss(format!("Day {} of {}", e.day(), e.plan_target())));
            st.set_detail_started(ss(e.date_of_day(1).medium()));
            st.set_detail_ends(ss(e.projected_finish()));
            st.set_timeline(model(
                e.timeline().into_iter().map(|t| TimelineEntry { name: ss(format!("Day {} · {}", t.day, t.name)), day: ss(if t.done { "Done".to_string() } else { format!("in {} days", t.day.saturating_sub(e.day())) }), done: t.done }).collect(),
            ));
            st.set_detail_rules_count(ss(format!("{}/{}", e.rules_done(), e.s.rules.len())));
            st.set_abandon_text(ss("This returns you to Day 1 and the welcome screen. Your streak history will be cleared."));
        });
    }

    fn refresh_settings(&self) {
        let s = &self.eng.s;
        let row = |title: &str, value: &str, kind: &str, on: bool, action: &str| SettingRow {
            title: ss(title),
            value: ss(value),
            kind: ss(kind),
            on,
            action: ss(action),
        };
        let groups = vec![
            SettingGroup {
                title: ss("Preferences"),
                rows: model(vec![
                    row("Reminders", "", "toggle", s.rem, "rem"),
                    row("Haptics", "", "toggle", s.hap, "hap"),
                    row("Sync", "", "toggle", s.sync, "sync"),
                    row("Strict mode", "", "toggle", s.strict, "strict"),
                    row("Accent colour", ACCENT_NAMES[s.acc % ACCENT_NAMES.len()], "link", false, "accent"),
                    row("Challenge length", &format!("{} days", self.eng.default_len()), "link", false, "plan"),
                ]),
            },
            SettingGroup {
                title: ss("Activity"),
                rows: model(vec![
                    row("Daily step goal", &thousands(s.sg as i64), "link", false, "goal"),
                    row("Height", &format!("{} cm", s.h), "link", false, "height"),
                    row("Manage reminders", "", "link", false, "reminders"),
                ]),
            },
            SettingGroup {
                title: ss("Training"),
                rows: model(vec![
                    row("Units", self.eng.s.train.unit.label(), "link", false, "unit"),
                    row("Plates & bar", &format!("Bar {} {}", lazboring_core::format::weight(self.eng.s.train.plates.bar), self.eng.s.train.unit.label()), "link", false, "plates"),
                    row("1RM formula", self.eng.s.train.formula.name(), "link", false, "formula"),
                    row("Effort (RIR) column", "", "toggle", self.eng.s.train.modules.effort, "mod-effort"),
                    row("Plate calculator", "", "toggle", self.eng.s.train.modules.plates, "mod-plates"),
                    row("Body tracking", "", "toggle", self.eng.s.train.modules.body, "mod-body"),
                    row("Workout reminder", "", "link", false, "wrem"),
                ]),
            },
            SettingGroup {
                title: ss("Data"),
                rows: model(vec![
                    row("Export data", "", "link", false, "export"),
                    row("Export workouts (CSV)", "", "link", false, "export-csv"),
                    row("Reset challenge", "", "link", false, "reset"),
                ]),
            },
            SettingGroup {
                title: ss("About"),
                rows: model(vec![
                    row("Privacy", "", "link", false, "privacy"),
                    row("Terms", "", "link", false, "terms"),
                    row("Version", env!("CARGO_PKG_VERSION"), "link", false, "version"),
                ]),
            },
        ];
        let reminders: Vec<ReminderItem> = s
            .reminders
            .iter()
            .map(|r| ReminderItem { time: ss(parse_hm(&r.t).map(time_12h).unwrap_or_else(|| r.t.clone())), sub: ss(&r.n), on: r.on })
            .collect();
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            let old = st.get_settings();
            let groups: Vec<SettingGroup> = groups
                .into_iter()
                .enumerate()
                .map(|(i, mut g)| {
                    if let Some(o) = old.row_data(i) {
                        g.rows = sync(o.rows, g.rows.iter().collect());
                    }
                    g
                })
                .collect();
            st.set_settings(sync(old, groups));
            st.set_reminders(sync(st.get_reminders(), reminders));
        });
    }

    fn refresh_sheets(&self) {
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_height_sheet(ss(format!("{} cm", self.height_edit)));
            st.set_goal_sheet(ss(thousands(self.goal_edit as i64)));
            st.set_swatches(sync(st.get_swatches(), 
                ACCENTS
                    .iter()
                    .zip(ACCENT_NAMES.iter())
                    .enumerate()
                    .map(|(i, (c, n))| SwatchItem { name: ss(n), color: hex(c), on: i == self.eng.s.acc % ACCENTS.len() })
                    .collect(),
            ));
            let reset = format!("“{}” goes back to Day 1 and today's rules are unticked.", self.eng.title());
            st.set_reset_text(ss(reset));
            st.set_abandon_warn(ss(format!("You will lose a {}-day streak", self.eng.s.streak)));
        });
    }
}
