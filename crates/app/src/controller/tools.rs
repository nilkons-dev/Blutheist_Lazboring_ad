//! Calculators (plates, 1RM / percentages) and the unit / plate-setup settings.
//! Calculator inputs are in the display unit; stored weights elsewhere stay in kg.

use super::*;
use lazboring_core::{
    format::weight,
    onerm::{self, Formula},
    plates::{self, PlateSetup},
    workout::Unit,
};

fn unit_step(u: Unit) -> f64 {
    if u == Unit::Kg { 2.5 } else { 5.0 }
}

fn default_load(u: Unit) -> f64 {
    if u == Unit::Kg { 60.0 } else { 135.0 }
}

impl Ctrl {
    fn plate_target_eff(&self) -> f64 {
        if self.tr.plate_target > 0.0 { self.tr.plate_target } else { default_load(self.eng.s.train.unit) }
    }

    fn orm_w_eff(&self) -> f64 {
        if self.tr.orm_w > 0.0 { self.tr.orm_w } else { default_load(self.eng.s.train.unit) }
    }

    fn orm_r_eff(&self) -> u32 {
        if self.tr.orm_r > 0 { self.tr.orm_r } else { 5 }
    }

    pub(super) fn tools_act(&mut self, name: &str, i: i32) -> bool {
        let u = self.eng.s.train.unit;
        let step = unit_step(u);
        match name {
            "tool-plates" => self.open_sheet("plates"),
            "tool-orm" => self.open_sheet("onerm"),
            "plate-step" => {
                self.tr.plate_target = (self.plate_target_eff() + i as f64 * step).clamp(0.0, 1000.0);
                if self.tr.plate_target == 0.0 {
                    self.tr.plate_target = step;
                }
            }
            "plate-setup" | "set-plates" => self.open_sheet("plate-setup"),
            "plate-count" => {
                let (idx, plus) = ((i / 2) as usize, i % 2 == 1);
                self.eng.s.train.plates.nudge_plate(idx, if plus { 1 } else { -1 });
            }
            "plate-bar" => self.eng.s.train.plates.nudge_bar(i as f64 * step),
            "plate-reset" => {
                self.eng.s.train.plates = if u == Unit::Kg { PlateSetup::kg() } else { PlateSetup::lb() };
            }
            "orm-w" => self.tr.orm_w = (self.orm_w_eff() + i as f64 * step).clamp(step, 1000.0),
            "orm-r" => self.tr.orm_r = (self.orm_r_eff() as i32 + i).clamp(1, 30) as u32,
            "orm-mode" => self.tr.orm_mode = (i.max(0) as usize).min(1),
            "orm-formula" => {
                if let Some(f) = Formula::ALL.get(i.max(0) as usize) {
                    self.eng.s.train.formula = *f;
                }
            }
            "set-formula" => {
                let k = Formula::ALL.iter().position(|f| *f == self.eng.s.train.formula).unwrap_or(0);
                self.eng.s.train.formula = Formula::ALL[(k + 1) % Formula::ALL.len()];
            }
            "set-unit" => {
                let next = if u == Unit::Kg { Unit::Lb } else { Unit::Kg };
                self.eng.s.train.set_unit(next);
                // inputs were typed in the old unit; fall back to the new unit's defaults
                self.tr.plate_target = 0.0;
                self.tr.orm_w = 0.0;
                self.tr.body_edit = 0.0;
                self.tr.body_goal_edit = 0.0;
            }
            "set-mod-effort" => self.eng.s.train.modules.effort = !self.eng.s.train.modules.effort,
            "set-mod-plates" => self.eng.s.train.modules.plates = !self.eng.s.train.modules.plates,
            "set-mod-body" => self.eng.s.train.modules.body = !self.eng.s.train.modules.body,
            "set-wrem" => {
                self.with_ui(|ui| ui.global::<AppState>().set_f_reminder(ss("Workout")));
                self.open_sheet("reminder");
            }
            "set-export-csv" => {
                if self.eng.s.train.sessions.is_empty() {
                    self.toast("No workouts to export yet");
                } else {
                    let csv = self.eng.s.train.workout_csv(lazboring_core::catalog::Catalog::builtin());
                    let ok = self.plat.copy_text(&csv);
                    self.toast(if ok { "Workouts copied as CSV" } else { "Export is not available here" });
                }
            }
            _ => return self.body_act(name, i),
        }
        true
    }

