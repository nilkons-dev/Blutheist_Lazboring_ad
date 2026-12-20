//! Plate calculator: which plates go on each side of the bar. Unit-agnostic (kg or lb) — the
//! setup and the target must simply use the same unit. Greedy from the heaviest plate, which is
//! optimal for the usual plate sets (each plate divides the next larger one's gaps).

use serde::{Deserialize, Serialize};

/// `n` is the TOTAL number of plates owned (both sides together).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlateStock {
    pub w: f64,
    pub n: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlateSetup {
    pub bar: f64,
    pub plates: Vec<PlateStock>,
}

impl Default for PlateSetup {
    fn default() -> Self {
        PlateSetup::kg()
    }
}

impl PlateSetup {
    pub fn kg() -> Self {
        PlateSetup {
            bar: 20.0,
            plates: [25.0, 20.0, 15.0, 10.0, 5.0, 2.5, 1.25].iter().map(|&w| PlateStock { w, n: 10 }).collect(),
        }
    }

    pub fn lb() -> Self {
        PlateSetup {
            bar: 45.0,
            plates: [45.0, 35.0, 25.0, 10.0, 5.0, 2.5].iter().map(|&w| PlateStock { w, n: 10 }).collect(),
        }
    }
}

impl PlateSetup {
    /// True when this is exactly the stock kg or lb setup (nothing customised yet).
    pub fn is_stock(&self) -> bool {
        *self == PlateSetup::kg() || *self == PlateSetup::lb()
    }

    /// Changes how many of plate `idx` are owned (both sides together). Plates come in pairs,
    /// so the count moves by `d` pairs and stays within 0..=40.
    pub fn nudge_plate(&mut self, idx: usize, d: i32) -> bool {
        let Some(p) = self.plates.get_mut(idx) else { return false };
        let n = (p.n as i32 / 2 * 2 + d * 2).clamp(0, 40) as u32;
        let changed = n != p.n;
        p.n = n;
        changed
    }

    /// Moves the bar weight by `d` (in the setup's own unit), keeping it between 0 and 100.
    pub fn nudge_bar(&mut self, d: f64) {
        self.bar = (((self.bar + d) * 100.0).round() / 100.0).clamp(0.0, 100.0);
    }

