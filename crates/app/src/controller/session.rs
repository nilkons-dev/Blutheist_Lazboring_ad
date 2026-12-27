//! Active workout: start/resume, set logging, rest timer, PR toasts, finish summary, discard.
//! The workout in progress lives in `WorkoutState.active`, so it is saved after every action
//! and survives the app being closed.

use super::*;
use lazboring_core::{
    catalog::Catalog,
    format::{thousands, title_case, weight},
    workout::{PrKind, SetKind, SetRow, Unit},
};
use std::time::{SystemTime, UNIX_EPOCH};

fn unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn clock_text(secs: u64) -> String {
    if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, secs % 3600 / 60, secs % 60)
    } else {
        format!("{}:{:02}", secs / 60, secs % 60)
    }
}

fn pr_label(k: PrKind) -> &'static str {
    match k {
        PrKind::Weight => "Heaviest weight",
        PrKind::OneRm => "Est. 1RM",
        PrKind::SetVolume => "Set volume",
    }
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

impl Ctrl {
    pub(super) fn session_act(&mut self, name: &str, i: i32) -> bool {
        match name {
            "wk-start" => self.start_workout(i.max(0) as u32),
            "wk-start-edit" => {
                let id = self.tr.edit.take().map_or(0, |r| r.id);
                self.open_sheet("");
                self.start_workout(id);
            }
            "wk-resume" => {
                if self.eng.s.train.active.is_some() {
                    self.nav("workout");
                }
            }
            "wk-set" => self.workout_set(i.max(0)),
            "rest-add" => {
                if let Some(e) = self.tr.rest_end.as_mut() {
                    *e = ((*e as i64 + i as i64).max(unix() as i64 + 1)) as u64;
                }
            }
            "rest-skip" => self.tr.rest_end = None,
            "wk-discard-ask" => self.open_sheet("wk-discard"),
            "wk-discard-yes" => {
                self.eng.s.train.active = None;
                self.tr.rest_end = None;
                self.stack.clear();
                self.set_screen("train");
                self.toast("Workout discarded");
            }
            "wk-finish" => self.finish_workout(),
            _ => return self.history_act(name, i),
        }
        true
    }

    fn start_workout(&mut self, routine: u32) {
        if self.eng.s.train.active.is_some() {
            self.nav("workout");
            return;
        }
        let date = self.today().iso();
        match self.eng.s.train.start_session(routine, &date, unix()) {
            Some(s) => {
                self.eng.s.train.active = Some(s);
                self.tr.rest_end = None;
                self.nav("workout");
            }
            None => self.toast("Pick a routine first"),
        }
    }

    /// `i` = exercise * 10000 + set * 100 + code (0/1 weight -/+, 2/3 reps -/+, 4 done, 5 RIR, 6 add set).
    fn workout_set(&mut self, i: i32) {
        let (ex, set, code) = ((i / 10000) as usize, ((i / 100) % 100) as usize, i % 100);
        let t = &mut self.eng.s.train;
        let unit = t.unit;
        let dkg = unit.to_kg(if unit == Unit::Kg { t.step } else { 5.0 });
        let Some(a) = t.active.as_mut() else { return };
        let Some(e) = a.ex.get_mut(ex) else { return };
        let ex_id = e.ex.clone();

        if code == 6 {
            let last = e.sets.iter().rev().find(|s| s.kind == SetKind::Normal).cloned().unwrap_or_default();
            e.sets.push(SetRow { done: false, kind: SetKind::Normal, rir: None, ..last });
            return;
        }
        let earlier: Vec<SetRow> = e.sets.iter().enumerate().filter(|(n, s)| *n != set && s.done).map(|(_, s)| s.clone()).collect();
        let Some(s) = e.sets.get_mut(set) else { return };
        let mut became_done = false;
        match code {
            0 => s.w = round3((s.w - dkg).max(0.0)),
            1 => s.w = round3(s.w + dkg),
            2 => s.r = s.r.saturating_sub(1),
            3 => s.r = (s.r + 1).min(99),
            4 => {
                s.done = !s.done;
                became_done = s.done;
            }
            5 => {
                s.rir = match s.rir {
                    None => Some(3),
                    Some(0) => None,
                    Some(n) => Some(n - 1),
                }
            }
            _ => {}
        }
        if !became_done {
            return;
        }
        let done_set = s.clone();
        let all_done = a.ex.iter().all(|e| e.sets.iter().all(|s| s.done));

        let t = &self.eng.s.train;
        let pr = t.set_pr(&ex_id, &done_set, &earlier);
        if done_set.kind == SetKind::Normal && !all_done {
            let routine = t.active.as_ref().and_then(|a| t.routine(a.routine));
            let rx = routine.and_then(|r| r.ex.get(ex));
            let rest = rx.map_or(90, |x| x.rest);
            let mid_superset = rx.is_some_and(|x| x.group != 0 && routine.and_then(|r| r.ex.get(ex + 1)).is_some_and(|n| n.group == x.group));
            if !mid_superset && rest > 0 {
                self.tr.rest_end = Some(unix() + rest as u64);
            }
        }
        if let Some(kind) = pr {
            let name = Catalog::builtin().get(&ex_id).map(|c| title_case(&c.name)).unwrap_or_default();
            self.buzz(60);
            self.burst();
            self.toast(&format!("New PR · {name} · {}", pr_label(kind)));
        } else {
            self.buzz(20);
        }
    }

