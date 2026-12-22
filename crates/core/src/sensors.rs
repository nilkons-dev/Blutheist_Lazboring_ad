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
    rhythm: Rhythm,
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
            rhythm: Rhythm::default(),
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
        if self.filtered > 1.1 && !self.armed && t_ms - self.last_step_ms > 250 {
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
        if self.riding { 0 } else { self.rhythm.step(t) }
    }
}

/// Accepts step events only while they are evenly spaced.
#[derive(Debug, Clone, Default)]
pub struct Rhythm {
    candidates: Vec<i64>,
    counting: bool,
    last_ms: i64,
    pace_ms: i64,
}

impl Rhythm {
    pub fn step(&mut self, t: i64) -> u32 {
        let gap = t - self.last_ms;
        self.last_ms = t;
        // A long pause ends the walk; so does a sudden break in rhythm.
        if gap > 2000 || (self.counting && !fits(gap, self.pace_ms)) {
            self.counting = false;
            self.candidates.clear();
        }
        if self.counting {
            self.pace_ms = (self.pace_ms * 3 + gap) / 4;
            return 1;
        }
        self.candidates.push(t);
        if self.candidates.len() < WARMUP {
            return 0;
        }
        let pace = (t - self.candidates[0]) / (WARMUP as i64 - 1);
        if self.candidates.windows(2).all(|w| fits(w[1] - w[0], pace)) {
            self.counting = true;
            self.pace_ms = pace;
            self.candidates.clear();
            return WARMUP as u32;
        }
        self.candidates.remove(0);
        0
    }
}

/// Peaks needed, evenly spaced, before anything is counted.
const WARMUP: usize = 6;

/// Is this interval a plausible step (walk to sprint) close to the current pace?
fn fits(gap: i64, pace: i64) -> bool {
    (250..=1200).contains(&gap) && (gap - pace).abs() * 100 <= pace * 30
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

    fn jolts(gaps: &[i64]) -> u32 {
        let mut d = StepDetector::new();
        let (mut t, mut n) = (0, 0);
        for gap in gaps.iter().cycle().take(40) {
            for i in 0..gap / 20 {
                let z = if i < 5 { 14.0 } else { 9.8 };
                n += d.feed(t, 0.0, 0.0, z);
                t += 20;
            }
        }
        n
    }

    #[test]
    fn irregular_jolts_are_rejected() {
        assert_eq!(jolts(&[300, 900, 420, 1100, 340]), 0);
    }

    #[test]
    fn steady_running_is_counted() {
        assert!(jolts(&[340]) >= 35);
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
