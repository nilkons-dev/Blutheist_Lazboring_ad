//! Pace from GPS. It never changes the step count: indoors GPS cannot see a few metres of walking.
use crate::sensors::haversine_m;
use std::collections::VecDeque;

#[derive(Debug, Default)]
pub struct WalkCheck {
    /// (lat, lon, accuracy, time) of recent accurate fixes.
    fixes: VecDeque<(f64, f64, f64, i64)>,
}

impl WalkCheck {
    pub fn on_fix(&mut self, lat: f64, lon: f64, accuracy_m: f64, now: i64) {
        if accuracy_m > 20.0 {
            return;
        }
        self.fixes.push_back((lat, lon, accuracy_m, now));
        while self.fixes.front().is_some_and(|f| now - f.3 > 30_000) {
            self.fixes.pop_front();
        }
    }

    fn fresh(&self, now: i64) -> Option<(f64, f64, f64, i64)> {
        self.fixes.back().copied().filter(|f| now - f.3 <= 10_000)
    }

    /// Pace in words, from the distance covered over the last 5 to 20 seconds.
    pub fn pace(&self, now: i64) -> Option<String> {
        let last = self.fresh(now)?;
        let from = self.fixes.iter().find(|f| (5_000..=20_000).contains(&(last.3 - f.3)))?;
        let v = haversine_m(from.0, from.1, last.0, last.1) / ((last.3 - from.3) as f64 / 1000.0);
        let word = match v {
            v if v < 0.4 => "standing",
            v if v < 1.0 => "slow walk",
            v if v < 1.7 => "walking",
            v if v < 2.5 => "fast walk",
            v if v < 7.0 => "running",
            _ => "vehicle speed",
        };
        Some(format!("{word}, {:.1} km/h", v * 3.6))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pace_is_named() {
        let mut w = WalkCheck::default();
        for s in 1..=12 {
            w.on_fix(22.0 + 1.3 * s as f64 / 111_000.0, 89.0, 8.0, s * 1000);
        }
        assert!(w.pace(12_000).unwrap().starts_with("walking"));
    }
}