    fn finish_workout(&mut self) {
        let Some(mut s) = self.eng.s.train.active.clone() else { return };
        for e in &mut s.ex {
            e.sets.retain(|x| x.done);
        }
        s.ex.retain(|e| !e.sets.is_empty());
        if s.ex.is_empty() {
            self.toast("Complete at least one set first");
            return;
        }
        s.secs = if s.t0 > 0 { unix().saturating_sub(s.t0) as u32 } else { 0 };
        let t = &mut self.eng.s.train;
        s.id = t.alloc_id();
        let prs = t.prs(&s);
        let (vol, sets, secs, unit) = (s.volume(), s.work_sets(), s.secs, t.unit);
        t.finish(s);
        self.tr.rest_end = None;
        let ticked = self.eng.auto_tick_workout(secs);

        let cat = Catalog::builtin();
        let lines: Vec<SharedString> = prs
            .iter()
            .map(|p| {
                let n = cat.get(&p.ex).map(|c| title_case(&c.name)).unwrap_or_default();
                ss(format!("{n} · {}: {} {}", pr_label(p.kind), weight(unit.from_kg(p.value)), unit.label()))
            })
            .collect();
        let stats = vec![
            pair("Time", format!("{} min", (secs / 60).max(1)), ""),
            pair("Volume", format!("{} {}", thousands(unit.from_kg(vol).round() as i64), unit.label()), ""),
            pair("Sets", sets.to_string(), ""),
        ];
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_sum_title(ss(if lines.is_empty() { "Workout complete" } else { "Workout complete 🔥" }));
            st.set_sum_stats(model(stats));
            st.set_sum_prs(model(lines));
        });
        if ticked.is_some() {
            self.toast("Workout rule ticked ✓");
        }
        self.buzz(120);
        self.burst();
        self.stack.clear();
        self.set_screen("train");
        self.open_sheet("wk-summary");
    }

    /// Once per second: elapsed time, rest countdown (and its end).
    pub(super) fn tick_workout(&mut self) {
        let Some(a) = self.eng.s.train.active.as_ref() else { return };
        let now = unix();
        let elapsed = if a.t0 > 0 { now.saturating_sub(a.t0) } else { 0 };
        let mut rest = None;
        if let Some(end) = self.tr.rest_end {
            if now >= end {
                self.tr.rest_end = None;
                self.buzz(150);
                self.toast("Rest over — next set");
            } else {
                rest = Some(clock_text(end - now));
            }
        }
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_wk_time(ss(clock_text(elapsed)));
            st.set_wk_rest_on(rest.is_some());
            st.set_wk_rest(ss(rest.unwrap_or_default()));
        });
    }

    pub(super) fn refresh_workout(&self) {
        let t = &self.eng.s.train;
        let wd = self.today().weekday();
        let today_id = t.routine_for_weekday(wd).map_or(0, |r| r.id);
        let Some(a) = t.active.as_ref() else {
            self.with_ui(|ui| {
                let st = ui.global::<AppState>();
                st.set_train_active(false);
                st.set_train_active_name(ss(""));
                st.set_train_today_id(today_id as i32);
                st.set_wk_exercises(model(vec![]));
            });
            return;
        };
        let unit = t.unit;
        let cat = Catalog::builtin();
        let routine = t.routine(a.routine);
        let (mut done, mut total, mut vol) = (0, 0, 0.0);
        let exs: Vec<WEx> = a
            .ex
            .iter()
            .enumerate()
            .map(|(n, e)| {
                let mut work = 0;
                let sets: Vec<WSet> = e
                    .sets
                    .iter()
                    .map(|s| {
                        let warm = s.kind == SetKind::Warmup;
                        if !warm {
                            work += 1;
                            total += 1;
                            if s.done {
                                done += 1;
                                vol += s.w * s.r as f64;
                            }
                        }
                        WSet {
                            label: ss(if warm { "W".to_string() } else { work.to_string() }),
                            weight: ss(weight(unit.from_kg(s.w))),
                            reps: ss(s.r.to_string()),
                            rir: ss(s.rir.map_or("–".to_string(), |r| r.to_string())),
                            done: s.done,
                            warm,
                        }
                    })
                    .collect();
                let mut note = Vec::new();
                if let Some(rx) = routine.and_then(|r| r.ex.get(n)) {
                    note.push(if rx.rmin == rx.rmax { format!("Target {} × {}", rx.sets, rx.rmin) } else { format!("Target {} × {}–{}", rx.sets, rx.rmin, rx.rmax) });
                }
                let last = t.last_sets(&e.ex);
                if !last.is_empty() {
                    let l: Vec<String> = last.iter().take(4).map(|s| format!("{} × {}", weight(unit.from_kg(s.w)), s.r)).collect();
                    note.push(format!("Last: {}", l.join(", ")));
                }
                WEx { name: ss(cat.get(&e.ex).map(|c| title_case(&c.name)).unwrap_or_else(|| e.ex.clone())), note: ss(note.join(" · ")), sets: model(sets) }
            })
            .collect();
        let meta = format!("{done}/{total} sets · {} {}", thousands(unit.from_kg(vol).round() as i64), unit.label());
        let name = a.name.clone();
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_train_active(true);
            st.set_train_active_name(ss(&name));
            st.set_train_today_id(today_id as i32);
            st.set_wk_title(ss(&name));
            st.set_wk_meta(ss(&meta));
            st.set_wk_unit(ss(unit.label()));
            // keep set rows alive so ticking a set animates
            let old = st.get_wk_exercises();
            let exs: Vec<WEx> = exs
                .into_iter()
                .enumerate()
                .map(|(i, mut e)| {
                    if let Some(o) = old.row_data(i) {
                        e.sets = sync(o.sets, e.sets.iter().collect());
                    }
                    e
                })
                .collect();
            st.set_wk_exercises(sync(old, exs));
        });
    }
}
