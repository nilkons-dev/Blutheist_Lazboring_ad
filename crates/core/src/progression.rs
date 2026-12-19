//! Progressive-overload suggestions: linear, double progression and automatic deload.
//! Weights are in whatever unit the caller uses (the app stores kg).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// Add weight every session in which every set reached the target reps.
    Linear,
    /// Work inside a rep range; add weight only after every set reaches the top of the range.
    #[default]
    Double,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub mode: Mode,
    /// Bottom of the rep range (Linear ignores it).
    pub rmin: u32,
    /// Top of the rep range; also the target reps for Linear.
    pub rmax: u32,
    /// Smallest weight jump (e.g. 2.5 kg).
    pub step: f64,
    /// Consecutive failed sessions before a deload is suggested.
    pub deload_after: u32,
    /// Fraction removed on a deload (0.10 = 10 %).
    pub deload_pct: f64,
}

impl Default for Config {
    fn default() -> Self {
        Config { mode: Mode::Double, rmin: 8, rmax: 12, step: 2.5, deload_after: 3, deload_pct: 0.10 }
    }
}

/// One working set (warm-ups are not passed in).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkSet {
    pub w: f64,
    pub r: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// No history yet.
    Start,
    Increase,
    Hold,
    Deload,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub kind: Kind,
    pub weight: f64,
    pub reps: u32,
    /// One-line explanation shown under the target.
    pub why: String,
}

fn round_step(x: f64, step: f64) -> f64 {
    if step > 0.0 { (x / step).round() * step } else { x }
}

fn num(x: f64) -> String {
    if (x - x.round()).abs() < 1e-9 { format!("{}", x as i64) } else { format!("{:.2}", x).trim_end_matches('0').to_string() }
}

/// Sets done at the session's heaviest weight; lighter back-off sets don't judge the session.
fn top_sets(session: &[WorkSet]) -> (f64, Vec<WorkSet>) {
    let top = session.iter().map(|s| s.w).fold(0.0, f64::max);
    (top, session.iter().copied().filter(|s| s.w >= top - 1e-9 && s.r > 0).collect())
}

fn succeeded(cfg: &Config, session: &[WorkSet]) -> bool {
    let (_, sets) = top_sets(session);
    if sets.is_empty() {
        return false;
    }
    let need = if cfg.mode == Mode::Linear { cfg.rmax } else { cfg.rmin };
    sets.iter().all(|s| s.r >= need)
}

/// `history` is newest session first. Sessions with no completed set are ignored.
pub fn suggest(cfg: &Config, history: &[Vec<WorkSet>]) -> Suggestion {
    let hist: Vec<&Vec<WorkSet>> = history.iter().filter(|s| s.iter().any(|x| x.r > 0 && x.w >= 0.0)).collect();
    let target = if cfg.mode == Mode::Linear { cfg.rmax } else { cfg.rmin };
    let Some(last) = hist.first() else {
        return Suggestion {
            kind: Kind::Start,
            weight: 0.0,
            reps: target,
            why: format!("No history yet. Pick a weight you can lift for {target} reps with about 2 in reserve."),
        };
    };
    let (top, sets) = top_sets(last);
    let fails = hist.iter().take_while(|s| !succeeded(cfg, s)).count() as u32;

    if cfg.deload_after > 0 && fails >= cfg.deload_after {
        let w = round_step(top * (1.0 - cfg.deload_pct), cfg.step).max(0.0);
        return Suggestion {
            kind: Kind::Deload,
            weight: w,
            reps: target,
            why: format!(
                "{fails} sessions in a row missed the target. Deload to {} and rebuild.",
                num(w)
            ),
        };
    }

    match cfg.mode {
        Mode::Linear => {
            if succeeded(cfg, last) {
                let w = top + cfg.step;
                Suggestion { kind: Kind::Increase, weight: w, reps: cfg.rmax, why: format!("Every set hit {} reps at {}. Add {}.", cfg.rmax, num(top), num(cfg.step)) }
            } else {
                Suggestion { kind: Kind::Hold, weight: top, reps: cfg.rmax, why: format!("Not every set reached {} reps. Repeat {}.", cfg.rmax, num(top)) }
            }
        }
        Mode::Double => {
            let lowest = sets.iter().map(|s| s.r).min().unwrap_or(0);
            if lowest >= cfg.rmax {
                let w = top + cfg.step;
                Suggestion { kind: Kind::Increase, weight: w, reps: cfg.rmin, why: format!("Every set reached {} reps. Add {} and restart at {}.", cfg.rmax, num(cfg.step), cfg.rmin) }
            } else if lowest >= cfg.rmin {
                let reps = (lowest + 1).min(cfg.rmax);
                Suggestion { kind: Kind::Hold, weight: top, reps, why: format!("Stay at {} and aim for {} reps on every set.", num(top), reps) }
            } else {
                Suggestion { kind: Kind::Hold, weight: top, reps: cfg.rmin, why: format!("Below {} reps on some sets. Repeat {}.", cfg.rmin, num(top)) }
            }
        }
    }
}

