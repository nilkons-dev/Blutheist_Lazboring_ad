//! Training data: routines, logged sessions, body measurements and the helpers around them.
//!
//! Conventions: every weight is stored in **kg**; `Unit` only converts for display. Weekday
//! indexes follow `clock::Date::weekday()` (0 = Sunday). Every field has a default so saves
//! written by older app versions keep loading.

use crate::catalog::Catalog;
use crate::onerm::{self, Formula};
use crate::plates::PlateSetup;
use crate::progression::{self, WorkSet};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const KG_PER_LB: f64 = 0.453_592_37;

/// Tape-measurement sites offered on the Body screen. `BodyEntry::cm` stores them lower-case.
pub const MEASURES: [&str; 6] = ["chest", "waist", "hips", "arm", "thigh", "neck"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    #[default]
    Kg,
    Lb,
}

impl Unit {
    pub fn label(self) -> &'static str {
        match self {
            Unit::Kg => "kg",
            Unit::Lb => "lb",
        }
    }

    pub fn from_kg(self, kg: f64) -> f64 {
        match self {
            Unit::Kg => kg,
            Unit::Lb => kg / KG_PER_LB,
        }
    }

    pub fn to_kg(self, v: f64) -> f64 {
        match self {
            Unit::Kg => v,
            Unit::Lb => v * KG_PER_LB,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetKind {
    #[default]
    Normal,
    Warmup,
}

/// One logged set.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetRow {
    /// kg
    pub w: f64,
    pub r: u32,
    pub kind: SetKind,
    pub done: bool,
    /// Reps in reserve; RPE is `10 - rir`.
    pub rir: Option<u8>,
}

impl SetRow {
    pub fn rpe(&self) -> Option<u8> {
        self.rir.map(|r| 10u8.saturating_sub(r))
    }

    pub fn counts(&self) -> bool {
        self.done && self.kind == SetKind::Normal && self.r > 0
    }
}

/// One exercise inside a routine template.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoutineEx {
    pub ex: String,
    pub sets: u32,
    pub rmin: u32,
    pub rmax: u32,
    /// Rest between sets, seconds.
    pub rest: u32,
    /// Exercises sharing a non-zero group form a superset.
    pub group: u32,
    pub warmup: bool,
    pub mode: progression::Mode,
}