    pub(super) fn refresh_tools(&self) {
        let t = &self.eng.s.train;
        let ul = t.unit.label();

        // plate calculator
        let target = self.plate_target_eff();
        let load = plates::load(&t.plates, target);
        let max_w = t.plates.plates.iter().map(|p| p.w).fold(0.0_f64, f64::max).max(1.0);
        let lines: Vec<Pair> = load.per_side.iter().map(|(w, n)| pair(&format!("{} {}", weight(*w), ul), format!("× {}", n), "")).collect();
        let mut draw = Vec::new();
        for (w, n) in &load.per_side {
            for _ in 0..*n {
                if draw.len() < 12 {
                    draw.push(PlateDraw { label: ss(weight(*w)), h: (0.35 + 0.65 * (*w / max_w)) as f32 });
                }
            }
        }
        let note = if load.below_bar {
            "Lighter than the empty bar".to_string()
        } else if load.short > 0.0 {
            format!("{} {} can't be loaded with your plates", weight(load.short), ul)
        } else if load.per_side.is_empty() {
            "Just the bar".to_string()
        } else {
            "Loads exactly".to_string()
        };
        let stock: Vec<Pair> = t.plates.plates.iter().map(|p| pair(&format!("{} {}", weight(p.w), ul), format!("{}", p.n / 2 * 2), "")).collect();

        // 1RM calculator
        let (w, r, f) = (self.orm_w_eff(), self.orm_r_eff(), t.formula);
        let est = onerm::estimate(f, w, r);
        let rows: Vec<Pair> = match (est, self.tr.orm_mode) {
            (Some(e), 0) => onerm::rep_table(f, e)
                .iter()
                .map(|x| pair(&if x.reps == 1 { "1 rep".to_string() } else { format!("{} reps", x.reps) }, format!("{} {}", weight(x.weight), ul), &format!("{:.0}%", x.percent)))
                .collect(),
            (Some(e), _) => (0..=10).map(|k| 100 - k * 5).map(|p| pair(&format!("{}%", p), format!("{} {}", weight(onerm::weight_at_percent(e, p as f64)), ul), "")).collect(),
            _ => Vec::new(),
        };
        let formulas: Vec<ChoiceItem> = Formula::ALL.iter().map(|x| ChoiceItem { label: ss(x.name()), on: *x == f }).collect();
        let onote = if r == 1 { "A single rep is already your max".to_string() } else if r > onerm::REP_CAP { format!("Sets above {} reps are estimated as {}-rep sets", onerm::REP_CAP, onerm::REP_CAP) } else { String::new() };

        let (bar, mod_body, mod_plates, mod_effort) = (t.plates.bar, t.modules.body, t.modules.plates, t.modules.effort);
        let (orm_mode, orm_result) = (self.tr.orm_mode as i32, est.map(|e| weight(e)).unwrap_or_else(|| "—".into()));
        self.with_ui(move |ui| {
            let a = ui.global::<AppState>();
            a.set_mod_body(mod_body);
            a.set_mod_effort(mod_effort);
            a.set_mod_plates(mod_plates);
            a.set_plate_target(ss(weight(target)));
            a.set_plate_unit(ss(ul));
            a.set_plate_total(ss(format!("{} {}", weight(load.total), ul)));
            a.set_plate_note(ss(note));
            a.set_plate_warn(load.below_bar || load.short > 0.0);
            a.set_plate_lines(model(lines));
            a.set_plate_draw(model(draw));
            a.set_plate_bar(ss(format!("{} {}", weight(bar), ul)));
            a.set_plate_stock(model(stock));
            a.set_orm_weight(ss(weight(w)));
            a.set_orm_reps(ss(format!("{}", r)));
            a.set_orm_result(ss(orm_result));
            a.set_orm_unit(ss(ul));
            a.set_orm_note(ss(onote));
            a.set_orm_mode(orm_mode);
            a.set_orm_formulas(model(formulas));
            a.set_orm_rows(model(rows));
        });
    }
}
