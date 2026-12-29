//! Train tab: hub, exercise library, exercise detail, routine editor and schedule sheets.
//! Pure data logic lives in `lazboring_core::workout`; this file only maps it to the UI.

use super::*;
use lazboring_core::{
    catalog::{Catalog, Filter},
    format::{title_case, weight},
    workout::{Routine, RoutineEx, StarterPlan},
};

/// Most rows the library list renders at once (the catalogue can hold thousands).
const LIB_CAP: usize = 60;
const DAY_LETTERS: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];
const PLAN_DESC: [&str; 4] = [
    "3 routines · up to 6 days a week",
    "2 routines · 4 days a week",
    "2 routines · 3 days a week",
    "2 routines · 3 days a week, linear progression",
];

#[derive(Default)]
pub struct TrainUi {
    /// Index of the lift shown on the training-stats curve.
    pub ts_sel: usize,
    pub lib_body: usize,
    pub lib_equip: usize,
    pub lib_favs: bool,
    pub lib_pick: bool,
    /// Exercise ids behind the visible library rows.
    pub lib_ids: RefCell<Vec<String>>,
    pub ex_sel: String,
    /// Routine being edited in the sheet (id 0 = new).
    pub edit: Option<Routine>,
    pub edit_days: [bool; 7],
    pub day_sel: usize,
    /// Unix time (seconds) when the current rest period ends.
    pub rest_end: Option<u64>,
    // history / saved-session editor
    pub hist_all: bool,
    /// Session ids behind the visible history rows.
    pub hist_ids: RefCell<Vec<u32>>,
    pub sess_sel: u32,
    /// Days back from today for "log a past workout" (0 = today).
    pub past_ago: i64,
    // body
    pub body_range: usize,
    /// Tapped position on the weight chart (0..=1 of its width); None = latest point.
    pub body_sel: Option<f32>,
    pub body_edit: f64,
    pub body_goal_edit: f64,
    pub meas_sel: usize,
    pub meas_edit: f64,
    // calculators (display unit; 0 = not set yet)
    pub plate_target: f64,
    pub orm_w: f64,
    pub orm_r: u32,
    pub orm_mode: usize,
}

fn choice_list(first: &str, rest: Vec<String>, on: usize) -> Vec<ChoiceItem> {
    std::iter::once(first.to_string())
        .chain(rest.iter().map(|s| title_case(s)))
        .enumerate()
        .map(|(i, l)| ChoiceItem { label: ss(l), on: i == on })
        .collect()
}

fn routine_sets(r: &Routine) -> u32 {
    r.ex.iter().map(|e| e.sets).sum()
}

/// Rough session length in minutes: ~45 s of work plus the rest period per set.
fn routine_minutes(r: &Routine) -> u32 {
    let secs: u32 = r.ex.iter().map(|e| e.sets * (45 + e.rest)).sum();
    (secs + 30) / 60
}

