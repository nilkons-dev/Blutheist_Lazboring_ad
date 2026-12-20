//! Workout history: activity heat-map, session list, logging a past workout and editing or
//! deleting saved sessions.

use super::*;
use lazboring_core::{
    catalog::Catalog,
    clock::Date,
    format::{thousands, title_case, weight},
    workout::Unit,
};

const LIST_CAP: usize = 40;
const WEEKS: i64 = 12;

impl Ctrl {
    pub(super) fn history_act(&mut self, name: &str, i: i32) -> bool {
        let u = self.eng.s.train.unit;
        let dkg = if u == Unit::Kg { self.eng.s.train.step } else { u.to_kg(5.0) };
        match name {
            "tool-history" => {
                self.tr.hist_all = false;
                self.nav("history");
            }
            "hist-more" => self.tr.hist_all = true,
            "hist-open" => {
                let id = self.tr.hist_ids.borrow().get(i.max(0) as usize).copied();
                if let Some(id) = id {
                    self.tr.sess_sel = id;
                    self.nav("session");
                }
            }
            "past-open" => {
                self.tr.past_ago = 1;
                self.open_sheet("past-log");
            }
            "past-day" => self.tr.past_ago = (self.tr.past_ago - i as i64).max(0),
            "past-pick" => {
                let rid = self.eng.s.train.routines.get(i.max(0) as usize).map(|r| r.id);
                let date = self.today().add_days(-self.tr.past_ago).iso();
                if let Some(id) = rid.and_then(|r| self.eng.s.train.log_past(r, &date)) {
                    self.tr.sess_sel = id;
                    self.open_sheet("");
                    self.nav("session");
                    self.toast("Adjust the numbers, then go back");
                }
            }
            "sess-set" => {
                let (ex, set, code) = ((i / 10000) as usize, (i % 10000 / 100) as usize, i % 100);
                let id = self.tr.sess_sel;
                match code {
                    0 => drop(self.eng.s.train.adjust_set(id, ex, set, -dkg, 0)),
                    1 => drop(self.eng.s.train.adjust_set(id, ex, set, dkg, 0)),
                    2 => drop(self.eng.s.train.adjust_set(id, ex, set, 0.0, -1)),
                    3 => drop(self.eng.s.train.adjust_set(id, ex, set, 0.0, 1)),
                    7 => {
                        self.eng.s.train.remove_set(id, ex, set);
                        if self.eng.s.train.session(id).is_none() {
                            self.back();
                        }
                    }
                    _ => return false,
                }
            }
            "sess-date" => {
                let id = self.tr.sess_sel;
                let cur = self.eng.s.train.session(id).and_then(|s| Date::parse_iso(&s.date));
                if let Some(d) = cur {
                    let nd = d.add_days(i as i64);
                    if nd.to_days() <= self.today().to_days() {
                        self.eng.s.train.move_session(id, &nd.iso());
                    }
                }
            }
            "sess-del-ask" => self.open_sheet("sess-del"),
            "sess-del-yes" => {
                self.eng.s.train.delete_session(self.tr.sess_sel);
                self.open_sheet("");
                self.back();
            }
            _ => return self.tools_act(name, i),
        }
        true
    }

