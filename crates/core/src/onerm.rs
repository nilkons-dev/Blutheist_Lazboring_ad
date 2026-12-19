//! Estimated one-rep max. Seven published formulas; Epley is the default.
//! Estimates are only trusted up to `REP_CAP` reps: beyond that the sets are treated as 12-rep sets.

use serde::{Deserialize, Serialize};

pub const REP_CAP: u32 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Formula {
    #[default]
    Epley,
    Brzycki,
    Lombardi,
    OConner,
    Mayhew,
    Wathan,
    Lander,
}

impl Formula {
    pub const ALL: [Formula; 7] = [
        Formula::Epley,
        Formula::Brzycki,
        Formula::Lombardi,
        Formula::OConner,
        Formula::Mayhew,
        Formula::Wathan,
        Formula::Lander,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Formula::Epley => "Epley",
            Formula::Brzycki => "Brzycki",
            Formula::Lombardi => "Lombardi",
            Formula::OConner => "O'Conner",
            Formula::Mayhew => "Mayhew",
            Formula::Wathan => "Wathan",
            Formula::Lander => "Lander",
        }
    }
}

/// Estimated 1RM for `weight` lifted `reps` times. `None` for zero/negative weight or zero reps.
pub fn estimate(f: Formula, weight: f64, reps: u32) -> Option<f64> {
    if !(weight > 0.0) || reps == 0 {
        return None;
    }
    if reps == 1 {
        return Some(weight);
    }
    let r = reps.min(REP_CAP) as f64;
    Some(match f {
        Formula::Epley => weight * (1.0 + r / 30.0),
        Formula::Brzycki => weight * 36.0 / (37.0 - r),
        Formula::Lombardi => weight * r.powf(0.10),
        Formula::OConner => weight * (1.0 + 0.025 * r),
        Formula::Mayhew => 100.0 * weight / (52.2 + 41.9 * (-0.055 * r).exp()),
        Formula::Wathan => 100.0 * weight / (48.8 + 53.8 * (-0.075 * r).exp()),
        Formula::Lander => 100.0 * weight / (101.3 - 2.67123 * r),
    })
}

/// Percentage of 1RM that `reps` repetitions represent (100 for a single).
pub fn percent_of_1rm(f: Formula, reps: u32) -> Option<f64> {
    estimate(f, 1.0, reps).map(|e| 100.0 / e)
}

/// Weight you can lift for `reps` repetitions given a 1RM.
pub fn weight_for_reps(f: Formula, one_rm: f64, reps: u32) -> Option<f64> {
    percent_of_1rm(f, reps).filter(|_| one_rm > 0.0).map(|p| one_rm * p / 100.0)
}

pub fn weight_at_percent(one_rm: f64, percent: f64) -> f64 {
    one_rm * percent / 100.0
}

#[derive(Clone, Debug, PartialEq)]
pub struct RepRow {
    pub reps: u32,
    pub percent: f64,
    pub weight: f64,
}

/// Rep table 1..=REP_CAP for the percentage calculator.
pub fn rep_table(f: Formula, one_rm: f64) -> Vec<RepRow> {
    (1..=REP_CAP)
        .filter_map(|reps| {
            let percent = percent_of_1rm(f, reps)?;
            Some(RepRow { reps, percent, weight: one_rm * percent / 100.0 })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn known_values_for_100_by_5() {
        assert!(near(estimate(Formula::Epley, 100.0, 5).unwrap(), 116.667));
        assert!(near(estimate(Formula::Brzycki, 100.0, 5).unwrap(), 112.5));
        assert!(near(estimate(Formula::OConner, 100.0, 5).unwrap(), 112.5));
        assert!(near(estimate(Formula::Lombardi, 100.0, 5).unwrap(), 117.46));
    }

    #[test]
    fn every_formula_is_sane_and_increasing() {
        for f in Formula::ALL {
            assert!(near(estimate(f, 100.0, 1).unwrap(), 100.0), "{f:?} single");
            let five = estimate(f, 100.0, 5).unwrap();
            assert!((105.0..125.0).contains(&five), "{f:?} gave {five}");
            for r in 1..REP_CAP {
                assert!(estimate(f, 100.0, r + 1).unwrap() > estimate(f, 100.0, r).unwrap(), "{f:?} at {r}");
            }
        }
    }

    #[test]
    fn reps_above_cap_count_as_cap() {
        for f in Formula::ALL {
            assert_eq!(estimate(f, 60.0, 30), estimate(f, 60.0, REP_CAP));
        }
    }

    #[test]
    fn invalid_input_is_none() {
        assert_eq!(estimate(Formula::Epley, 0.0, 5), None);
        assert_eq!(estimate(Formula::Epley, -5.0, 5), None);
        assert_eq!(estimate(Formula::Epley, 100.0, 0), None);
        assert_eq!(weight_for_reps(Formula::Epley, 0.0, 5), None);
    }

    #[test]
    fn weight_and_estimate_are_inverse() {
        for f in Formula::ALL {
            for r in 1..=REP_CAP {
                let e = estimate(f, 80.0, r).unwrap();
                assert!(near(weight_for_reps(f, e, r).unwrap(), 80.0), "{f:?} {r}");
            }
        }
    }

    #[test]
    fn rep_table_starts_at_100_percent_and_falls() {
        let t = rep_table(Formula::Epley, 150.0);
        assert_eq!(t.len(), REP_CAP as usize);
        assert!(near(t[0].percent, 100.0) && near(t[0].weight, 150.0));
        assert!(t.windows(2).all(|w| w[1].weight < w[0].weight));
        assert!(near(weight_at_percent(200.0, 75.0), 150.0));
    }
}