impl Ctrl {
    /// Handles Train-tab actions. Returns false when `name` is not one of them.
    pub(super) fn train_act(&mut self, name: &str, i: i32) -> bool {
        let idx = i.max(0) as usize;
        let wd = self.today().weekday();
        match name {
            "today-open" => {
                if let Some(r) = self.eng.s.train.routine_for_weekday(wd).cloned() {
                    self.open_editor(r);
                }
            }
            "day-open" => {
                self.tr.day_sel = idx.min(6);
                self.open_sheet("day");
            }
            "day-set" => {
                let t = &mut self.eng.s.train;
                t.week[self.tr.day_sel] = if idx == 0 { 0 } else { t.routines.get(idx - 1).map_or(0, |r| r.id) };
                self.open_sheet("");
            }
            "routine-new" => self.open_editor(Routine { id: 0, name: String::new(), ex: vec![] }),
            "routine-edit" => {
                if let Some(r) = self.eng.s.train.routines.get(idx).cloned() {
                    self.open_editor(r);
                }
            }
            "re-sets" => {
                let (n, plus) = (idx / 2, idx % 2 == 1);
                if let Some(e) = self.tr.edit.as_mut().and_then(|r| r.ex.get_mut(n)) {
                    e.sets = if plus { (e.sets + 1).min(10) } else { e.sets.saturating_sub(1).max(1) };
                }
            }
            "re-remove" => {
                if let Some(r) = self.tr.edit.as_mut() {
                    if idx < r.ex.len() {
                        r.ex.remove(idx);
                    }
                }
            }
            "re-day" => {
                if idx < 7 {
                    self.tr.edit_days[idx] = !self.tr.edit_days[idx];
                }
            }
            "re-add" => {
                self.keep_editor_name();
                self.nav("library");
                self.tr.lib_pick = true;
            }
            "routine-save" => self.save_routine(),
            "routine-delete" => {
                if let Some(r) = self.tr.edit.take() {
                    let t = &mut self.eng.s.train;
                    t.routines.retain(|x| x.id != r.id);
                    for d in t.week.iter_mut().filter(|d| **d == r.id) {
                        *d = 0;
                    }
                    self.open_sheet("");
                    self.toast("Routine deleted");
                }
            }
            "sheet-plans" => self.open_sheet("plans"),
            "plan-add" => {
                let plan = StarterPlan::ALL[idx.min(3)];
                if self.eng.s.train.add_plan(plan, Catalog::builtin()) {
                    self.open_sheet("");
                    self.toast(&format!("{} added", plan.name()));
                } else {
                    self.toast("Some exercises are missing from the catalogue");
                }
            }
            "lib-search" => {}
            "lib-body" => self.tr.lib_body = idx,
            "lib-equip" => self.tr.lib_equip = idx,
            "lib-favs" => self.tr.lib_favs = !self.tr.lib_favs,
            "lib-fav" => {
                let id = self.tr.lib_ids.borrow().get(idx).cloned();
                if let Some(id) = id {
                    self.toggle_fav(&id);
                }
            }
            "lib-open" => {
                let Some(id) = self.tr.lib_ids.borrow().get(idx).cloned() else { return true };
                if self.tr.lib_pick {
                    if let Some(r) = self.tr.edit.as_mut() {
                        r.ex.push(RoutineEx { ex: id, ..RoutineEx::default() });
                    }
                    self.back();
                } else {
                    self.tr.ex_sel = id;
                    self.nav("exercise");
                }
            }
            "ex-fav" => {
                let id = self.tr.ex_sel.clone();
                self.toggle_fav(&id);
            }
            _ => return self.session_act(name, i),
        }
        true
    }

    fn toggle_fav(&mut self, id: &str) {
        let f = &mut self.eng.s.train.favs;
        match f.iter().position(|x| x == id) {
            Some(p) => {
                f.remove(p);
            }
            None => f.push(id.to_string()),
        }
    }

    fn open_editor(&mut self, r: Routine) {
        let t = &self.eng.s.train;
        for d in 0..7 {
            self.tr.edit_days[d] = r.id != 0 && t.week[d] == r.id;
        }
        let name = r.name.clone();
        self.tr.edit = Some(r);
        self.with_ui(|ui| ui.global::<AppState>().set_f_routine(ss(&name)));
        self.open_sheet("routine");
    }

    /// Copies the name typed in the sheet into the draft (before the sheet is left or saved).
    fn keep_editor_name(&mut self) {
        let name = self.with_ui_get(|st| st.get_f_routine().to_string());
        if let Some(r) = self.tr.edit.as_mut() {
            r.name = name;
        }
    }

    /// Called after returning from the library: show the editor again if a draft is open.
    pub(super) fn reopen_editor(&mut self) {
        if let Some(r) = self.tr.edit.as_ref() {
            let name = r.name.clone();
            self.with_ui(|ui| ui.global::<AppState>().set_f_routine(ss(&name)));
            self.open_sheet("routine");
        }
    }

    fn save_routine(&mut self) {
        self.keep_editor_name();
        let Some(mut r) = self.tr.edit.clone() else { return };
        r.name = r.name.trim().to_string();
        if r.name.is_empty() {
            self.toast("Name your routine first");
            return;
        }
        if r.ex.is_empty() {
            self.toast("Add at least one exercise");
            return;
        }
        let days = self.tr.edit_days;
        let t = &mut self.eng.s.train;
        if r.id == 0 {
            r.id = t.alloc_id();
            t.routines.push(r.clone());
        } else if let Some(slot) = t.routines.iter_mut().find(|x| x.id == r.id) {
            *slot = r.clone();
        }
        for (d, on) in days.iter().enumerate() {
            if *on {
                t.week[d] = r.id;
            } else if t.week[d] == r.id {
                t.week[d] = 0;
            }
        }
        self.tr.edit = None;
        self.open_sheet("");
        self.toast("Routine saved");
    }

    // ------------------------------------------------------------------ refresh