/// Manual deload target (the "Deload" button): `pct` off the last top weight.
pub fn deload_weight(last_top: f64, pct: f64, step: f64) -> f64 {
    round_step(last_top * (1.0 - pct), step).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(w: f64, r: &[u32]) -> Vec<WorkSet> {
        r.iter().map(|&r| WorkSet { w, r }).collect()
    }

    #[test]
    fn no_history_means_start() {
        let g = suggest(&Config::default(), &[]);
        assert_eq!((g.kind, g.weight, g.reps), (Kind::Start, 0.0, 8));
        let empty = suggest(&Config::default(), &[s(50.0, &[0, 0])]);
        assert_eq!(empty.kind, Kind::Start);
    }

    #[test]
    fn double_increases_only_when_every_set_hits_the_top() {
        let c = Config::default(); // 8-12, step 2.5
        let up = suggest(&c, &[s(50.0, &[12, 12, 12])]);
        assert_eq!((up.kind, up.weight, up.reps), (Kind::Increase, 52.5, 8));
        let hold = suggest(&c, &[s(50.0, &[12, 10, 9])]);
        assert_eq!((hold.kind, hold.weight, hold.reps), (Kind::Hold, 50.0, 10));
        let fail = suggest(&c, &[s(50.0, &[8, 6, 5])]);
        assert_eq!((fail.kind, fail.weight, fail.reps), (Kind::Hold, 50.0, 8));
    }

    #[test]
    fn linear_adds_weight_on_success() {
        let c = Config { mode: Mode::Linear, rmin: 5, rmax: 5, ..Config::default() };
        let up = suggest(&c, &[s(100.0, &[5, 5, 5, 5, 5])]);
        assert_eq!((up.kind, up.weight, up.reps), (Kind::Increase, 102.5, 5));
        let miss = suggest(&c, &[s(100.0, &[5, 5, 5, 4, 4])]);
        assert_eq!((miss.kind, miss.weight), (Kind::Hold, 100.0));
    }

    #[test]
    fn three_misses_in_a_row_trigger_a_deload() {
        let c = Config { mode: Mode::Linear, rmin: 5, rmax: 5, ..Config::default() };
        let h = vec![s(100.0, &[5, 4, 4]), s(100.0, &[4, 4, 3]), s(100.0, &[5, 4, 4])];
        let g = suggest(&c, &h);
        assert_eq!((g.kind, g.weight), (Kind::Deload, 90.0));
        // two misses are not enough, and a success in between resets the count
        assert_eq!(suggest(&c, &h[..2]).kind, Kind::Hold);
        let reset = vec![s(100.0, &[4, 4, 4]), s(100.0, &[5, 5, 5]), s(100.0, &[4, 4, 4]), s(100.0, &[4, 4, 4])];
        assert_eq!(suggest(&c, &reset).kind, Kind::Hold);
    }

    #[test]
    fn deload_rounds_to_the_plate_step() {
        assert_eq!(deload_weight(85.0, 0.10, 2.5), 77.5);
        assert_eq!(deload_weight(0.0, 0.10, 2.5), 0.0);
    }

    #[test]
    fn back_off_sets_do_not_count_against_the_session() {
        let c = Config::default();
        let mut sess = s(60.0, &[12, 12]);
        sess.extend(s(50.0, &[8]));
        let g = suggest(&c, &[sess]);
        assert_eq!((g.kind, g.weight), (Kind::Increase, 62.5));
    }

    #[test]
    fn explanations_are_readable() {
        let g = suggest(&Config::default(), &[s(52.5, &[12, 12, 12])]);
        assert!(g.why.contains("Add 2.5"), "{}", g.why);
    }
}
