//! Training stats (weekly volume, strongest lifts, muscle balance) and the Home training card.

use super::*;
use lazboring_core::{
    catalog::Catalog,
    clock::Date,
    format::{title_case, weight},
};

const CW: f64 = 330.0;
const CH: f64 = 110.0;
const MAX_LIFTS: usize = 8;
const CURVE_POINTS: usize = 30;

impl Ctrl {
    pub(super) fn stats_act(&mut self, name: &str, i: i32) -> bool {
        match name {
            "tool-trainstats" => self.nav("trainstats"),
            "ts-lift" => self.tr.ts_sel = i.max(0) as usize,
            _ => return false,
        }
        true
    }

    pub(super) fn refresh_trainstats(&self) {
        let t = &self.eng.s.train;
        let (u, f) = (t.unit, t.formula);
        let ul = u.label();
        let today = self.today();
        let cat = Catalog::builtin();

        // ---- weekly volume ----
        let weeks = t.weekly_volume(today, 12);
        let max = weeks.iter().cloned().fold(0.0, f64::max);
        let n = weeks.len();
        let bars: Vec<BarItem> = weeks.iter().enumerate().map(|(k, v)| BarItem { h: if max > 0.0 { (v / max) as f32 } else { 0.0 }, on: k + 1 == n }).collect();
        let fmt = |kg: f64| format!("{} {}", thousands(u.from_kg(kg).round() as i64), ul);
        let vol_note = if t.sessions.is_empty() {
            "No workouts yet. Volume is weight × reps over finished working sets.".to_string()
        } else {
            format!("This week {} · last week {}", fmt(weeks[n - 1]), fmt(weeks[n - 2]))
        };

        // ---- strongest lifts + curve of the selected one ----
        let ranked = t.lifts_ranked(f);
        let sel = self.tr.ts_sel.min(MAX_LIFTS.saturating_sub(1)).min(ranked.len().saturating_sub(1));
        let lifts: Vec<Pair> = ranked
            .iter()
            .take(MAX_LIFTS)
            .map(|(id, v)| pair(&title_case(&cat.get(id).map(|c| c.name.clone()).unwrap_or_else(|| id.clone())), format!("{} {}", weight(u.from_kg(*v)), ul), ""))
            .collect();
        let (mut name, mut line, mut fill, mut note) = (String::new(), String::new(), String::new(), String::new());
        if let Some((id, _)) = ranked.get(sel) {
            name = format!("{} · {}", title_case(&cat.get(id).map(|c| c.name.clone()).unwrap_or_else(|| id.clone())), f.name());
            let all = t.best_1rm_series(id, f);
            let skip = all.len().saturating_sub(CURVE_POINTS);
            let pts: Vec<(i64, f64)> = all[skip..].iter().filter_map(|(d, v)| Date::parse_iso(d).map(|dt| (dt.to_days(), u.from_kg(*v)))).collect();
            let (lo, hi) = pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
            let pad = ((hi - lo) * 0.1).max(0.5);
            let (ylo, yhi) = (lo - pad, hi + pad);
            let yof = |v: f64| 5.0 + (1.0 - (v - ylo) / (yhi - ylo)) * (CH - 10.0);
            let (d0, d1) = (pts.first().map(|p| p.0).unwrap_or(0), pts.last().map(|p| p.0).unwrap_or(0));
            let xof = |d: i64| if d1 > d0 { (d - d0) as f64 / (d1 - d0) as f64 * (CW - 20.0) + 10.0 } else { CW / 2.0 };
            let xy: Vec<(f64, f64)> = pts.iter().map(|p| (xof(p.0), yof(p.1))).collect();
            for (k, (x, y)) in xy.iter().enumerate() {
                line.push_str(&format!("{}{:.1} {:.1} ", if k == 0 { "M" } else { "L" }, x, y));
            }
            if xy.len() == 1 {
                line.push_str(&format!("L{:.1} {:.1}", xy[0].0 + 0.1, xy[0].1));
            }
            if let (Some(a), Some(b)) = (xy.first(), xy.last()) {
                if xy.len() > 1 {
                    fill = format!("{}L{:.1} {:.1} L{:.1} {:.1} Z", line, b.0, CH, a.0, CH);
                }
            }
            note = match (pts.first(), pts.last()) {
                (Some(a), Some(b)) if pts.len() > 1 => {
                    let d = b.1 - a.1;
                    format!("{}{} {} since {}", if d >= 0.0 { "+" } else { "−" }, weight(d.abs()), ul, Date::from_days(a.0).medium())
                }
                _ => "One session so far; log more to see a curve.".to_string(),
            };
        }

        // ---- muscles, last 7 days (+ days since each was last trained) ----
        let muscles = t.muscle_sets(cat, today, 7);
        let top = muscles.first().map(|m| m.1).unwrap_or(1).max(1) as f32;
        let last_trained = |target: &str| -> Option<i64> {
            t.sessions
                .iter()
                .filter(|s| s.ex.iter().any(|e| cat.get(&e.ex).map_or(false, |x| x.target == target) && e.sets.iter().any(|r| r.counts())))
                .filter_map(|s| Date::parse_iso(&s.date))
                .map(|d| today.to_days() - d.to_days())
                .filter(|a| *a >= 0)
                .min()
        };
        let rows: Vec<Pair> = muscles
            .iter()
            .take(10)
            .map(|(m, c)| {
                let sub = match last_trained(m) {
                    Some(0) => "today".to_string(),
                    Some(1) => "yesterday".to_string(),
                    Some(d) => format!("{d} days ago"),
                    None => String::new(),
                };
                pair(&title_case(m), format!("{c} {}", if *c == 1 { "set" } else { "sets" }), &sub)
            })
            .collect();
        let fracs: Vec<f32> = muscles.iter().take(10).map(|(_, c)| *c as f32 / top).collect();

        let sel_i = sel as i32;
        self.with_ui(move |ui| {
            let a = ui.global::<AppState>();
            a.set_ts_vol_note(ss(vol_note));
            a.set_ts_vol_bars(model(bars));
            a.set_ts_lifts(model(lifts));
            a.set_ts_lift_sel(sel_i);
            a.set_ts_lift_name(ss(name));
            a.set_ts_lift_line(ss(line.trim()));
            a.set_ts_lift_fill(ss(fill));
            a.set_ts_lift_note(ss(note));
            a.set_ts_muscles(model(rows));
            a.set_ts_muscle_frac(model(fracs));
        });
    }