    /// Converts every weight to another unit (`factor` = new units per old unit), rounded to the
    /// nearest quarter so the numbers stay readable.
    pub fn converted(&self, factor: f64) -> PlateSetup {
        let q = |x: f64| (x * factor * 4.0).round() / 4.0;
        PlateSetup { bar: q(self.bar), plates: self.plates.iter().map(|p| PlateStock { w: q(p.w), n: p.n }).collect() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Loading {
    /// (plate weight, count) for ONE side, heaviest first.
    pub per_side: Vec<(f64, u32)>,
    /// Bar plus all plates, both sides.
    pub total: f64,
    /// How much of the target could not be loaded with the plates owned (>= 0).
    pub short: f64,
    /// The target was lighter than the empty bar.
    pub below_bar: bool,
}

fn hund(x: f64) -> i64 {
    (x * 100.0).round() as i64
}

pub fn load(setup: &PlateSetup, target: f64) -> Loading {
    let bar = hund(setup.bar);
    let want = hund(target);
    let mut stock: Vec<(i64, u32)> = setup.plates.iter().filter(|p| p.w > 0.0).map(|p| (hund(p.w), p.n / 2)).collect();
    stock.sort_by(|a, b| b.0.cmp(&a.0));

    let mut left = ((want - bar) / 2).max(0);
    let mut per_side = Vec::new();
    let mut side_total = 0;
    for (w, pairs) in stock {
        if w == 0 {
            continue;
        }
        let take = ((left / w) as u32).min(pairs);
        if take > 0 {
            per_side.push((w as f64 / 100.0, take));
            left -= w * take as i64;
            side_total += w * take as i64;
        }
    }
    let total = bar + 2 * side_total;
    Loading {
        per_side,
        total: total as f64 / 100.0,
        short: ((want - total).max(0)) as f64 / 100.0,
        below_bar: want < bar,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hundred_kg_is_25_and_15_per_side() {
        let l = load(&PlateSetup::kg(), 100.0);
        assert_eq!(l.per_side, vec![(25.0, 1), (15.0, 1)]);
        assert_eq!((l.total, l.short, l.below_bar), (100.0, 0.0, false));
    }

    #[test]
    fn fractional_plates_are_used() {
        let l = load(&PlateSetup::kg(), 62.5);
        assert_eq!(l.per_side, vec![(20.0, 1), (1.25, 1)]);
        assert_eq!(l.total, 62.5);
    }

    #[test]
    fn unreachable_remainder_is_reported() {
        let l = load(&PlateSetup::kg(), 21.0);
        assert!(l.per_side.is_empty());
        assert_eq!((l.total, l.short), (20.0, 1.0));
    }

    #[test]
    fn limited_stock_is_respected() {
        let s = PlateSetup { bar: 20.0, plates: vec![PlateStock { w: 25.0, n: 2 }] };
        let l = load(&s, 120.0);
        assert_eq!(l.per_side, vec![(25.0, 1)]);
        assert_eq!((l.total, l.short), (70.0, 50.0));
        // an odd plate can't be paired, so it is never used
        let odd = PlateSetup { bar: 20.0, plates: vec![PlateStock { w: 25.0, n: 1 }] };
        assert!(load(&odd, 70.0).per_side.is_empty());
    }

    #[test]
    fn pounds_work_the_same_way() {
        let l = load(&PlateSetup::lb(), 225.0);
        assert_eq!(l.per_side, vec![(45.0, 2)]);
        assert_eq!(l.total, 225.0);
    }

    #[test]
    fn lighter_than_the_bar() {
        let l = load(&PlateSetup::kg(), 10.0);
        assert!(l.below_bar && l.per_side.is_empty());
        assert_eq!(l.total, 20.0);
    }

    #[test]
    fn unsorted_setup_still_loads_heaviest_first() {
        let s = PlateSetup { bar: 20.0, plates: vec![PlateStock { w: 5.0, n: 10 }, PlateStock { w: 20.0, n: 10 }] };
        assert_eq!(load(&s, 85.0).per_side, vec![(20.0, 1), (5.0, 2)]);
    }
    #[test]
    fn plate_counts_move_in_pairs_and_stay_in_range() {
        let mut s = PlateSetup::kg();
        assert!(s.nudge_plate(0, 1));
        assert_eq!(s.plates[0].n, 12);
        assert!(s.nudge_plate(0, -10));
        assert_eq!(s.plates[0].n, 0);
        assert!(!s.nudge_plate(0, -1), "already at zero");
        for _ in 0..30 {
            s.nudge_plate(1, 1);
        }
        assert_eq!(s.plates[1].n, 40);
        assert!(!s.nudge_plate(99, 1));
        // an odd stock rounds down to whole pairs when nudged
        s.plates[2].n = 5;
        s.nudge_plate(2, 1);
        assert_eq!(s.plates[2].n, 6);
    }

    #[test]
    fn bar_weight_is_clamped() {
        let mut s = PlateSetup::kg();
        s.nudge_bar(2.5);
        assert_eq!(s.bar, 22.5);
        s.nudge_bar(-500.0);
        assert_eq!(s.bar, 0.0);
        s.nudge_bar(500.0);
        assert_eq!(s.bar, 100.0);
    }

    #[test]
    fn stock_detection_and_conversion() {
        assert!(PlateSetup::kg().is_stock() && PlateSetup::lb().is_stock());
        let mut c = PlateSetup::kg();
        c.nudge_bar(5.0);
        assert!(!c.is_stock());
        let lb = PlateSetup::kg().converted(1.0 / 0.453_592_37);
        assert_eq!(lb.bar, 44.0, "20 kg is 44.09 lb, rounded to a quarter");
        assert_eq!(lb.plates[0].n, 10);
    }
}
