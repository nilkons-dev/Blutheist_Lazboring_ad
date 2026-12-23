//! Optional outdoor check: steps count only if GPS shows the phone changing place.
//! Without a fresh accurate fix (indoors) steps pass through unchanged.
use crate::sensors::haversine_m;
use std::collections::VecDeque;

/// Steps with no movement for this long are thrown away.
const HOLD_MS: i64 = 45_000;

#[derive(Debug, Default)]
pub struct WalkCheck {
    /// (lat, lon, accuracy, time) of recent accurate fixes.
    fixes: VecDeque<(f64, f64, f64, i64)>,
    held: VecDeque<(i64, u32)>,
    last_call: i64,
    /// Steps thrown away because GPS showed no movement.
    pub dropped: u32,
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

    /// Farther from a recent fix than GPS noise explains.
    fn moved(&self, last: (f64, f64, f64, i64)) -> bool {
        self.fixes.iter().any(|f| {
            last.3 - f.3 <= 30_000 && haversine_m(f.0, f.1, last.0, last.1) >= 12f64.max(f.2).max(last.2)
        })
    }

    /// Steps still waiting for GPS to show movement.
    pub fn waiting(&self) -> u32 {
        self.held.iter().map(|h| h.1).sum()
    }

    /// Call about once a second with the new steps; returns the steps to count now.
    pub fn filter(&mut self, now: i64, steps: u32) -> u32 {
        // After a pause in calls (screen off) the backlog cannot be judged.
        let stalled = now - self.last_call > 5_000;
        self.last_call = now;
        let last = self.fresh(now);
        if stalled || last.map_or(true, |f| self.moved(f)) {
            return steps + self.held.drain(..).map(|h| h.1).sum::<u32>();
        }
        if steps > 0 {
            self.held.push_back((now, steps));
        }
        while self.held.front().is_some_and(|h| now - h.0 > HOLD_MS) {
            self.dropped += self.held.pop_front().map_or(0, |h| h.1);
        }
        0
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

    /// Seconds of 2 steps/s while moving `speed` m/s north; returns steps counted.
    fn run(speed: f64, accuracy: f64, secs: i64) -> u32 {
        let mut w = WalkCheck::default();
        w.filter(1000, 0);
        (2..2 + secs).map(|s| {
            w.on_fix(22.0 + speed * s as f64 / 111_000.0, 89.0, accuracy, s * 1000);
            w.filter(s * 1000, 2)
        }).sum()
    }

    #[test]
    fn walking_is_counted_and_standing_shake_is_not() {
        assert!(run(1.2, 8.0, 60) >= 110);
        assert_eq!(run(0.0, 8.0, 60), 0);
        let mut w = WalkCheck::default();
        for s in 1..=60 {
            w.on_fix(22.0, 89.0, 8.0, s * 1000);
            w.filter(s * 1000, 1);
        }
        assert!(w.dropped >= 10);
        assert_eq!(w.dropped + w.waiting(), 60, "every step is either dropped or still waiting");
    }

    #[test]
    fn poor_or_missing_gps_passes_steps_through() {
        assert_eq!(run(0.0, 60.0, 30), 60);
        assert_eq!(WalkCheck::default().filter(100_000, 7), 7);
    }

    #[test]
    fn pace_is_named() {
        let mut w = WalkCheck::default();
        for s in 1..=12 {
            w.on_fix(22.0 + 1.3 * s as f64 / 111_000.0, 89.0, 8.0, s * 1000);
        }
        assert!(w.pace(12_000).unwrap().starts_with("walking"));
    }
}
