//! Body screen: weight log and chart, goal, BMI, tape measurements.

use super::*;
use lazboring_core::{
    clock::Date,
    format::{title_case, weight},
    workout::{bmi, bmi_label, Unit, MEASURES},
};

const CW: f64 = 330.0;
const CH: f64 = 110.0;

fn rounded_to(v: f64, q: f64) -> f64 {
    (v / q).round() * q
}

impl Ctrl {
    fn disp(&self, kg: f64) -> f64 {
        self.eng.s.train.unit.from_kg(kg)
    }

    fn kg_of(&self, v: f64) -> f64 {
        self.eng.s.train.unit.to_kg(v)
    }

    /// Weight to start the log/goal steppers from, in the display unit.
    fn body_start(&self) -> f64 {
        let u = self.eng.s.train.unit;
        let kg = self.eng.s.train.latest_kg().unwrap_or(if u == Unit::Kg { 70.0 } else { 154.0 * 0.453_592_37 });
        rounded_to(self.disp(kg), 0.1)
    }

    pub(super) fn body_act(&mut self, name: &str, i: i32) -> bool {
        let today = self.today().iso();
        match name {
            "tool-body" => self.nav("body"),
            "body-range" => {
                self.tr.body_range = (i.max(0) as usize).min(2);
                self.tr.body_sel = None;
            }
            "body-pick" => self.tr.body_sel = Some((i as f32 / 1000.0).clamp(0.0, 1.0)),
            "body-log-open" => {
                self.tr.body_edit = match self.eng.s.train.body_on(&today) {
                    Some(e) if e.kg > 0.0 => rounded_to(self.disp(e.kg), 0.1),
                    _ => self.body_start(),
                };
                self.open_sheet("body-log");
            }
            "body-adj" => self.tr.body_edit = rounded_to((self.tr.body_edit + i as f64 / 10.0).clamp(1.0, 700.0), 0.1),
            "body-save" => {
                let kg = self.kg_of(self.tr.body_edit);
                self.eng.s.train.set_body_kg(&today, kg);
                self.tr.body_sel = None;
                self.open_sheet("");
                self.toast("Weight saved");
            }
            "body-goal-open" => {
                self.tr.body_goal_edit = match self.eng.s.train.goal_kg {
                    Some(g) => rounded_to(self.disp(g), 0.1),
                    None => self.body_start(),
                };
                self.open_sheet("body-goal");
            }
            "body-goal-adj" => self.tr.body_goal_edit = rounded_to((self.tr.body_goal_edit + i as f64 / 10.0).clamp(1.0, 700.0), 0.1),
            "body-goal-save" => {
                self.eng.s.train.goal_kg = Some(self.kg_of(self.tr.body_goal_edit));
                self.open_sheet("");
                self.toast("Goal saved");
            }
            "body-goal-clear" => {
                self.eng.s.train.goal_kg = None;
                self.open_sheet("");
            }
            "meas-open" => {
                let idx = (i.max(0) as usize).min(MEASURES.len() - 1);
                self.tr.meas_sel = idx;
                self.tr.meas_edit = self.eng.s.train.cm_series(MEASURES[idx]).last().map(|x| x.1).unwrap_or(match MEASURES[idx] {
                    "waist" | "hips" => 85.0,
                    "chest" => 100.0,
                    "neck" => 38.0,
                    "thigh" => 55.0,
                    _ => 35.0,
                });
                self.open_sheet("measure");
            }
            "meas-adj" => self.tr.meas_edit = rounded_to((self.tr.meas_edit + i as f64 / 10.0).clamp(1.0, 300.0), 0.1),
            "meas-save" => {
                let key = MEASURES[self.tr.meas_sel.min(MEASURES.len() - 1)];
                self.eng.s.train.set_body_cm(&today, key, self.tr.meas_edit);
                self.open_sheet("");
                self.toast("Measurement saved");
            }
            "meas-clear" => {
                let key = MEASURES[self.tr.meas_sel.min(MEASURES.len() - 1)];
                self.eng.s.train.set_body_cm(&today, key, 0.0);
                self.open_sheet("");
            }
            "body-del" => {
                let dates: Vec<String> = self.eng.s.train.body.iter().rev().take(8).map(|b| b.date.clone()).collect();
                if let Some(d) = dates.get(i.max(0) as usize) {
                    self.eng.s.train.remove_body(d);
                    self.tr.body_sel = None;
                }
            }
            _ => return self.stats_act(name, i),
        }
        true
    }