    pub(super) fn refresh_history(&self) {
        let t = &self.eng.s.train;
        let u = t.unit;
        let ul = u.label();
        let today = self.today();

        // heat-map: 12 week-columns (Sunday first), the last one is this week
        let week0 = today.add_days(-(today.weekday() as i64)).add_days(-7 * (WEEKS - 1));
        let mut cells = Vec::new();
        let mut days = 0;
        for k in 0..WEEKS * 7 {
            let d = week0.add_days(k);
            let kind = if d.to_days() > today.to_days() {
                5
            } else {
                let n = t.work_sets_on(&d.iso());
                if n > 0 {
                    days += 1;
                }
                match n {
                    0 if d == today => 4,
                    0 => 0,
                    1..=8 => 1,
                    9..=16 => 2,
                    _ => 3,
                }
            };
            cells.push(CellItem { kind });
        }

        // list
        let all = t.sessions_desc();
        let total = all.len();
        let cap = if self.tr.hist_all { total } else { LIST_CAP };
        let mut rows = Vec::new();
        let mut ids = Vec::new();
        let mut last_month = (0, 0);
        for s in all.iter().take(cap) {
            let d = Date::parse_iso(&s.date);
            let month = d.map(|d| (d.y, d.m)).unwrap_or((0, 0));
            let header = if month != last_month {
                last_month = month;
                d.map(|d| format!("{} {}", d.month_long(), d.y)).unwrap_or_default()
            } else {
                String::new()
            };
            let mut meta = Vec::new();
            if s.secs >= 60 {
                meta.push(format!("{} min", s.secs / 60));
            }
            meta.push(format!("{} {}", thousands(u.from_kg(s.volume()).round() as i64), ul));
            meta.push(format!("{} sets", s.work_sets()));
            rows.push(HistRow {
                header: ss(header),
                title: ss(if s.name.is_empty() { "Workout" } else { &s.name }),
                date: ss(d.map(|d| d.weekday_short_month_day()).unwrap_or_else(|| s.date.clone())),
                meta: ss(meta.join(" · ")),
                prs: t.prs(s).len() as i32,
            });
            ids.push(s.id);
        }
        *self.tr.hist_ids.borrow_mut() = ids;
        let month_prefix = format!("{:04}-{:02}", today.y, today.m);
        let this_month = t.sessions.iter().filter(|s| s.date.starts_with(&month_prefix)).count();
        let vol: f64 = t.sessions.iter().map(|s| s.volume()).sum();
        let stats = vec![
            pair("Workouts", total.to_string(), ""),
            pair("This month", this_month.to_string(), ""),
            pair("Total lifted", format!("{} {}", thousands(u.from_kg(vol).round() as i64), ul), ""),
        ];
        let more = if total > cap { format!("Show all {} workouts", total) } else { String::new() };
        let note = format!("{} training day{} in 12 weeks", days, if days == 1 { "" } else { "s" });
        let count = format!("{} workout{}", total, if total == 1 { "" } else { "s" });

        // past-workout sheet
        let past_date = today.add_days(-self.tr.past_ago).weekday_short_month_day();
        let routines: Vec<ChoiceItem> = t.routines.iter().map(|r| ChoiceItem { label: ss(&r.name), on: false }).collect();

        // saved-session editor
        let mut sname = String::new();
        let mut sdate = String::new();
        let mut smeta = String::new();
        let mut sex = Vec::new();
        if let Some(s) = t.session(self.tr.sess_sel) {
            sname = if s.name.is_empty() { "Workout".into() } else { s.name.clone() };
            sdate = Date::parse_iso(&s.date).map(|d| d.weekday_short_month_day()).unwrap_or_else(|| s.date.clone());
            let mut m = Vec::new();
            if s.secs >= 60 {
                m.push(format!("{} min", s.secs / 60));
            }
            m.push(format!("{} {}", thousands(u.from_kg(s.volume()).round() as i64), ul));
            m.push(format!("{} sets", s.work_sets()));
            smeta = m.join(" · ");
            let cat = Catalog::builtin();
            for e in &s.ex {
                let mut n = 0;
                let sets: Vec<SessSet> = e
                    .sets
                    .iter()
                    .map(|r| {
                        let warm = r.kind == lazboring_core::workout::SetKind::Warmup;
                        if !warm {
                            n += 1;
                        }
                        SessSet { label: ss(if warm { "W".to_string() } else { n.to_string() }), weight: ss(weight(u.from_kg(r.w))), reps: ss(r.r.to_string()) }
                    })
                    .collect();
                sex.push(SessEx { name: ss(cat.get(&e.ex).map(|c| title_case(&c.name)).unwrap_or_else(|| e.ex.clone())), sets: model(sets) });
            }
        }
        self.with_ui(move |ui| {
            let a = ui.global::<AppState>();
            a.set_hist_count(ss(count));
            a.set_hist_heat_note(ss(note));
            a.set_hist_heat(model(cells));
            a.set_hist_stats(model(stats));
            a.set_hist_rows(model(rows));
            a.set_hist_more(ss(more));
            a.set_past_date(ss(past_date));
            a.set_past_routines(model(routines));
            a.set_sess_name(ss(sname));
            a.set_sess_date(ss(sdate));
            a.set_sess_meta(ss(smeta));
            a.set_sess_unit(ss(ul));
            a.set_sess_exercises(model(sex));
        });
    }
}