    pub(super) fn refresh_home_train(&self) {
        let t = &self.eng.s.train;
        let today = self.today();
        let iso = today.iso();
        let has = !t.routines.is_empty() || !t.sessions.is_empty() || t.active.is_some();
        let title = if let Some(a) = &t.active {
            format!("Workout in progress: {}", a.name)
        } else if let Some(s) = t.sessions_desc().into_iter().find(|s| s.date == iso) {
            format!("Trained today: {}", s.name)
        } else {
            match t.routine_for_weekday(today.weekday()) {
                Some(r) => format!("Today: {}", r.name),
                None if t.routines.is_empty() => "No routine planned".to_string(),
                None => "Rest day".to_string(),
            }
        };
        let sub = match t.sessions_desc().first() {
            Some(s) => {
                let d = Date::parse_iso(&s.date).map(|d| d.weekday_short_month_day()).unwrap_or_else(|| s.date.clone());
                format!("Last: {} · {} · {} {}", s.name, d, thousands(t.unit.from_kg(s.volume()).round() as i64), t.unit.label())
            }
            None => "No workouts logged yet".to_string(),
        };
        self.with_ui(move |ui| {
            let a = ui.global::<AppState>();
            a.set_home_train_has(has);
            a.set_home_train_title(ss(title));
            a.set_home_train_sub(ss(sub));
        });
    }
}
