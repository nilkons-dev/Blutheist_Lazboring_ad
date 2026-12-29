//! The three setup steps: shown once after Guest, and again from Settings → My plan.
use super::*;
use lazboring_core::engine::{goal_cap, raised_goal, suggested_goal};

pub(super) const GOALS: [&str; 3] = ["Stay fit", "Walk more", "Lose weight"];
/// Challenge lengths offered in step 2; 0 = lifetime.
const LENGTHS: [u32; 5] = [7, 30, 60, 90, 0];

pub(super) fn length_label(days: u32) -> String {
    if days == 0 { "Lifetime".into() } else { format!("{days} days") }
}

#[derive(Default)]
pub(super) struct Draft {
    step: i32,
    editing: bool,
    goal_type: u32,
    len: usize,
    inc: u32,
    base: u32,
}

impl Ctrl {
    pub(super) fn open_setup(&mut self, editing: bool) {
        let s = &self.eng.s;
        let plan = if editing { s.plan } else { PLANS[self.with_ui_get(|st| st.get_a_plan()).clamp(0, 3) as usize] };
        self.setup = Draft {
            step: 0,
            editing,
            goal_type: s.goal_type.min(2),
            len: LENGTHS.iter().position(|&n| n == plan).unwrap_or(1),
            inc: s.goal_inc.min(2),
            base: if editing { s.sg } else { 5_000 },
        };
        let (name, age, ht, wt) = if editing {
            (
                s.name.clone(),
                if s.age == 0 { String::new() } else { s.age.to_string() },
                s.h.to_string(),
                s.train.latest_kg().map(lazboring_core::format::weight).unwrap_or_default(),
            )
        } else {
            Default::default()
        };
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_u_name(ss(&name));
            st.set_u_age(ss(&age));
            st.set_u_ht(ss(&ht));
            st.set_u_wt(ss(&wt));
        });
        self.stack.push(self.screen.clone());
        self.set_screen("setup");
        self.refresh_setup();
    }

    pub(super) fn setup_back(&mut self) {
        if self.setup.step > 0 {
            self.setup.step -= 1;
            self.refresh_setup();
        } else {
            let prev = self.stack.pop().unwrap_or_else(|| "login".into());
            self.set_screen(&prev);
            self.refresh_all();
        }
    }

    /// Name, age, height (cm) and weight (kg) as typed, or what is wrong with them.
    fn setup_fields(&self) -> Result<(String, u32, u32, f64), &'static str> {
        let (name, age, ht, wt) = self.with_ui_get(|st| {
            (st.get_u_name().to_string(), st.get_u_age().to_string(), st.get_u_ht().to_string(), st.get_u_wt().to_string())
        });
        let name: String = name.trim().chars().take(18).collect();
        if name.is_empty() {
            return Err("Enter your name");
        }
        let age = age.trim().parse::<u32>().ok().filter(|v| (13..=90).contains(v)).ok_or("Age must be 13 to 90")?;
        let ht = ht.trim().parse::<u32>().ok().filter(|v| (100..=230).contains(v)).ok_or("Height must be 100 to 230 cm")?;
        let wt = wt.trim().replace(',', ".").parse::<f64>().ok().filter(|v| (30.0..=250.0).contains(v)).ok_or("Weight must be 30 to 250 kg")?;
        Ok((name, age, ht, wt))
    }

    fn suggestion(&self) -> Option<u32> {
        let (_, age, ht, wt) = self.setup_fields().ok()?;
        Some(suggested_goal(self.setup.goal_type, age, wt, ht))
    }

    pub(super) fn setup_act(&mut self, name: &str, i: i32) {
        let idx = i.max(0) as usize;
        match name {
            "u-type" => {
                self.setup.goal_type = idx.min(2) as u32;
                if !self.setup.editing {
                    self.setup.base = self.suggestion().unwrap_or(self.setup.base);
                }
            }
            "u-len" => self.setup.len = idx.min(LENGTHS.len() - 1),
            "u-inc" => self.setup.inc = idx.min(2) as u32,
            "u-base" => self.setup.base = (self.setup.base as i64 + i as i64).clamp(2_000, 20_000) as u32,
            "u-next" => {
                if let Err(msg) = self.setup_fields() {
                    self.toast(msg);
                    return;
                }
                if self.setup.step == 1 && !self.setup.editing {
                    self.setup.base = self.suggestion().unwrap_or(self.setup.base);
                }
                self.setup.step = (self.setup.step + 1).min(2);
            }
            _ => {}
        }
        self.refresh_setup();
    }

    /// Saves the answers. A first setup also starts the challenge. False if a field is wrong.
    pub(super) fn setup_finish(&mut self) -> bool {
        let (name, age, ht, wt) = match self.setup_fields() {
            Ok(v) => v,
            Err(msg) => {
                self.toast(msg);
                return false;
            }
        };
        let today = self.today();
        let d = std::mem::take(&mut self.setup);
        if !d.editing {
            self.eng.s.plan = LENGTHS[d.len];
            self.eng.start_challenge(&name, &clock::now());
            self.eng.s.demo = false;
        }
        let s = &mut self.eng.s;
        s.name = name;
        s.age = age;
        s.h = ht;
        s.plan = LENGTHS[d.len];
        s.goal_type = d.goal_type;
        s.goal_inc = d.inc;
        s.goal_base = d.base;
        // only a changed weight is a new body entry
        if s.train.latest_kg().is_none_or(|k| (k - wt).abs() >= 0.05) {
            s.train.set_body_kg(&today.iso(), wt);
        }
        self.eng.set_step_goal(&today, d.base);
        self.stack.clear();
        if d.editing {
            self.set_screen("settings");
            self.stack = vec!["home".into(), "profile".into()];
            self.toast("Plan updated");
        } else {
            if let Some(dir) = self.path.parent() {
                storage::set_onboarded(dir, true);
            }
            self.plat.request_notification_permission();
            self.set_screen("home");
            self.toast("Your plan is ready");
        }
        true
    }

    pub(super) fn refresh_setup(&self) {
        if self.screen != "setup" {
            return;
        }
        let d = &self.setup;
        let age = self.with_ui_get(|st| st.get_u_age().trim().parse::<u32>().unwrap_or(0));
        let cap = goal_cap(d.base, age);
        let n = match LENGTHS[d.len] {
            0 => 90,
            n => n,
        };
        let goal_on = |day: u32| (1..day).fold(d.base, |g, _| if d.inc == 0 { g } else { raised_goal(g, d.inc).min(cap) });
        let points: Vec<u32> = (0..12).map(|i| goal_on(1 + (i as f64 * (n - 1) as f64 / 11.0).round() as u32)).collect();
        let top = points[11].max(1) as f32;
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_u_step(d.step);
            st.set_u_editing(d.editing);
            st.set_u_type(d.goal_type as i32);
            st.set_u_len(d.len as i32);
            st.set_u_inc(d.inc as i32);
            st.set_u_base(ss(thousands(d.base as i64)));
            st.set_u_bars(model(points.iter().map(|&v| v as f32 / top).collect()));
            st.set_u_day1(ss(format!("Day 1: {}", thousands(points[0] as i64))));
            st.set_u_dayn(ss(format!("Day {n}: {}", thousands(points[11] as i64))));
            st.set_u_cap(ss(thousands(cap as i64)));
        });
    }
}