    pub(super) fn refresh_train(&self) {
        let t = &self.eng.s.train;
        let now = clock::now();
        let wd = now.date.weekday();
        let today_r = t.routine_for_weekday(wd);

        let mut week = vec![];
        let (mut planned, mut done) = (0, 0);
        for d in 0..7usize {
            let date = now.date.add_days(d as i64 - wd as i64);
            let r = t.routine(t.week[d]);
            let trained = t.trained_on(&date.iso());
            planned += r.is_some() as u32;
            done += (r.is_some() && trained) as u32;
            week.push(WeekCell {
                label: ss(DAY_LETTERS[d]),
                planned: ss(r.map(|r| initial(&r.name)).unwrap_or_default()),
                today: d == wd,
                trained,
            });
        }
        let routines: Vec<RoutineItem> = t
            .routines
            .iter()
            .map(|r| RoutineItem {
                name: ss(&r.name),
                sub: ss(format!("{} exercises · {} sets · ~{} min", r.ex.len(), routine_sets(r), routine_minutes(r))),
                today: today_r.is_some_and(|x| x.id == r.id),
                id: r.id as i32,
                count: ss(format!("{} exercises", r.ex.len())),
            })
            .collect();
        let today_name = today_r.map(|r| r.name.clone()).unwrap_or_default();
        let today_sub = today_r
            .map(|r| format!("{} exercises · {} sets · ~{} min", r.ex.len(), routine_sets(r), routine_minutes(r)))
            .unwrap_or_default();
        let note = if planned == 0 { "No plan yet".to_string() } else { format!("{done} of {planned} done") };
        let plan_names: Vec<SharedString> = StarterPlan::ALL.iter().map(|p| ss(p.name())).collect();
        let plan_desc: Vec<SharedString> = PLAN_DESC.iter().map(ss).collect();
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_train_date(ss(format!("{} · {} {}", now.date.weekday_name(), now.date.d, now.date.month_long().chars().take(3).collect::<String>()).to_uppercase()));
            st.set_train_has_today(today_r.is_some());
            st.set_train_today_name(ss(&today_name));
            st.set_train_today_sub(ss(&today_sub));
            st.set_train_week_note(ss(&note));
            st.set_train_week(sync(st.get_train_week(), week));
            st.set_routines(model(routines));
            st.set_plan_names(model(plan_names));
            st.set_plan_desc(model(plan_desc));
        });
        self.refresh_workout();
        self.refresh_library();
        self.refresh_exercise();
        self.refresh_editor();
    }

    fn refresh_library(&self) {
        let cat = Catalog::builtin();
        let t = &self.eng.s.train;
        let bodies = cat.body_parts();
        let equips = cat.equipment();
        let body = self.tr.lib_body.checked_sub(1).and_then(|i| bodies.get(i)).cloned();
        let equip = self.tr.lib_equip.checked_sub(1).and_then(|i| equips.get(i)).cloned();
        let query = self.with_ui_get(|st| st.get_lib_query().to_string());
        let hits = cat.search(&Filter { query: &query, body_part: body.as_deref(), target: None, equipment: equip.as_deref() });
        let hits: Vec<_> = hits.into_iter().filter(|e| !self.tr.lib_favs || t.favs.contains(&e.id)).collect();
        let total = hits.len();
        let rows: Vec<ExItem> = hits
            .iter()
            .take(LIB_CAP)
            .map(|e| ExItem {
                name: ss(title_case(&e.name)),
                meta: ss(format!("{} · {} · {}", title_case(&e.body_part), title_case(&e.target), title_case(&e.equipment))),
                fav: t.favs.contains(&e.id),
            })
            .collect();
        let ids: Vec<String> = hits.iter().take(LIB_CAP).map(|e| e.id.clone()).collect();
        let count = if total > LIB_CAP { format!("Showing {LIB_CAP} of {total}") } else { format!("{total} exercises") };
        let b = choice_list("All", bodies, self.tr.lib_body);
        let e = choice_list("Any equipment", equips, self.tr.lib_equip);
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_lib_pick(self.tr.lib_pick);
            st.set_lib_favs(self.tr.lib_favs);
            st.set_lib_count(ss(&count));
            st.set_lib_bodies(model(b));
            st.set_lib_equips(model(e));
            st.set_lib_results(model(rows));
        });
        *self.tr.lib_ids.borrow_mut() = ids;
    }

    fn refresh_exercise(&self) {
        let t = &self.eng.s.train;
        let Some(ex) = Catalog::builtin().get(&self.tr.ex_sel) else { return };
        let u = t.unit;
        let fmt = |kg: f64| format!("{} {}", weight(u.from_kg(kg)), u.label());

        let mut sess: Vec<_> = t.sessions.iter().filter(|s| s.ex.iter().any(|e| e.ex == ex.id)).collect();
        sess.sort_by(|a, b| (b.date.as_str(), b.id).cmp(&(a.date.as_str(), a.id)));
        let heaviest = t
            .sessions
            .iter()
            .flat_map(|s| &s.ex)
            .filter(|e| e.ex == ex.id)
            .flat_map(|e| &e.sets)
            .filter(|r| r.done && r.r > 0)
            .map(|r| r.w)
            .fold(0.0, f64::max);
        let numbers = vec![
            pair("Best estimated 1RM", t.best_1rm(&ex.id).map(&fmt).unwrap_or_else(|| "—".into()), ""),
            pair("Heaviest set", if heaviest > 0.0 { fmt(heaviest) } else { "—".into() }, ""),
            pair("Sessions logged", sess.len().to_string(), ""),
            pair("Last trained", sess.first().map(|s| s.date.clone()).unwrap_or_else(|| "—".into()), ""),
        ];
        let history: Vec<Pair> = sess
            .iter()
            .take(5)
            .map(|s| {
                let sets: Vec<String> = s
                    .ex
                    .iter()
                    .filter(|e| e.ex == ex.id)
                    .flat_map(|e| &e.sets)
                    .filter(|r| r.done && r.r > 0)
                    .map(|r| format!("{} × {}", weight(u.from_kg(r.w)), r.r))
                    .collect();
                pair(&s.date, sets.join(", "), "")
            })
            .collect();
        let g = t.suggest_for(&RoutineEx { ex: ex.id.clone(), ..RoutineEx::default() });
        let target = if g.weight > 0.0 { format!("{} × {}", fmt(g.weight), g.reps) } else { format!("{} reps", g.reps) };
        let tags: Vec<SharedString> = [&ex.body_part, &ex.target, &ex.equipment].iter().map(|s| ss(title_case(s))).collect();
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_ex_name(ss(title_case(&ex.name)));
            st.set_ex_tags(model(tags));
            st.set_ex_fav(t.favs.contains(&ex.id));
            st.set_ex_numbers(model(numbers));
            st.set_ex_target(ss(&target));
            st.set_ex_target_why(ss(&g.why));
            st.set_ex_history(model(history));
        });
    }

    fn refresh_editor(&self) {
        let t = &self.eng.s.train;
        let cat = Catalog::builtin();
        let wd = self.today().weekday();
        let (title, existing, items, days) = match self.tr.edit.as_ref() {
            Some(r) => (
                if r.id == 0 { "New routine" } else { "Edit routine" },
                r.id != 0,
                r.ex
                    .iter()
                    .map(|e| EditEx {
                        name: ss(cat.get(&e.ex).map(|c| title_case(&c.name)).unwrap_or_else(|| e.ex.clone())),
                        detail: ss(if e.rmin == e.rmax {
                            format!("{} × {} · rest {}s", e.sets, e.rmin, e.rest)
                        } else {
                            format!("{} × {}–{} · rest {}s", e.sets, e.rmin, e.rmax, e.rest)
                        }),
                    })
                    .collect::<Vec<_>>(),
                (0..7).map(|d| ChoiceItem { label: ss(DAY_LETTERS[d]), on: self.tr.edit_days[d] }).collect::<Vec<_>>(),
            ),
            None => ("New routine", false, vec![], (0..7).map(|d| ChoiceItem { label: ss(DAY_LETTERS[d]), on: false }).collect()),
        };
        let current = t.week[self.tr.day_sel.min(6)];
        let mut opts = vec![ChoiceItem { label: ss("Rest day"), on: current == 0 }];
        opts.extend(t.routines.iter().map(|r| ChoiceItem { label: ss(&r.name), on: r.id == current }));
        let day_name = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"][self.tr.day_sel.min(6)];
        let _ = wd;
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_re_title(ss(title));
            st.set_re_existing(existing);
            st.set_re_items(sync(st.get_re_items(), items));
            st.set_re_days(sync(st.get_re_days(), days));
            st.set_day_title(ss(format!("Plan {day_name}")));
            st.set_day_options(model(opts));
        });
    }
}