impl Default for RoutineEx {
    fn default() -> Self {
        RoutineEx { ex: String::new(), sets: 3, rmin: 8, rmax: 12, rest: 90, group: 0, warmup: false, mode: progression::Mode::Double }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Routine {
    pub id: u32,
    pub name: String,
    pub ex: Vec<RoutineEx>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionEx {
    pub ex: String,
    pub sets: Vec<SetRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub id: u32,
    /// ISO date (yyyy-mm-dd).
    pub date: String,
    pub routine: u32,
    pub name: String,
    pub secs: u32,
    /// Unix time (seconds) the workout started; 0 for sessions that were not timed.
    pub t0: u64,
    pub ex: Vec<SessionEx>,
}

impl Session {
    /// Total kg lifted: sum of weight x reps over finished working sets.
    pub fn volume(&self) -> f64 {
        self.ex.iter().flat_map(|e| &e.sets).filter(|s| s.counts()).map(|s| s.w * s.r as f64).sum()
    }

    pub fn work_sets(&self) -> usize {
        self.ex.iter().flat_map(|e| &e.sets).filter(|s| s.counts()).count()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BodyEntry {
    pub date: String,
    /// Body weight, kg (0 = not recorded that day).
    pub kg: f64,
    /// Tape measurements in cm, e.g. "waist" -> 82.0.
    pub cm: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Modules {
    pub effort: bool,
    pub plates: bool,
    pub body: bool,
}

impl Default for Modules {
    fn default() -> Self {
        Modules { effort: true, plates: true, body: true }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkoutState {
    pub unit: Unit,
    pub formula: Formula,
    pub modules: Modules,
    pub plates: PlateSetup,
    pub routines: Vec<Routine>,
    /// Routine id for each weekday (0 = Sunday); 0 = rest day.
    pub week: [u32; 7],
    pub sessions: Vec<Session>,
    /// Workout in progress, kept so a crash or app switch never loses it.
    pub active: Option<Session>,
    pub body: Vec<BodyEntry>,
    pub goal_kg: Option<f64>,
    /// Favourite exercise ids.
    pub favs: Vec<String>,
    /// Smallest weight jump used by progression, kg.
    pub step: f64,
    pub next_id: u32,
}

impl Default for WorkoutState {
    fn default() -> Self {
        WorkoutState {
            unit: Unit::Kg,
            formula: Formula::Epley,
            modules: Modules::default(),
            plates: PlateSetup::kg(),
            routines: Vec::new(),
            week: [0; 7],
            sessions: Vec::new(),
            active: None,
            body: Vec::new(),
            goal_kg: None,
            favs: Vec::new(),
            step: 2.5,
            next_id: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrKind {
    /// Heaviest weight lifted for at least one rep.
    Weight,
    /// Highest estimated 1RM.
    OneRm,
    /// Highest weight x reps in a single set.
    SetVolume,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pr {
    pub ex: String,
    pub kind: PrKind,
    pub value: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StarterPlan {
    PushPullLegs,
    UpperLower,
    FullBody,
    FiveByFive,
}

impl StarterPlan {
    pub const ALL: [StarterPlan; 4] = [StarterPlan::PushPullLegs, StarterPlan::UpperLower, StarterPlan::FullBody, StarterPlan::FiveByFive];

    pub fn name(self) -> &'static str {
        match self {
            StarterPlan::PushPullLegs => "Push / Pull / Legs",
            StarterPlan::UpperLower => "Upper / Lower",
            StarterPlan::FullBody => "Full Body",
            StarterPlan::FiveByFive => "5x5 Strength",
        }
    }
}

type Row = (&'static str, u32, u32, u32, u32); // exercise name, sets, rmin, rmax, rest seconds

fn plan_def(p: StarterPlan) -> (Vec<(&'static str, Vec<Row>)>, [usize; 7]) {
    // week values are 1-based indexes into the routine list; 0 = rest. Index 0 = Sunday.
    match p {
        StarterPlan::PushPullLegs => (
            vec![
                ("Push", vec![
                    ("barbell bench press", 4, 6, 10, 150),
                    ("dumbbell shoulder press", 3, 8, 12, 120),
                    ("incline dumbbell press", 3, 8, 12, 90),
                    ("dumbbell lateral raise", 3, 12, 15, 60),
                    ("cable triceps pushdown", 3, 10, 15, 60),
                ]),
                ("Pull", vec![
                    ("barbell bent over row", 4, 6, 10, 150),
                    ("lat pulldown", 3, 8, 12, 90),
                    ("seated cable row", 3, 8, 12, 90),
                    ("face pull", 3, 12, 15, 60),
                    ("dumbbell curl", 3, 10, 15, 60),
                ]),
                ("Legs", vec![
                    ("barbell back squat", 4, 5, 8, 180),
                    ("romanian deadlift", 3, 8, 10, 120),
                    ("leg press", 3, 10, 15, 90),
                    ("lying leg curl", 3, 10, 15, 60),
                    ("standing calf raise", 4, 10, 15, 60),
                ]),
            ],
            [0, 1, 2, 3, 1, 2, 3],
        ),
        StarterPlan::UpperLower => (
            vec![
                ("Upper", vec![
                    ("barbell bench press", 4, 6, 10, 150),
                    ("barbell bent over row", 4, 6, 10, 150),
                    ("dumbbell shoulder press", 3, 8, 12, 90),
                    ("lat pulldown", 3, 8, 12, 90),
                    ("dumbbell curl", 2, 10, 15, 60),
                    ("cable triceps pushdown", 2, 10, 15, 60),
                ]),
                ("Lower", vec![
                    ("barbell back squat", 4, 5, 8, 180),
                    ("romanian deadlift", 3, 8, 10, 120),
                    ("leg press", 3, 10, 15, 90),
                    ("lying leg curl", 3, 10, 15, 60),
                    ("standing calf raise", 4, 10, 15, 60),
                ]),
            ],
            [0, 1, 2, 0, 1, 2, 0],
        ),
        StarterPlan::FullBody => (
            vec![
                ("Full Body A", vec![
                    ("barbell back squat", 3, 5, 8, 150),
                    ("barbell bench press", 3, 6, 10, 120),
                    ("barbell bent over row", 3, 6, 10, 120),
                    ("plank", 3, 1, 1, 60),
                ]),
                ("Full Body B", vec![
                    ("barbell deadlift", 3, 3, 5, 180),
                    ("barbell overhead press", 3, 6, 10, 120),
                    ("lat pulldown", 3, 8, 12, 90),
                    ("goblet squat", 3, 10, 12, 90),
                ]),
            ],
            [0, 1, 0, 2, 0, 1, 0],
        ),
        StarterPlan::FiveByFive => (
            vec![
                ("Workout A", vec![
                    ("barbell back squat", 5, 5, 5, 180),
                    ("barbell bench press", 5, 5, 5, 180),
                    ("barbell bent over row", 5, 5, 5, 180),
                ]),
                ("Workout B", vec![
                    ("barbell back squat", 5, 5, 5, 180),
                    ("barbell overhead press", 5, 5, 5, 180),
                    ("barbell deadlift", 1, 5, 5, 240),
                ]),
            ],
            [0, 1, 0, 2, 0, 1, 0],
        ),
    }
}

fn date_key(s: &Session) -> (&str, u32) {
    (s.date.as_str(), s.id)
}

impl WorkoutState {
    pub fn alloc_id(&mut self) -> u32 {
        let used = self.routines.iter().map(|r| r.id).chain(self.sessions.iter().map(|s| s.id)).chain(self.active.iter().map(|s| s.id)).max().unwrap_or(0);
        self.next_id = self.next_id.max(used + 1);
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn routine(&self, id: u32) -> Option<&Routine> {
        self.routines.iter().find(|r| r.id == id)
    }

    /// The routine planned for a weekday (0 = Sunday), if any.
    pub fn routine_for_weekday(&self, weekday: usize) -> Option<&Routine> {
        self.routine(*self.week.get(weekday)?)
    }

    /// Adds a starter plan's routines and sets the weekly schedule. Returns false (and changes
    /// nothing) if the catalogue lacks one of the plan's exercises.
    pub fn add_plan(&mut self, plan: StarterPlan, cat: &Catalog) -> bool {
        let (defs, week) = plan_def(plan);
        let mut built = Vec::new();
        for (name, rows) in &defs {
            let mut ex = Vec::new();
            for &(en, sets, rmin, rmax, rest) in rows {
                let Some(e) = cat.find_by_name(en) else { return false };
                let mode = if rmin == rmax { progression::Mode::Linear } else { progression::Mode::Double };
                ex.push(RoutineEx { ex: e.id.clone(), sets, rmin, rmax, rest, mode, ..RoutineEx::default() });
            }
            built.push((name.to_string(), ex));
        }
        let ids: Vec<u32> = built.iter().map(|_| self.alloc_id()).collect();
        for ((name, ex), &id) in built.into_iter().zip(&ids) {
            self.routines.push(Routine { id, name, ex });
        }
        for (d, &w) in week.iter().enumerate() {
            self.week[d] = if w == 0 { 0 } else { ids[w - 1] };
        }
        true
    }

    fn sorted_sessions(&self) -> Vec<&Session> {
        let mut v: Vec<&Session> = self.sessions.iter().collect();
        v.sort_by(|a, b| date_key(b).cmp(&date_key(a)));
        v
    }

    /// Working sets of `ex` from past sessions, newest session first.
    pub fn history_for(&self, ex: &str) -> Vec<Vec<WorkSet>> {
        self.sorted_sessions()
            .into_iter()
            .filter_map(|s| {
                let sets: Vec<WorkSet> = s
                    .ex
                    .iter()
                    .filter(|e| e.ex == ex)
                    .flat_map(|e| &e.sets)
                    .filter(|r| r.counts())
                    .map(|r| WorkSet { w: r.w, r: r.r })
                    .collect();
                (!sets.is_empty()).then_some(sets)
            })
            .collect()
    }

    /// Last session's sets for this exercise, used to pre-fill weight and reps.
    pub fn last_sets(&self, ex: &str) -> Vec<WorkSet> {
        self.history_for(ex).into_iter().next().unwrap_or_default()
    }

    /// Next-target suggestion for an exercise of a routine.
    pub fn suggest_for(&self, rx: &RoutineEx) -> progression::Suggestion {
        let cfg = progression::Config { mode: rx.mode, rmin: rx.rmin, rmax: rx.rmax, step: self.step, ..progression::Config::default() };
        progression::suggest(&cfg, &self.history_for(&rx.ex))
    }

    /// Personal records set by `s` compared with every earlier saved session. An exercise done
    /// for the first time sets a baseline, not a record.
    pub fn prs(&self, s: &Session) -> Vec<Pr> {
        let before: Vec<&Session> = self.sessions.iter().filter(|o| date_key(o) < date_key(s)).collect();
        let mut out = Vec::new();
        for ex in s.ex.iter().map(|e| e.ex.as_str()).collect::<std::collections::BTreeSet<_>>() {
            let old: Vec<&SetRow> = before.iter().flat_map(|o| &o.ex).filter(|e| e.ex == ex).flat_map(|e| &e.sets).filter(|r| r.counts()).collect();
            if old.is_empty() {
                continue;
            }
            let new: Vec<&SetRow> = s.ex.iter().filter(|e| e.ex == ex).flat_map(|e| &e.sets).filter(|r| r.counts()).collect();
            let best = |rows: &[&SetRow], f: &dyn Fn(&SetRow) -> f64| rows.iter().map(|r| f(r)).fold(0.0, f64::max);
            let e1 = |r: &SetRow| onerm::estimate(self.formula, r.w, r.r).unwrap_or(0.0);
            let vol = |r: &SetRow| r.w * r.r as f64;
            let wt = |r: &SetRow| r.w;
            let checks: [(PrKind, &dyn Fn(&SetRow) -> f64); 3] = [(PrKind::Weight, &wt), (PrKind::OneRm, &e1), (PrKind::SetVolume, &vol)];
            for (kind, f) in checks {
                let (o, n) = (best(&old, f), best(&new, f));
                if n > o + 1e-9 {
                    out.push(Pr { ex: ex.to_string(), kind, value: n });
                }
            }
        }
        out
    }

    /// Builds the session for a routine, pre-filled from history: working sets use the progression
    /// suggestion (or last time's numbers), warm-up sets ramp up to it. Returns None for an
    /// unknown routine. The caller stores the result in `active`.
    pub fn start_session(&self, routine_id: u32, date: &str, t0: u64) -> Option<Session> {
        let r = self.routine(routine_id)?;
        let ex = r
            .ex
            .iter()
            .map(|rx| {
                let g = self.suggest_for(rx);
                let (w, reps) = if g.weight > 0.0 { (g.weight, g.reps) } else { (self.last_sets(&rx.ex).first().map_or(0.0, |s| s.w), g.reps) };
                let mut sets = Vec::new();
                if rx.warmup && w > 0.0 {
                    let round = |x: f64| if self.step > 0.0 { (x / self.step).round() * self.step } else { x };
                    sets.push(SetRow { w: round(w * 0.5), r: 8, kind: SetKind::Warmup, ..SetRow::default() });
                    sets.push(SetRow { w: round(w * 0.75), r: 4, kind: SetKind::Warmup, ..SetRow::default() });
                }
                for _ in 0..rx.sets.max(1) {
                    sets.push(SetRow { w, r: reps, ..SetRow::default() });
                }
                SessionEx { ex: rx.ex.clone(), sets }
            })
            .collect();
        Some(Session { id: 0, date: date.to_string(), routine: r.id, name: r.name.clone(), secs: 0, t0, ex })
    }

    /// If `set` (just completed) beats everything logged before for this exercise — saved
    /// sessions plus `earlier` sets from the workout in progress — returns the record type.
    /// A first-ever lift is a baseline, not a record.
    pub fn set_pr(&self, ex: &str, set: &SetRow, earlier: &[SetRow]) -> Option<PrKind> {
        if !set.counts() {
            return None;
        }
        let mut old: Vec<&SetRow> = self.sessions.iter().flat_map(|s| &s.ex).filter(|e| e.ex == ex).flat_map(|e| &e.sets).filter(|r| r.counts()).collect();
        if old.is_empty() {
            return None;
        }
        old.extend(earlier.iter().filter(|r| r.counts()));
        let max = |f: &dyn Fn(&SetRow) -> f64| old.iter().map(|r| f(r)).fold(0.0, f64::max);
        let e1 = |r: &SetRow| onerm::estimate(self.formula, r.w, r.r).unwrap_or(0.0);
        if set.w > max(&|r| r.w) + 1e-9 {
            Some(PrKind::Weight)
        } else if e1(set) > max(&e1) + 1e-9 {
            Some(PrKind::OneRm)
        } else if set.w * set.r as f64 > max(&|r| r.w * r.r as f64) + 1e-9 {
            Some(PrKind::SetVolume)
        } else {
            None
        }
    }

    /// Best estimated 1RM ever logged for an exercise.
    pub fn best_1rm(&self, ex: &str) -> Option<f64> {
        self.sessions
            .iter()
            .flat_map(|s| &s.ex)
            .filter(|e| e.ex == ex)
            .flat_map(|e| &e.sets)
            .filter(|r| r.counts())
            .filter_map(|r| onerm::estimate(self.formula, r.w, r.r))
            .fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v))))
    }

    /// Saves a finished session (replacing one with the same id) and clears the active workout.
    pub fn finish(&mut self, mut s: Session) {
        if s.id == 0 {
            s.id = self.alloc_id();
        }
        self.active = None;
        match self.sessions.iter_mut().find(|o| o.id == s.id) {
            Some(slot) => *slot = s,
            None => self.sessions.push(s),
        }
    }

    pub fn delete_session(&mut self, id: u32) -> bool {
        let n = self.sessions.len();
        self.sessions.retain(|s| s.id != id);
        self.sessions.len() != n
    }

    /// True if any finished session happened on this ISO date.
    pub fn trained_on(&self, date: &str) -> bool {
        self.sessions.iter().any(|s| s.date == date && s.work_sets() > 0)
    }

    /// Records (or replaces) the body entry for a date; keeps the list sorted by date.
    pub fn log_body(&mut self, e: BodyEntry) {
        match self.body.iter_mut().find(|b| b.date == e.date) {
            Some(slot) => *slot = e,
            None => self.body.push(e),
        }
        self.body.sort_by(|a, b| a.date.cmp(&b.date));
    }

    /// Latest recorded body weight, kg.
    pub fn latest_kg(&self) -> Option<f64> {
        self.body.iter().rev().find(|b| b.kg > 0.0).map(|b| b.kg)
    }
}

impl WorkoutState {
    // ------------------------------------------------------------------ history

    /// Saved sessions, newest first (by date, then id).
    pub fn sessions_desc(&self) -> Vec<&Session> {
        self.sorted_sessions()
    }

    pub fn session(&self, id: u32) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }

    /// Nudges one set of a saved session: `dw_kg` changes the weight (never below 0), `dr` the
    /// reps (kept within 0..=99). Returns false for an unknown session/exercise/set.
    pub fn adjust_set(&mut self, id: u32, ex: usize, set: usize, dw_kg: f64, dr: i32) -> bool {
        let Some(row) = self.sessions.iter_mut().find(|s| s.id == id).and_then(|s| s.ex.get_mut(ex)).and_then(|e| e.sets.get_mut(set)) else {
            return false;
        };
        row.w = (((row.w + dw_kg).max(0.0)) * 1000.0).round() / 1000.0;
        row.r = (row.r as i32 + dr).clamp(0, 99) as u32;
        true
    }

    /// Removes one set of a saved session. An exercise left without sets is dropped, and a session
    /// left without exercises is deleted. Returns false for an unknown session/exercise/set.
    pub fn remove_set(&mut self, id: u32, ex: usize, set: usize) -> bool {
        let Some(s) = self.sessions.iter_mut().find(|s| s.id == id) else { return false };
        let Some(e) = s.ex.get_mut(ex) else { return false };
        if set >= e.sets.len() {
            return false;
        }
        e.sets.remove(set);
        if e.sets.is_empty() {
            s.ex.remove(ex);
        }
        if s.ex.is_empty() {
            self.delete_session(id);
        }
        true
    }

    /// Moves a saved session to another ISO date. False if the date is invalid or the id unknown.
    pub fn move_session(&mut self, id: u32, date: &str) -> bool {
        if crate::clock::Date::parse_iso(date).is_none() {
            return false;
        }
        match self.sessions.iter_mut().find(|s| s.id == id) {
            Some(s) => {
                s.date = date.to_string();
                true
            }
            None => false,
        }
    }

    /// Logs a workout that was done earlier: the routine's sets, pre-filled like a live workout
    /// (without warm-ups) and already ticked, saved on `date`. The caller then edits the numbers.
    /// Returns the new session id, or None for an unknown routine or invalid date.
    pub fn log_past(&mut self, routine_id: u32, date: &str) -> Option<u32> {
        crate::clock::Date::parse_iso(date)?;
        let mut s = self.start_session(routine_id, date, 0)?;
        for e in &mut s.ex {
            e.sets.retain(|r| r.kind == SetKind::Normal);
            for r in &mut e.sets {
                r.done = true;
            }
        }
        s.id = self.alloc_id();
        let id = s.id;
        self.sessions.push(s);
        Some(id)
    }

    /// Finished working sets logged on an ISO date (drives the activity heat-map).
    pub fn work_sets_on(&self, date: &str) -> usize {
        self.sessions.iter().filter(|s| s.date == date).map(|s| s.work_sets()).sum()
    }

    // ---------------------------------------------------------------------- body

    pub fn body_on(&self, date: &str) -> Option<&BodyEntry> {
        self.body.iter().find(|b| b.date == date)
    }

    /// Stores today's weight without touching that day's measurements. A weight of 0 clears it;
    /// an entry left with neither weight nor measurements is removed.
    pub fn set_body_kg(&mut self, date: &str, kg: f64) {
        let mut e = self.body_on(date).cloned().unwrap_or_else(|| BodyEntry { date: date.to_string(), ..BodyEntry::default() });
        e.kg = if kg > 0.0 { (kg * 100.0).round() / 100.0 } else { 0.0 };
        if e.kg == 0.0 && e.cm.is_empty() {
            self.remove_body(date);
        } else {
            self.log_body(e);
        }
    }

    /// Stores one tape measurement (cm) for a date; 0 or less removes it.
    pub fn set_body_cm(&mut self, date: &str, key: &str, cm: f64) {
        let mut e = self.body_on(date).cloned().unwrap_or_else(|| BodyEntry { date: date.to_string(), ..BodyEntry::default() });
        if cm > 0.0 {
            e.cm.insert(key.to_string(), (cm * 10.0).round() / 10.0);
        } else {
            e.cm.remove(key);
        }
        if e.kg == 0.0 && e.cm.is_empty() {
            self.remove_body(date);
        } else {
            self.log_body(e);
        }
    }

    pub fn remove_body(&mut self, date: &str) -> bool {
        let n = self.body.len();
        self.body.retain(|b| b.date != date);
        self.body.len() != n
    }

    /// (date, kg) for every day with a recorded weight, oldest first.
    pub fn kg_series(&self) -> Vec<(&str, f64)> {
        self.body.iter().filter(|b| b.kg > 0.0).map(|b| (b.date.as_str(), b.kg)).collect()
    }

    /// (date, cm) for one measurement, oldest first.
    pub fn cm_series(&self, key: &str) -> Vec<(&str, f64)> {
        self.body.iter().filter_map(|b| b.cm.get(key).map(|&v| (b.date.as_str(), v))).collect()
    }

    // --------------------------------------------------------------------- units

    /// Switches the display unit. Stored weights stay in kg. A stock plate setup swaps to the new
    /// unit's stock; a customised one is converted weight by weight.
    pub fn set_unit(&mut self, u: Unit) {
        if u == self.unit {
            return;
        }
        self.plates = if self.plates.is_stock() {
            match u {
                Unit::Kg => PlateSetup::kg(),
                Unit::Lb => PlateSetup::lb(),
            }
        } else {
            self.plates.converted(u.from_kg(self.unit.to_kg(1.0)))
        };
        self.unit = u;
    }
}

impl WorkoutState {
    // --------------------------------------------------------------------- stats

    /// Total kg lifted per week (weeks start on Sunday), oldest first, the last entry being the
    /// week that contains `today`.
    pub fn weekly_volume(&self, today: crate::clock::Date, weeks: usize) -> Vec<f64> {
        let mut out = vec![0.0; weeks];
        if weeks == 0 {
            return out;
        }
        let this_week = today.to_days() - today.weekday() as i64;
        for s in &self.sessions {
            let Some(d) = crate::clock::Date::parse_iso(&s.date) else { continue };
            let ago = (this_week - (d.to_days() - d.weekday() as i64)) / 7;
            if (0..weeks as i64).contains(&ago) {
                out[weeks - 1 - ago as usize] += s.volume();
            }
        }
        out
    }

    /// Best estimated one-rep max (kg) per day for one exercise, oldest first. Only finished
    /// working sets count.
    pub fn best_1rm_series(&self, ex: &str, f: crate::onerm::Formula) -> Vec<(String, f64)> {
        let mut by_day: BTreeMap<String, f64> = BTreeMap::new();
        for s in &self.sessions {
            for e in s.ex.iter().filter(|e| e.ex == ex) {
                for r in e.sets.iter().filter(|r| r.counts()) {
                    if let Some(v) = crate::onerm::estimate(f, r.w, r.r) {
                        let slot = by_day.entry(s.date.clone()).or_insert(0.0);
                        if v > *slot {
                            *slot = v;
                        }
                    }
                }
            }
        }
        by_day.into_iter().collect()
    }

    /// Exercises with a logged estimate, strongest first: (exercise id, best 1RM in kg).
    pub fn lifts_ranked(&self, f: crate::onerm::Formula) -> Vec<(String, f64)> {
        let mut ids: Vec<&str> = self.sessions.iter().flat_map(|s| &s.ex).map(|e| e.ex.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut out: Vec<(String, f64)> = ids
            .into_iter()
            .filter_map(|id| {
                let best = self.best_1rm_series(id, f).into_iter().map(|(_, v)| v).fold(0.0, f64::max);
                (best > 0.0).then(|| (id.to_string(), best))
            })
            .collect();
        out.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
        out
    }

    /// Finished working sets per target muscle over the last `days` days up to and including
    /// `today`, most-trained first. Exercises missing from the catalogue are skipped.
    pub fn muscle_sets(&self, cat: &crate::catalog::Catalog, today: crate::clock::Date, days: i64) -> Vec<(String, usize)> {
        let mut m: BTreeMap<String, usize> = BTreeMap::new();
        for s in &self.sessions {
            let Some(d) = crate::clock::Date::parse_iso(&s.date) else { continue };
            let ago = today.to_days() - d.to_days();
            if ago < 0 || ago >= days {
                continue;
            }
            for e in &s.ex {
                let Some(x) = cat.get(&e.ex) else { continue };
                let n = e.sets.iter().filter(|r| r.counts()).count();
                if n > 0 {
                    *m.entry(x.target.clone()).or_insert(0) += n;
                }
            }
        }
        let mut v: Vec<(String, usize)> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    // ----------------------------------------------------------------- reminders

    /// Whether a reminder called `name` should ping on `date`. Ordinary reminders always do.
    /// A reminder whose name starts with "workout" stays quiet once you have trained that day,
    /// and on rest days when you have a weekly plan.
    pub fn reminder_due(&self, name: &str, date: crate::clock::Date) -> bool {
        if !name.trim().to_lowercase().starts_with("workout") {
            return true;
        }
        if self.trained_on(&date.iso()) {
            return false;
        }
        self.routines.is_empty() || self.routine_for_weekday(date.weekday()).is_some()
    }

    // -------------------------------------------------------------------- export

    /// Every logged set as CSV (weights in the display unit), oldest session first.
    pub fn workout_csv(&self, cat: &crate::catalog::Catalog) -> String {
        let mut out = String::from("date,workout,exercise,set,type,weight,unit,reps,rir\n");
        let mut all: Vec<&Session> = self.sessions.iter().collect();
        all.sort_by(|a, b| (a.date.as_str(), a.id).cmp(&(b.date.as_str(), b.id)));
        let q = |t: &str| format!("\"{}\"", t.replace('"', "\"\""));
        for s in all {
            for e in &s.ex {
                let name = cat.get(&e.ex).map(|x| x.name.clone()).unwrap_or_else(|| e.ex.clone());
                for (i, r) in e.sets.iter().enumerate().filter(|(_, r)| r.done) {
                    let kind = if r.kind == SetKind::Warmup { "warmup" } else { "work" };
                    let rir = r.rir.map(|v| v.to_string()).unwrap_or_default();
                    out.push_str(&format!(
                        "{},{},{},{},{},{},{},{},{}\n",
                        s.date,
                        q(&s.name),
                        q(&name),
                        i + 1,
                        kind,
                        crate::format::weight(self.unit.from_kg(r.w)),
                        self.unit.label(),
                        r.r,
                        rir
                    ));
                }
            }
        }
        out
    }
}

/// Plain-language band for a BMI value (adult ranges).
pub fn bmi_label(b: f64) -> &'static str {
    if b < 18.5 {
        "Below the usual range"
    } else if b < 25.0 {
        "In the usual range"
    } else if b < 30.0 {
        "Above the usual range"
    } else {
        "Well above the usual range"
    }
}

/// Body-mass index; `None` for non-positive input.
pub fn bmi(kg: f64, cm: f64) -> Option<f64> {
    if kg > 0.0 && cm > 0.0 {
        let m = cm / 100.0;
        Some(kg / (m * m))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(w: f64, r: u32) -> SetRow {
        SetRow { w, r, done: true, ..SetRow::default() }
    }

    fn sess(id: u32, date: &str, ex: &str, sets: Vec<SetRow>) -> Session {
        Session { id, date: date.into(), ex: vec![SessionEx { ex: ex.into(), sets }], ..Session::default() }
    }

    #[test]
    fn start_session_prefills_from_history_and_adds_warmups() {
        let mut w = WorkoutState::default();
        w.add_plan(StarterPlan::PushPullLegs, Catalog::builtin());
        let rid = w.routines[0].id;
        let bench = Catalog::builtin().find_by_name("barbell bench press").unwrap().id.clone();
        // no history yet: weight 0, reps from the range
        let s0 = w.start_session(rid, "2026-01-01", 5).unwrap();
        assert_eq!((s0.routine, s0.t0, s0.ex.len()), (rid, 5, 5));
        assert_eq!(s0.ex[0].sets.len(), 4);
        assert!(s0.ex[0].sets.iter().all(|r| r.w == 0.0 && !r.done));
        // after a full-range session the suggestion adds weight
        w.sessions.push(sess(1, "2025-12-30", &bench, vec![set(60.0, 10), set(60.0, 10), set(60.0, 10), set(60.0, 10)]));
        w.routines[0].ex[0].warmup = true;
        let s1 = w.start_session(rid, "2026-01-01", 0).unwrap();
        let sets = &s1.ex[0].sets;
        assert_eq!(sets.len(), 6);
        assert_eq!((sets[0].kind, sets[0].w, sets[0].r), (SetKind::Warmup, 32.5, 8));
        assert_eq!((sets[1].kind, sets[1].w), (SetKind::Warmup, 47.5));
        assert_eq!((sets[2].kind, sets[2].w, sets[2].r), (SetKind::Normal, 62.5, 6));
        assert!(w.start_session(999, "2026-01-01", 0).is_none());
    }

    #[test]
    fn live_pr_detection() {
        let mut w = WorkoutState::default();
        assert_eq!(w.set_pr("x", &set(100.0, 5), &[]), None, "first lift is a baseline");
        w.sessions.push(sess(1, "2026-01-01", "x", vec![set(100.0, 5)]));
        assert_eq!(w.set_pr("x", &set(105.0, 5), &[]), Some(PrKind::Weight));
        assert_eq!(w.set_pr("x", &set(100.0, 6), &[]), Some(PrKind::OneRm));
        assert_eq!(w.set_pr("x", &set(100.0, 5), &[]), None);
        assert_eq!(w.set_pr("x", &set(105.0, 5), &[set(105.0, 5)]), None, "already beaten earlier in this workout");
        let undone = SetRow { done: false, ..set(200.0, 5) };
        assert_eq!(w.set_pr("x", &undone, &[]), None);
        let warm = SetRow { kind: SetKind::Warmup, ..set(200.0, 5) };
        assert_eq!(w.set_pr("x", &warm, &[]), None);
    }

    #[test]
    fn unit_conversion_round_trips() {
        assert!((Unit::Lb.to_kg(225.0) - 102.058).abs() < 0.01);
        assert!((Unit::Lb.from_kg(Unit::Lb.to_kg(135.0)) - 135.0).abs() < 1e-9);
        assert_eq!(Unit::Kg.from_kg(80.0), 80.0);
    }

    #[test]
    fn rpe_is_ten_minus_rir() {
        assert_eq!(SetRow { rir: Some(2), ..SetRow::default() }.rpe(), Some(8));
        assert_eq!(SetRow::default().rpe(), None);
    }

    #[test]
    fn volume_ignores_warmups_and_unfinished_sets() {
        let mut s = sess(1, "2026-01-01", "x", vec![set(100.0, 5), set(100.0, 5)]);
        s.ex[0].sets.push(SetRow { w: 60.0, r: 10, kind: SetKind::Warmup, done: true, rir: None });
        s.ex[0].sets.push(SetRow { w: 100.0, r: 5, done: false, ..SetRow::default() });
        assert_eq!(s.volume(), 1000.0);
        assert_eq!(s.work_sets(), 2);
    }

    #[test]
    fn every_starter_plan_resolves_against_the_catalogue() {
        for p in StarterPlan::ALL {
            let mut w = WorkoutState::default();
            assert!(w.add_plan(p, Catalog::builtin()), "{p:?}");
            assert!(w.routines.len() >= 2);
            assert!(w.week.iter().any(|&d| d != 0));
            for r in &w.routines {
                for e in &r.ex {
                    assert!(Catalog::builtin().get(&e.ex).is_some());
                }
            }
            for &d in w.week.iter().filter(|&&d| d != 0) {
                assert!(w.routine(d).is_some());
            }
        }
    }

    #[test]
    fn adding_a_plan_with_unknown_exercises_changes_nothing() {
        let mut w = WorkoutState::default();
        assert!(!w.add_plan(StarterPlan::FullBody, &Catalog::parse("")));
        assert!(w.routines.is_empty() && w.week == [0; 7] && w.next_id == 1);
    }

    #[test]
    fn two_plans_get_distinct_ids_and_the_newer_schedule_wins() {
        let mut w = WorkoutState::default();
        w.add_plan(StarterPlan::PushPullLegs, Catalog::builtin());
        w.add_plan(StarterPlan::UpperLower, Catalog::builtin());
        let mut ids: Vec<u32> = w.routines.iter().map(|r| r.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 5);
        assert_eq!(w.routine_for_weekday(1).unwrap().name, "Upper");
        assert!(w.routine_for_weekday(0).is_none());
        assert!(w.routine_for_weekday(9).is_none());
    }

    #[test]
    fn five_by_five_uses_linear_progression() {
        let mut w = WorkoutState::default();
        w.add_plan(StarterPlan::FiveByFive, Catalog::builtin());
        assert!(w.routines[0].ex.iter().all(|e| e.mode == progression::Mode::Linear));
    }

    #[test]
    fn history_is_newest_first_and_feeds_the_suggestion() {
        let mut w = WorkoutState::default();
        w.sessions.push(sess(2, "2026-02-01", "x", vec![set(60.0, 12), set(60.0, 12)]));
        w.sessions.push(sess(1, "2026-01-01", "x", vec![set(50.0, 10)]));
        w.sessions.push(sess(3, "2026-03-01", "other", vec![set(10.0, 10)]));
        let h = w.history_for("x");
        assert_eq!(h.len(), 2);
        assert_eq!(h[0][0].w, 60.0);
        assert_eq!(w.last_sets("x").len(), 2);
        assert!(w.last_sets("nothing").is_empty());
        let rx = RoutineEx { ex: "x".into(), rmin: 8, rmax: 12, ..RoutineEx::default() };
        let g = w.suggest_for(&rx);
        assert_eq!((g.kind, g.weight), (progression::Kind::Increase, 62.5));
    }

    #[test]
    fn prs_are_detected_against_earlier_sessions_only() {
        let mut w = WorkoutState::default();
        w.sessions.push(sess(1, "2026-01-01", "x", vec![set(100.0, 5)]));
        let better = sess(2, "2026-01-08", "x", vec![set(105.0, 5)]);
        let kinds: Vec<PrKind> = w.prs(&better).iter().map(|p| p.kind).collect();
        assert!(kinds.contains(&PrKind::Weight) && kinds.contains(&PrKind::OneRm) && kinds.contains(&PrKind::SetVolume));
        let same = sess(3, "2026-01-08", "x", vec![set(100.0, 5)]);
        assert!(w.prs(&same).is_empty());
        // more reps at the same weight: 1RM and volume improve, heaviest weight doesn't
        let reps = sess(4, "2026-01-08", "x", vec![set(100.0, 6)]);
        let k: Vec<PrKind> = w.prs(&reps).iter().map(|p| p.kind).collect();
        assert_eq!(k, vec![PrKind::OneRm, PrKind::SetVolume]);
        // first time ever: baseline, not a record
        assert!(w.prs(&sess(5, "2026-01-08", "new", vec![set(50.0, 5)])).is_empty());
        // later sessions never make an earlier one a PR
        w.sessions.push(better);
        assert!(w.prs(&sess(1, "2026-01-01", "x", vec![set(100.0, 5)])).is_empty());
    }

    #[test]
    fn finish_saves_replaces_and_clears_active() {
        let mut w = WorkoutState::default();
        w.active = Some(Session::default());
        w.finish(sess(0, "2026-01-01", "x", vec![set(50.0, 5)]));
        assert!(w.active.is_none());
        assert_eq!(w.sessions.len(), 1);
        let id = w.sessions[0].id;
        assert!(id > 0);
        w.finish(Session { id, ..sess(0, "2026-01-02", "x", vec![set(55.0, 5)]) });
        assert_eq!(w.sessions.len(), 1);
        assert_eq!(w.sessions[0].date, "2026-01-02");
        assert!(w.trained_on("2026-01-02") && !w.trained_on("2026-01-01"));
        assert!(w.delete_session(id) && !w.delete_session(id));
    }

    #[test]
    fn alloc_id_never_reuses_an_existing_id() {
        let mut w = WorkoutState::default();
        w.sessions.push(Session { id: 40, ..Session::default() });
        assert_eq!(w.alloc_id(), 41);
        assert_eq!(w.alloc_id(), 42);
    }

    #[test]
    fn best_1rm_uses_the_selected_formula() {
        let mut w = WorkoutState::default();
        w.sessions.push(sess(1, "2026-01-01", "x", vec![set(100.0, 5), set(90.0, 8)]));
        let e = w.best_1rm("x").unwrap();
        assert!((e - 116.667).abs() < 0.01);
        assert_eq!(w.best_1rm("none"), None);
        w.formula = Formula::Brzycki;
        assert!((w.best_1rm("x").unwrap() - 112.5).abs() < 1.0);
    }

    #[test]
    fn body_log_keeps_one_entry_per_day_in_order() {
        let mut w = WorkoutState::default();
        w.log_body(BodyEntry { date: "2026-01-05".into(), kg: 80.0, ..BodyEntry::default() });
        w.log_body(BodyEntry { date: "2026-01-01".into(), kg: 81.0, ..BodyEntry::default() });
        w.log_body(BodyEntry { date: "2026-01-05".into(), kg: 79.5, ..BodyEntry::default() });
        assert_eq!(w.body.len(), 2);
        assert_eq!(w.body[0].date, "2026-01-01");
        assert_eq!(w.latest_kg(), Some(79.5));
    }

    #[test]
    fn bmi_formula() {
        assert!((bmi(70.0, 175.0).unwrap() - 22.857).abs() < 0.01);
        assert_eq!(bmi(0.0, 175.0), None);
        assert_eq!(bmi(70.0, 0.0), None);
    }

    #[test]
    fn old_saves_without_training_data_still_load() {
        let w: WorkoutState = serde_json::from_str("{}").unwrap();
        assert_eq!(w, WorkoutState::default());
        let partial: WorkoutState = serde_json::from_str(r#"{"unit":"Lb","sessions":[{"id":3}]}"#).unwrap();
        assert_eq!(partial.unit, Unit::Lb);
        assert_eq!(partial.sessions[0].id, 3);
        assert_eq!(partial.step, 2.5);
    }

    #[test]
    fn a_full_state_round_trips_through_json() {
        let mut w = WorkoutState::default();
        w.add_plan(StarterPlan::PushPullLegs, Catalog::builtin());
        w.sessions.push(sess(9, "2026-01-01", "x", vec![SetRow { rir: Some(1), ..set(50.0, 5) }]));
        w.log_body(BodyEntry { date: "2026-01-01".into(), kg: 80.0, cm: [("waist".to_string(), 82.0)].into() });
        w.goal_kg = Some(75.0);
        let rid = w.routines[0].id;
        w.active = w.start_session(rid, "2026-01-02", 1234);
        assert!(w.active.is_some());
        let back: WorkoutState = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        assert_eq!(back, w);
    }
    fn two_set_session(id: u32, date: &str) -> Session {
        sess(id, date, "x", vec![set(100.0, 5), set(100.0, 5)])
    }

    #[test]
    fn sessions_are_listed_newest_first() {
        let mut w = WorkoutState::default();
        w.sessions.push(two_set_session(1, "2026-01-02"));
        w.sessions.push(two_set_session(2, "2026-01-05"));
        w.sessions.push(two_set_session(3, "2026-01-05"));
        let ids: Vec<u32> = w.sessions_desc().iter().map(|s| s.id).collect();
        assert_eq!(ids, vec![3, 2, 1]);
        assert!(w.session(2).is_some() && w.session(9).is_none());
    }

    #[test]
    fn adjust_set_clamps_weight_and_reps() {
        let mut w = WorkoutState::default();
        w.sessions.push(two_set_session(1, "2026-01-02"));
        assert!(w.adjust_set(1, 0, 1, 2.5, 1));
        assert_eq!((w.sessions[0].ex[0].sets[1].w, w.sessions[0].ex[0].sets[1].r), (102.5, 6));
        assert!(w.adjust_set(1, 0, 1, -500.0, -500));
        assert_eq!((w.sessions[0].ex[0].sets[1].w, w.sessions[0].ex[0].sets[1].r), (0.0, 0));
        assert!(w.adjust_set(1, 0, 0, 0.0, 500));
        assert_eq!(w.sessions[0].ex[0].sets[0].r, 99);
        assert!(!w.adjust_set(1, 0, 9, 1.0, 0) && !w.adjust_set(1, 5, 0, 1.0, 0) && !w.adjust_set(7, 0, 0, 1.0, 0));
        assert_eq!(w.sessions[0].ex[0].sets[0].w, 100.0, "failed edits change nothing");
    }

    #[test]
    fn removing_the_last_set_drops_the_exercise_and_then_the_session() {
        let mut w = WorkoutState::default();
        let mut s = two_set_session(1, "2026-01-02");
        s.ex.push(SessionEx { ex: "y".into(), sets: vec![set(50.0, 8)] });
        w.sessions.push(s);
        assert!(w.remove_set(1, 0, 0));
        assert_eq!(w.sessions[0].ex[0].sets.len(), 1);
        assert!(w.remove_set(1, 1, 0), "only set of the second exercise");
        assert_eq!(w.sessions[0].ex.len(), 1);
        assert!(w.remove_set(1, 0, 0));
        assert!(w.session(1).is_none(), "an empty session is deleted");
        assert!(!w.remove_set(1, 0, 0));
    }

    #[test]
    fn moving_a_session_validates_the_date() {
        let mut w = WorkoutState::default();
        w.sessions.push(two_set_session(1, "2026-01-02"));
        assert!(w.move_session(1, "2025-12-31"));
        assert_eq!(w.sessions[0].date, "2025-12-31");
        assert!(!w.move_session(1, "not a date") && !w.move_session(1, "2026-13-01") && !w.move_session(9, "2026-01-01"));
        assert_eq!(w.sessions[0].date, "2025-12-31");
    }

    #[test]
    fn logging_a_past_workout_ticks_every_working_set_and_skips_warmups() {
        let mut w = WorkoutState::default();
        w.add_plan(StarterPlan::PushPullLegs, Catalog::builtin());
        w.routines[0].ex[0].warmup = true;
        let rid = w.routines[0].id;
        let before_sessions = w.sessions.len();
        let id = w.log_past(rid, "2026-01-01").unwrap();
        assert_eq!(w.sessions.len(), before_sessions + 1);
        let s = w.session(id).unwrap();
        assert_eq!((s.date.as_str(), s.routine, s.t0, s.secs), ("2026-01-01", rid, 0, 0));
        assert!(s.ex.iter().flat_map(|e| &e.sets).all(|r| r.done && r.kind == SetKind::Normal));
        assert_eq!(s.ex[0].sets.len(), w.routines[0].ex[0].sets as usize, "no warm-up rows");
        assert!(w.log_past(999, "2026-01-01").is_none());
        assert!(w.log_past(rid, "garbage").is_none());
        assert_eq!(w.sessions.len(), before_sessions + 1, "failed logs add nothing");
        assert!(w.trained_on("2026-01-01"));
    }

    #[test]
    fn work_sets_on_counts_only_that_day() {
        let mut w = WorkoutState::default();
        w.sessions.push(two_set_session(1, "2026-01-02"));
        w.sessions.push(two_set_session(2, "2026-01-02"));
        w.sessions.push(two_set_session(3, "2026-01-03"));
        assert_eq!((w.work_sets_on("2026-01-02"), w.work_sets_on("2026-01-03"), w.work_sets_on("2026-01-04")), (4, 2, 0));
    }

    #[test]
    fn weight_and_measurements_share_one_entry_per_day() {
        let mut w = WorkoutState::default();
        w.set_body_kg("2026-01-02", 80.456);
        w.set_body_cm("2026-01-02", "waist", 82.44);
        assert_eq!(w.body.len(), 1);
        assert_eq!((w.body[0].kg, w.body[0].cm["waist"]), (80.46, 82.4));
        w.set_body_kg("2026-01-02", 79.0);
        assert_eq!(w.body[0].cm["waist"], 82.4, "weight edit keeps measurements");
        w.set_body_kg("2026-01-01", 81.0);
        assert_eq!(w.body[0].date, "2026-01-01", "kept sorted by date");
        assert_eq!(w.kg_series(), vec![("2026-01-01", 81.0), ("2026-01-02", 79.0)]);
        assert_eq!(w.cm_series("waist"), vec![("2026-01-02", 82.4)]);
        assert!(w.cm_series("chest").is_empty());
    }

    #[test]
    fn clearing_weight_and_last_measurement_removes_the_entry() {
        let mut w = WorkoutState::default();
        w.set_body_kg("2026-01-02", 80.0);
        w.set_body_cm("2026-01-02", "arm", 35.0);
        w.set_body_kg("2026-01-02", 0.0);
        assert_eq!(w.body.len(), 1, "measurement keeps the entry alive");
        assert_eq!(w.latest_kg(), None);
        w.set_body_cm("2026-01-02", "arm", 0.0);
        assert!(w.body.is_empty());
        w.set_body_kg("2026-01-03", 70.0);
        assert!(w.remove_body("2026-01-03") && !w.remove_body("2026-01-03"));
    }

    #[test]
    fn switching_units_swaps_stock_plates_and_converts_custom_ones() {
        let mut w = WorkoutState::default();
        w.set_unit(Unit::Lb);
        assert_eq!((w.unit, w.plates.clone()), (Unit::Lb, PlateSetup::lb()));
        w.set_unit(Unit::Kg);
        assert_eq!(w.plates, PlateSetup::kg());
        w.plates.nudge_bar(5.0);
        w.set_unit(Unit::Lb);
        assert_eq!(w.plates.bar, 55.0, "25 kg bar is 55.1 lb, to the nearest quarter");
        assert_eq!(w.sessions.len(), 0);
        w.set_unit(Unit::Lb);
        assert_eq!(w.plates.bar, 55.0, "no change when the unit is the same");
    }

    #[test]
    fn bmi_bands() {
        assert_eq!(bmi_label(17.0), "Below the usual range");
        assert_eq!(bmi_label(22.0), "In the usual range");
        assert_eq!(bmi_label(25.0), "Above the usual range");
        assert_eq!(bmi_label(31.0), "Well above the usual range");
        assert!((bmi(70.0, 175.0).unwrap() - 22.86).abs() < 0.01);
    }
    #[test]
    fn weekly_volume_buckets_by_sunday_start_weeks() {
        use crate::clock::Date;
        let today = Date::new(2026, 12, 20); // a Sunday
        assert_eq!(today.weekday(), 0);
        let mut w = WorkoutState::default();
        w.sessions.push(sess(1, "2026-12-20", "x", vec![set(100.0, 5)])); // this week: 500
        w.sessions.push(sess(2, "2026-12-19", "x", vec![set(50.0, 10)])); // Saturday, previous week: 500
        w.sessions.push(sess(3, "2026-12-13", "x", vec![set(10.0, 10)])); // Sunday, previous week: 100
        w.sessions.push(sess(4, "2026-10-01", "x", vec![set(10.0, 10)])); // out of range
        w.sessions.push(sess(5, "2027-01-05", "x", vec![set(10.0, 10)])); // future, ignored
        let v = w.weekly_volume(today, 3);
        assert_eq!(v, vec![0.0, 600.0, 500.0]);
        assert!(w.weekly_volume(today, 0).is_empty());
    }

    #[test]
    fn one_rep_max_series_keeps_the_best_set_per_day() {
        use crate::onerm::Formula;
        let mut w = WorkoutState::default();
        let mut a = sess(1, "2026-01-01", "bench", vec![set(60.0, 5), set(80.0, 1)]);
        a.ex[0].sets.push(SetRow { w: 200.0, r: 1, done: false, ..SetRow::default() });
        a.ex[0].sets.push(SetRow { w: 200.0, r: 1, kind: SetKind::Warmup, done: true, ..SetRow::default() });
        w.sessions.push(a);
        w.sessions.push(sess(2, "2026-01-08", "bench", vec![set(90.0, 1)]));
        w.sessions.push(sess(3, "2026-01-08", "squat", vec![set(120.0, 1)]));
        let s = w.best_1rm_series("bench", Formula::Epley);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].0, "2026-01-01");
        assert!((s[0].1 - 80.0).abs() < 1e-9, "a single is its own 1RM and beats 60x5 = 70; unfinished and warm-up sets ignored");
        assert_eq!(s[1], ("2026-01-08".to_string(), 90.0));
        let ranked = w.lifts_ranked(Formula::Epley);
        assert_eq!(ranked.iter().map(|(e, _)| e.as_str()).collect::<Vec<_>>(), vec!["squat", "bench"]);
        assert!(w.best_1rm_series("nothing", Formula::Epley).is_empty());
    }

    #[test]
    fn muscle_sets_count_a_rolling_window() {
        use crate::clock::Date;
        let cat = Catalog::builtin();
        let bench = "barbell-bench-press";
        let target = cat.get(bench).unwrap().target.clone();
        let today = Date::new(2026, 12, 20);
        let mut w = WorkoutState::default();
        w.sessions.push(sess(1, "2026-12-20", bench, vec![set(60.0, 5), set(60.0, 5)]));
        w.sessions.push(sess(2, "2026-12-14", bench, vec![set(60.0, 5)])); // 6 days ago, inside 7
        w.sessions.push(sess(3, "2026-12-13", bench, vec![set(60.0, 5)])); // 7 days ago, outside
        w.sessions.push(sess(4, "2026-12-20", "not-in-catalogue", vec![set(60.0, 5)]));
        assert_eq!(w.muscle_sets(cat, today, 7), vec![(target, 3)]);
        assert!(w.muscle_sets(cat, today, 0).is_empty());
    }

    #[test]
    fn workout_reminders_stay_quiet_after_training_and_on_rest_days() {
        use crate::clock::Date;
        let mut w = WorkoutState::default();
        let d = Date::new(2026, 12, 21);
        assert!(w.reminder_due("Drink water", d));
        assert!(w.reminder_due("Workout time", d), "no plan yet: always remind");
        w.add_plan(StarterPlan::PushPullLegs, Catalog::builtin());
        let planned: Vec<usize> = (0..7).filter(|&i| w.routine_for_weekday(i).is_some()).collect();
        let rest = (0..7).find(|i| !planned.contains(i));
        let day = |wd: usize| Date::new(2026, 12, 20).add_days(wd as i64); // 20th is a Sunday
        let on = day(planned[0]);
        assert!(w.reminder_due("  workout", on));
        w.sessions.push(sess(1, &on.iso(), "x", vec![set(10.0, 10)]));
        assert!(!w.reminder_due("Workout time", on), "already trained");
        assert!(w.reminder_due("Drink water", on));
        if let Some(r) = rest {
            assert!(!w.reminder_due("Workout time", day(r)), "rest day");
        }
    }

    #[test]
    fn csv_export_lists_finished_sets_in_the_display_unit() {
        let cat = Catalog::builtin();
        let mut w = WorkoutState::default();
        let mut s = sess(2, "2026-01-02", "barbell-bench-press", vec![set(100.0, 5)]);
        s.name = "Push \"A\"".into();
        s.ex[0].sets.push(SetRow { w: 40.0, r: 8, kind: SetKind::Warmup, done: true, rir: Some(3) });
        s.ex[0].sets.push(SetRow { w: 1.0, r: 1, done: false, ..SetRow::default() });
        w.sessions.push(s);
        w.sessions.push(sess(1, "2026-01-01", "unknown-ex", vec![set(10.0, 3)]));
        let csv = w.workout_csv(cat);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines[0], "date,workout,exercise,set,type,weight,unit,reps,rir");
        assert_eq!(lines[1], "2026-01-01,\"\",\"unknown-ex\",1,work,10,kg,3,");
        assert_eq!(lines[2], "2026-01-02,\"Push \"\"A\"\"\",\"barbell bench press\",1,work,100,kg,5,");
        assert_eq!(lines[3], "2026-01-02,\"Push \"\"A\"\"\",\"barbell bench press\",2,warmup,40,kg,8,3");
        assert_eq!(lines.len(), 4, "unfinished sets are left out");
        w.unit = Unit::Lb;
        assert!(w.workout_csv(cat).contains(",lb,"));
    }
}