    pub(super) fn refresh_body(&self) {
        let t = &self.eng.s.train;
        let u = t.unit;
        let ul = u.label();
        let today = self.today();

        // ---- chart ----
        let days_back: Option<i64> = match self.tr.body_range {
            0 => Some(29),
            1 => Some(89),
            _ => None,
        };
        let pts: Vec<(i64, f64)> = t
            .kg_series()
            .into_iter()
            .filter_map(|(d, kg)| Date::parse_iso(d).map(|dt| (dt.to_days(), u.from_kg(kg))))
            .filter(|(d, _)| days_back.map_or(true, |n| today.to_days() - d <= n))
            .collect();
        let goal = t.goal_kg.map(|g| u.from_kg(g));
        let (mut lo, mut hi) = pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        if let Some(g) = goal {
            if !pts.is_empty() {
                lo = lo.min(g);
                hi = hi.max(g);
            }
        }
        let pad = ((hi - lo) * 0.1).max(0.5);
        let (ylo, yhi) = if pts.is_empty() { (0.0, 1.0) } else { (lo - pad, hi + pad) };
        let yof = |v: f64| 5.0 + (1.0 - (v - ylo) / (yhi - ylo)) * (CH - 10.0);
        let (d0, d1) = (pts.first().map(|p| p.0).unwrap_or(0), pts.last().map(|p| p.0).unwrap_or(0));
        let xof = |d: i64| if d1 > d0 { (d - d0) as f64 / (d1 - d0) as f64 * (CW - 20.0) + 10.0 } else { CW / 2.0 };
        let xy: Vec<(f64, f64)> = pts.iter().map(|p| (xof(p.0), yof(p.1))).collect();
        let mut line = String::new();
        for (k, (x, y)) in xy.iter().enumerate() {
            line.push_str(&format!("{}{:.1} {:.1} ", if k == 0 { "M" } else { "L" }, x, y));
        }
        if xy.len() == 1 {
            line.push_str(&format!("L{:.1} {:.1}", xy[0].0 + 0.1, xy[0].1));
        }
        let fill = match (xy.first(), xy.last()) {
            (Some(a), Some(b)) if xy.len() > 1 => format!("{}L{:.1} {:.1} L{:.1} {:.1} Z", line, b.0, CH, a.0, CH),
            _ => String::new(),
        };
        // selected point: nearest to the tapped x, else the latest
        let sel = if xy.is_empty() {
            None
        } else {
            Some(match self.tr.body_sel {
                Some(f) => {
                    let tx = f as f64 * CW;
                    (0..xy.len()).min_by(|&a, &b| (xy[a].0 - tx).abs().partial_cmp(&(xy[b].0 - tx).abs()).unwrap()).unwrap()
                }
                None => xy.len() - 1,
            })
        };
        let sel_label = sel.map(|k| format!("{} · {} {}", Date::from_days(pts[k].0).medium(), weight(pts[k].1), ul)).unwrap_or_default();
        let (sfx, sfy) = sel.map(|k| ((xy[k].0 / CW) as f32, (xy[k].1 / CH) as f32)).unwrap_or((0.0, 0.0));
        let goal_y = match (goal, pts.is_empty()) {
            (Some(g), false) => (yof(g) / CH) as f32,
            _ => -1.0,
        };

        // ---- headline ----
        let latest = t.latest_kg().map(|k| u.from_kg(k));
        let delta = if pts.len() >= 2 {
            let d = pts[pts.len() - 1].1 - pts[0].1;
            let sign = if d > 0.05 { "+" } else if d < -0.05 { "−" } else { "" };
            format!("{}{} {} since {}", sign, weight(d.abs()), ul, Date::from_days(pts[0].0).medium())
        } else {
            String::new()
        };
        let goal_text = match (goal, latest) {
            (Some(g), Some(l)) => {
                let left = g - l;
                if left.abs() < 0.05 { format!("Goal {} {} · reached", weight(g), ul) } else { format!("Goal {} {} · {} {} to {}", weight(g), ul, weight(left.abs()), ul, if left > 0.0 { "gain" } else { "lose" }) }
            }
            (Some(g), None) => format!("Goal {} {}", weight(g), ul),
            _ => "No goal set".to_string(),
        };

        // ---- BMI ----
        let (bmi_value, bmi_text, bmi_note) = match t.latest_kg().and_then(|k| bmi(k, self.eng.s.h as f64)) {
            Some(b) => (format!("{:.1}", b), bmi_label(b).to_string(), format!("Height {} cm. A rough guide only, not medical advice.", self.eng.s.h)),
            None => ("—".to_string(), "Log your weight to see BMI".to_string(), format!("Height {} cm", self.eng.s.h)),
        };

        // ---- measurements ----
        let measures: Vec<Pair> = MEASURES
            .iter()
            .map(|k| {
                let s = t.cm_series(k);
                match s.last() {
                    Some((_, v)) => {
                        let d = if s.len() >= 2 { v - s[s.len() - 2].1 } else { 0.0 };
                        let sub = if d.abs() < 0.05 { String::new() } else { format!("{}{} cm", if d > 0.0 { "+" } else { "−" }, weight(d.abs())) };
                        pair(&title_case(k), format!("{} cm", weight(*v)), &sub)
                    }
                    None => pair(&title_case(k), "—", ""),
                }
            })
            .collect();

        // ---- recent entries (newest first, 8) ----
        let entries: Vec<Pair> = t
            .body
            .iter()
            .rev()
            .take(8)
            .map(|b| {
                let d = Date::parse_iso(&b.date).map(|d| d.medium()).unwrap_or_else(|| b.date.clone());
                let w = if b.kg > 0.0 { format!("{} {}", weight(u.from_kg(b.kg)), ul) } else { "—".to_string() };
                let sub = if b.cm.is_empty() { String::new() } else { format!("{} measurements", b.cm.len()) };
                pair(&d, w, &sub)
            })
            .collect();

        // ---- sheet texts ----
        let m = MEASURES[self.tr.meas_sel.min(MEASURES.len() - 1)];
        let body_edit = weight(if self.tr.body_edit > 0.0 { self.tr.body_edit } else { self.body_start() });
        let goal_edit = weight(if self.tr.body_goal_edit > 0.0 { self.tr.body_goal_edit } else { self.body_start() });
        let (has, now, range, goal_set) = (latest.is_some(), latest.map(weight).unwrap_or_else(|| "—".into()), self.tr.body_range as i32, goal.is_some());
        let (mn, mx) = if pts.is_empty() { (String::new(), String::new()) } else { (weight(lo), weight(hi)) };
        let meas_edit = weight(self.tr.meas_edit);
        self.with_ui(move |ui| {
            let a = ui.global::<AppState>();
            a.set_body_has(has);
            a.set_body_now(ss(now));
            a.set_body_unit(ss(ul));
            a.set_body_delta(ss(delta));
            a.set_body_goal_text(ss(goal_text));
            a.set_body_goal_set(goal_set);
            a.set_body_range(range);
            a.set_body_line(ss(line.trim()));
            a.set_body_fill(ss(fill));
            a.set_body_goal_y(goal_y);
            a.set_body_sel_fx(sfx);
            a.set_body_sel_fy(sfy);
            a.set_body_sel_label(ss(sel_label));
            a.set_body_min(ss(mn));
            a.set_body_max(ss(mx));
            a.set_bmi_value(ss(bmi_value));
            a.set_bmi_text(ss(bmi_text));
            a.set_bmi_note(ss(bmi_note));
            a.set_measures(model(measures));
            a.set_body_entries(model(entries));
            a.set_body_edit(ss(body_edit));
            a.set_body_goal_edit(ss(goal_edit));
            a.set_measure_title(ss(title_case(m)));
            a.set_measure_edit(ss(meas_edit));
        });
    }
}
