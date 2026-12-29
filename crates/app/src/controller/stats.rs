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
            "route-open" => self.nav("route"),
            "route-period" => self.route_period = i.clamp(0, 3) as usize,
            "ts-lift" => self.tr.ts_sel = i.max(0) as usize,
            _ => return false,
        }
        true
    }

    /// Route & analysis page: step totals over a period, from today's count and the saved days.
    /// Only the last 30 finished days are kept, so a period never goes further back than that.
    pub(super) fn refresh_analysis(&self) {
        let e = &self.eng;
        let today = self.today();
        let p = self.route_period;
        let want = match p {
            0 => 1,
            1 => 7,
            2 => today.d as usize,
            _ => (e.day() as usize).max(1),
        };
        // days with data: today plus every day back to the oldest saved one
        let known = e
            .s
            .step_days
            .iter()
            .map(|(d, _)| d.as_str())
            .min()
            .and_then(|oldest| (1..=60).find(|&i| today.add_days(-i).iso().as_str() <= oldest))
            .map_or(1, |i| i as usize + 1);
        let n = want.clamp(1, known.min(31));
        let day = |i: usize| today.add_days(-(i as i64));
        let count = |i: usize| e.steps_on(&day(i));
        let total: u64 = (0..n).map(|i| u64::from(count(i))).sum();
        let prev: u64 = (n..2 * n).map(|i| u64::from(count(i))).sum();
        let goal = e.s.sg.max(1);
        let hit = (0..n).filter(|&i| count(i) >= goal).count();
        let best = (0..n).map(count).max().unwrap_or(0);
        let km = |steps: u64| format!("{:.2}", steps as f64 * e.stride_m() / 1000.0);
        let mins = (total as f64 / 104.0).round() as u64;
        let time = if mins < 60 { format!("{mins}m") } else { format!("{}h {}m", mins / 60, mins % 60) };
        let title = match p {
            0 => "Today".to_string(),
            1 => "Last 7 days".to_string(),
            2 => "This month".to_string(),
            _ => format!("{want} days of your challenge"),
        };
        let sub = if n < want { format!("{title} · {n} days recorded") } else { title };
        let line = if prev > 0 && 2 * n <= known {
            let diff = ((total as f64 / prev as f64 - 1.0) * 100.0).round() as i64;
            let arrow = if diff < 0 { "▼" } else { "▲" };
            format!("steps · {arrow} {}% vs {}", diff.abs(), if p == 0 { "yesterday" } else { "previous period" })
        } else {
            "steps".to_string()
        };
        let frac = if p == 0 { total as f32 / goal as f32 } else { hit as f32 / n as f32 };
        let goal_note = if p == 0 {
            format!("{}% of goal", total * 100 / u64::from(goal))
        } else {
            format!("Goal met {hit} of {n} days")
        };
        let shown = if n == 1 { known.min(7) } else { n };
        let top = (0..shown).map(count).max().unwrap_or(0).max(goal) as f32;
        let bars: Vec<BarItem> = (0..shown).rev().map(|i| BarItem { h: count(i) as f32 / top, on: count(i) >= goal }).collect();
        let label = |d: Date| {
            format!(
                "{}, {} {}",
                d.weekday_name().chars().take(3).collect::<String>(),
                d.d,
                d.month_long().chars().take(3).collect::<String>()
            )
        };
        let pair = |a: &str, b: String, c: &str| Pair { label: ss(a), value: ss(b), sub: ss(c) };
        let tiles = vec![
            pair("Distance", km(total), "km"),
            pair("Walking time", time, "approx."),
            pair("Calories", thousands((total as f64 * 0.04).round() as i64), "kcal"),
            pair("Daily average", thousands((total as f64 / n as f64).round() as i64), "steps"),
        ];
        let days: Vec<Pair> = (0..n.max(2).min(known).min(7))
            .map(|i| {
                let name = if i == 0 { "Today".to_string() } else { label(day(i)) };
                pair(&name, thousands(i64::from(count(i))), &format!("{} km", km(u64::from(count(i)))))
            })
            .collect();
        let from = label(day(shown - 1));
        self.with_ui(|ui| {
            let st = ui.global::<AppState>();
            st.set_route_period(p as i32);
            st.set_route_sub(ss(&sub));
            st.set_route_total(ss(thousands(total as i64)));
            st.set_route_line(ss(&line));
            st.set_route_goal_note(ss(&goal_note));
            st.set_route_frac(frac.min(1.0));
            st.set_route_from(ss(&from));
            st.set_route_best(ss(format!("Best {}", thousands(i64::from(best)))));
            st.set_route_tiles(model(tiles));
            st.set_route_days(model(days));
            st.set_route_bars(sync(st.get_route_bars(), bars));
        });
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
                .filter(|s| s.ex.iter().any(|e| cat.get(&e.ex).is_some_and(|x| x.target == target) && e.sets.iter().any(|r| r.counts())))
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
