//! Pure algorithms that turn raw sensor readings into steps and distance.

/// Step detector driven by accelerometer samples (m/s², including gravity).
///
/// A step is a peak of the high-pass-filtered acceleration magnitude. To avoid
/// counting random phone movement, steps are only counted once five peaks occur
/// within four seconds; after that every peak counts until a two second pause.
#[derive(Debug, Clone)]
pub struct StepDetector {
    gravity: f64,
    filtered: f64,
    armed: bool,
    last_step_ms: i64,
    candidates: Vec<i64>,
    counting: bool,
    last_peak_ms: i64,
    /// Set while a bike ride is active; steps are ignored then.
    pub riding: bool,
}

impl Default for StepDetector {
    fn default() -> Self {
        StepDetector {
            gravity: 9.8,
            filtered: 0.0,
            armed: false,
            last_step_ms: 0,
            candidates: Vec::new(),
            counting: false,
            last_peak_ms: 0,
            riding: false,
        }
    }
}

impl StepDetector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        let riding = self.riding;
        *self = Self::default();
        self.riding = riding;
    }

    /// Feed one accelerometer sample. Returns how many steps to add (usually 0 or 1).
    pub fn feed(&mut self, t_ms: i64, x: f64, y: f64, z: f64) -> u32 {
        let m = (x * x + y * y + z * z).sqrt();
        self.gravity = self.gravity * 0.98 + m * 0.02;
        self.filtered = self.filtered * 0.6 + (m - self.gravity) * 0.4;
        let mut steps = 0;
        if self.filtered > 1.1 && !self.armed && t_ms - self.last_step_ms > 300 {
            self.armed = true;
            self.last_step_ms = t_ms;
            steps = self.peak(t_ms);
        }
        if self.filtered < 0.3 {
            self.armed = false;
        }
        steps
    }

    fn peak(&mut self, t: i64) -> u32 {
        if self.riding {
            return 0;
        }
        if self.counting && t - self.last_peak_ms > 2000 {
            self.counting = false;
            self.candidates.clear();
        }
        self.last_peak_ms = t;
        if self.counting {
            return 1;
        }
        self.candidates.retain(|&c| t - c < 4000);
        self.candidates.push(t);
        if self.candidates.len() >= 5 {
            self.counting = true;
            let n = self.candidates.len() as u32;
            self.candidates.clear();
            return n;
        }
        0
    }
}

/// Great-circle distance in metres.
pub fn haversine_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6_371_000.0;
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dl = (lat2 - lat1).to_radians();
    let dn = (lon2 - lon1).to_radians();
    let h = (dl / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dn / 2.0).sin().powi(2);
    2.0 * r * h.sqrt().asin()
}

/// Accumulates bike distance from GPS fixes, filtering noise and teleports.
#[derive(Debug, Clone, Default)]
pub struct RideTracker {
    last: Option<(f64, f64, i64)>,
}

impl RideTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.last = None;
    }

    /// Returns the distance in kilometres to add for this fix (0 when ignored).
    pub fn on_fix(&mut self, lat: f64, lon: f64, accuracy_m: f64, t_ms: i64) -> f64 {
        if accuracy_m > 25.0 {
            return 0.0;
        }
        let Some((plat, plon, pt)) = self.last else {
            self.last = Some((lat, lon, t_ms));
            return 0.0;
        };
        let d = haversine_m(plat, plon, lat, lon);
        let dt = (t_ms - pt) as f64 / 1000.0;
        if d < 4.0 {
            return 0.0;
        }
        self.last = Some((lat, lon, t_ms));
        if dt > 0.0 && d / dt < 22.0 { d / 1000.0 } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simulate walking: ~2 steps/second as a sine bump on top of gravity.
    fn walk(d: &mut StepDetector, from_ms: i64, secs: f64) -> u32 {
        let mut total = 0;
        let mut t = from_ms;
        let end = from_ms + (secs * 1000.0) as i64;
        while t < end {
            let phase = (t - from_ms) as f64 / 1000.0 * 2.0 * std::f64::consts::TAU / 2.0 * 2.0;
            let z = 9.8 + 3.0 * phase.sin();
            total += d.feed(t, 0.0, 0.0, z);
            t += 20;
        }
        total
    }

    #[test]
    fn walking_is_counted_after_warmup() {
        let mut d = StepDetector::new();
        let n = walk(&mut d, 1000, 10.0);
        assert!(n >= 10, "expected steady counting, got {n}");
    }

    #[test]
    fn standing_still_counts_nothing() {
        let mut d = StepDetector::new();
        let mut n = 0;
        for i in 0..500 {
            n += d.feed(i * 20, 0.1, 0.2, 9.81);
        }
        assert_eq!(n, 0);
    }

    #[test]
    fn single_shake_is_ignored() {
        let mut d = StepDetector::new();
        for i in 0..100 {
            d.feed(i * 20, 0.0, 0.0, 9.8);
        }
        let mut n = 0;
        for i in 0..10 {
            n += d.feed(2000 + i * 20, 0.0, 0.0, 9.8 + 5.0);
        }
        for i in 0..100 {
            n += d.feed(2200 + i * 20, 0.0, 0.0, 9.8);
        }
        assert_eq!(n, 0);
    }

    #[test]
    fn riding_suppresses_steps() {
        let mut d = StepDetector::new();
        d.riding = true;
        assert_eq!(walk(&mut d, 0, 10.0), 0);
    }

    #[test]
    fn haversine_known_distance() {
        // ~111.2 km per degree of latitude
        let d = haversine_m(0.0, 0.0, 1.0, 0.0);
        assert!((d - 111_195.0).abs() < 200.0);
    }

    #[test]
    fn ride_filters_noise_and_jumps() {
        let mut r = RideTracker::new();
        assert_eq!(r.on_fix(23.8, 90.4, 5.0, 0), 0.0); // first fix
        assert_eq!(r.on_fix(23.8, 90.4, 80.0, 1000), 0.0); // poor accuracy
        assert_eq!(r.on_fix(23.800005, 90.4, 5.0, 2000), 0.0); // < 4 m jitter
        let km = r.on_fix(23.8002, 90.4, 5.0, 5000); // ~22 m in 5 s
        assert!((km - 0.0222).abs() < 0.002, "{km}");
        assert_eq!(r.on_fix(23.9, 90.4, 5.0, 6000), 0.0); // teleport > 22 m/s
    }
}
