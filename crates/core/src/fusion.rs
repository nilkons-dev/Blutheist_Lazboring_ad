//! Combines step detector, step counter, accelerometer and gyroscope.
//! Thresholds are first estimates, tested on simulated data only.
use crate::{sensors::{Rhythm, StepDetector}, step_counter::StepCounter};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const DETECTOR: u32 = 1;
pub const COUNTER: u32 = 2;
pub const ACCEL: u32 = 4;
pub const GYRO: u32 = 8;
const WINDOW_MS: i64 = 2000;
/// Kept so that a late step event is judged by the motion at its own time.
const HISTORY_MS: i64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Source { Detector, Accelerometer, Counter, None }

/// Saved together with the day's total.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub day: String,
    counter: StepCounter,
    /// Steps already added since the last counter reading.
    ahead: u64,
    /// Calendar day of the last counter reading.
    #[serde(default)]
    read_day: String,
    /// Sensor time (ms since boot) of the last counter reading.
    #[serde(default)]
    t_ms: i64,
}

#[derive(Default)]
pub struct Fusion {
    mask: u32,
    peaks: StepDetector,
    rhythm: Rhythm,
    accel: VecDeque<(i64, f64)>,
    gyro: VecDeque<(i64, f64)>,
    last_t: [i64; 4],
    recovered: bool,
    last_seen: i64,
    last_detect: i64,
    pub checkpoint: Checkpoint,
    pub pending: u32,
    /// Steps of a day that ended before they were collected.
    closed: Option<(String, u32)>,
    /// Accelerometer steps seen while the step detector stayed silent.
    shadow: u32,
    detector_dead: bool,
    pub riding: bool,
    /// Set while a vehicle is detected.
    pub held: bool,
    seen: u32,
}

/// 1.0 up to `good`, falling to 0.0 at `bad`.
fn fade(v: f64, good: f64, bad: f64) -> f64 {
    ((bad - v) / (bad - good)).clamp(0.0, 1.0)
}

fn push(q: &mut VecDeque<(i64, f64)>, t: i64, v: f64) {
    q.push_back((t, v));
    while q.front().is_some_and(|f| t - f.0 > HISTORY_MS) {
        q.pop_front();
    }
}

impl Fusion {
    /// Begin a session with the sensors in `mask`, resuming from `saved`.
    pub fn start(&mut self, mask: u32, saved: Option<Checkpoint>, day: &str) {
        let riding = self.riding;
        *self = Fusion { mask, riding, ..Default::default() };
        // Steps from an earlier day are never recovered into today.
        self.checkpoint = saved.filter(|c| c.day == day).unwrap_or_default();
        self.checkpoint.day = day.into();
    }

    /// Set the sensors once the platform reports which ones started.
    pub fn set_mask(&mut self, mask: u32) {
        self.mask = mask;
    }

    pub fn source(&self) -> Source {
        if self.mask & DETECTOR != 0 && !self.detector_dead { Source::Detector }
        else if self.mask & ACCEL != 0 { Source::Accelerometer }
        else if self.mask & COUNTER != 0 { Source::Counter }
        else { Source::None }
    }

    /// Call with today's date before feeding; keeps each day's steps apart.
    pub fn set_day(&mut self, day: &str) {
        if self.checkpoint.day != day {
            let n = std::mem::take(&mut self.pending);
            if n > 0 {
                self.closed = Some((self.checkpoint.day.clone(), n));
            }
            self.checkpoint.day = day.into();
        }
    }

    pub fn take_closed(&mut self) -> Option<(String, u32)> {
        self.closed.take()
    }

    /// 0..=1: how much the two seconds up to `at` look like walking or running.
    pub fn confidence(&self, at: i64) -> f64 {
        let inside = |t: i64| t <= at && at - t <= WINDOW_MS;
        let accel: Vec<(i64, f64)> = self.accel.iter().copied().filter(|a| inside(a.0)).collect();
        let n = accel.len() as f64;
        if n < 10.0 {
            return 1.0; // no accelerometer evidence either way
        }
        let mean = accel.iter().map(|a| a.1).sum::<f64>() / n;
        let std = (accel.iter().map(|a| (a.1 - mean).powi(2)).sum::<f64>() / n).sqrt();
        // A stride lifts and drops the body, so the reading falls below gravity.
        // Sideways shaking only ever adds to gravity.
        if (accel.iter().filter(|a| a.1 < 9.3).count() as f64) < n * 0.08 {
            return 0.0;
        }
        let turns: Vec<f64> = self.gyro.iter().filter(|g| inside(g.0)).map(|g| g.1 * g.1).collect();
        let gyro = (turns.iter().sum::<f64>() / turns.len().max(1) as f64).sqrt();
        // Hard up-and-down motion with no rotation at all is not a human gait.
        if !turns.is_empty() && std > 3.0 && gyro < 0.4 {
            return 0.0;
        }
        // Fast mean crossings mean vibration rather than strides.
        let crossings = accel.iter().zip(accel.iter().skip(1))
            .filter(|(a, b)| (a.1 - mean) * (b.1 - mean) < 0.0 && (a.1 - b.1).abs() > 0.3)
            .count() as f64;
        let secs = (accel[accel.len() - 1].0 - accel[0].0).max(1) as f64 / 1000.0;
        if gyro > 2.5 && std < 1.0 {
            return 0.0; // wrist turning with no body movement
        }
        let strength = fade(std, 11.0, 16.0) * fade(-std, -1.0, -0.4);
        strength * fade(gyro, 6.0, 9.0) * fade(crossings / secs / 2.0, 6.0, 10.0)
    }

    /// Feed one sensor event; `kind` is one of the constants above.
    pub fn feed(&mut self, kind: u32, t_ms: i64, v: [f32; 3], boot: u64) {
        let slot = (kind.trailing_zeros() as usize).min(3);
        if t_ms <= self.last_t[slot] {
            return; // duplicate or out of order
        }
        self.last_t[slot] = t_ms;
        // Silence means Android paused delivery (app in background): catch up again.
        if self.mask & ACCEL != 0 && self.last_seen > 0 && t_ms - self.last_seen > 10_000 {
            self.recovered = false;
        }
        self.last_seen = self.last_seen.max(t_ms);
        let [x, y, z] = v.map(f64::from);
        let magnitude = (x * x + y * y + z * z).sqrt();
        match kind {
            GYRO => push(&mut self.gyro, t_ms, magnitude),
            ACCEL => {
                push(&mut self.accel, t_ms, magnitude);
                let source = self.source();
                if matches!(source, Source::Accelerometer | Source::Detector) {
                    let n = self.peaks.feed(t_ms, x, y, z);
                    if n > 0 && self.confidence(t_ms) < 0.5 {
                        self.peaks.reset();
                        self.shadow = 0;
                    } else if source == Source::Accelerometer {
                        self.add(n);
                    } else {
                        // 30 clear steps and not one detector event: stop trusting it.
                        self.shadow += n;
                        if self.shadow >= 30 {
                            self.detector_dead = true;
                            self.add(self.shadow);
                        }
                    }
                }
            }
            DETECTOR if self.source() == Source::Detector => {
                if t_ms - self.last_detect < 200 {
                    return; // the same step reported twice
                }
                self.last_detect = t_ms;
                self.shadow = 0;
                if self.confidence(t_ms) < 0.5 {
                    self.rhythm = Rhythm::default();
                } else {
                    let n = self.rhythm.step(t_ms);
                    self.add(n);
                }
            }
            COUNTER => {
                let delta = self.checkpoint.counter.advance(boot, v[0] as u64);
                let ahead = std::mem::take(&mut self.checkpoint.ahead);
                // Counts directly only as the sole source; otherwise only the
                // first reading fills the gap left while the app was not running.
                if self.source() == Source::Counter {
                    self.add(delta as u32);
                } else if !self.recovered
                    && (self.checkpoint.read_day.is_empty() || self.checkpoint.read_day == self.checkpoint.day)
                {
                    // No more than 3.5 steps a second since the last reading.
                    let since = if t_ms > self.checkpoint.t_ms { t_ms - self.checkpoint.t_ms } else { t_ms };
                    let most = since as u64 * 7 / 2000;
                    let missed = delta.saturating_sub(ahead).min(most);
                    // A handful of counts with no motion data is likely noise.
                    if missed >= 10 {
                        self.add(missed as u32);
                    }
                }
                self.recovered = true;
                self.checkpoint.ahead = 0;
                self.checkpoint.t_ms = t_ms;
                self.checkpoint.read_day = self.checkpoint.day.clone();
            }
            _ => {}
        }
    }

    /// Latest movement figures; step candidates are cleared by reading.
    pub fn motion(&mut self) -> crate::vehicle::Motion {
        let at = self.accel.back().map_or(0, |a| a.0);
        let recent: Vec<f64> = self.accel.iter().filter(|a| at - a.0 <= WINDOW_MS).map(|a| a.1).collect();
        let n = recent.len().max(1) as f64;
        let mean = recent.iter().sum::<f64>() / n;
        let shake = (recent.iter().map(|a| (a - mean).powi(2)).sum::<f64>() / n).sqrt();
        let turn = self.gyro.back().map_or(0.0, |g| g.1);
        crate::vehicle::Motion { shake, turn, steps: std::mem::take(&mut self.seen) }
    }

    fn add(&mut self, n: u32) {
        self.seen += n;
        if !self.riding && !self.held {
            self.pending += n;
            self.checkpoint.ahead += n as u64;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const ALL: u32 = DETECTOR | COUNTER | ACCEL | GYRO;

    fn new(mask: u32) -> Fusion {
        let mut f = Fusion::default();
        f.start(mask, None, "d");
        f
    }

    /// 20 s of motion: step rate, acceleration swing and rotation rate.
    fn motion(mask: u32, hz: f64, amp: f64, gyro: f32) -> u32 {
        let (mut f, mut beat) = (new(mask), 0);
        for t in (20..20_000).step_by(20) {
            let phase = t as f64 / 1000.0 * hz;
            f.feed(ACCEL, t, [0.0, 0.0, (9.8 + amp * (phase * TAU).sin()) as f32], 1);
            f.feed(GYRO, t, [gyro, 0.0, 0.0], 1);
            if phase as i64 > beat {
                beat = phase as i64;
                f.feed(DETECTOR, t, [1.0, 0.0, 0.0], 1);
            }
        }
        f.pending
    }

    #[test]
    fn walking_and_running_count() {
        for (hz, amp) in [(1.2, 2.0), (1.8, 3.0), (2.4, 4.5), (3.0, 9.0)] {
            for mask in [ALL, ACCEL | GYRO, ACCEL] {
                let n = motion(mask, hz, amp, 1.5) as f64;
                assert!((n - 20.0 * hz).abs() <= 3.0, "{hz} Hz mask {mask}: {n}");
            }
        }
    }

    #[test]
    fn shaking_sitting_and_vibration_are_rejected() {
        assert_eq!(motion(ALL, 3.0, 8.0, 9.0), 0); // shaken with rotation
        assert_eq!(motion(ALL, 2.5, 20.0, 8.0), 0); // violent shake
        assert_eq!(motion(ALL, 1.5, 0.3, 3.0), 0); // handled while sitting
        assert_eq!(motion(ALL, 12.0, 2.0, 0.2), 0); // engine vibration
    }

    /// Side-to-side shake: magnitude never drops below gravity.
    #[test]
    fn sideways_shake_is_rejected() {
        for amp in [5.0_f64, 8.0, 12.0] {
            let mut f = new(ALL);
            for t in (20..20_000).step_by(20) {
                let a = amp * (t as f64 / 1000.0 * 1.5 * TAU).sin();
                f.feed(ACCEL, t, [a as f32, 0.0, 9.8], 1);
                if t % 340 == 0 {
                    f.feed(DETECTOR, t, [1.0, 0.0, 0.0], 1);
                }
            }
            assert_eq!(f.pending, 0, "amp {amp}");
        }
    }

    #[test]
    fn hard_running_with_arm_swing_counts() {
        assert!(motion(ALL, 3.0, 17.0, 6.0) >= 55);
    }

    #[test]
    fn gap_while_in_background_is_recovered_once() {
        let mut f = new(DETECTOR | COUNTER | ACCEL);
        f.feed(ACCEL, 1000, [0.0, 0.0, 9.8], 1);
        count(&mut f, 1000, 100.0, 1);
        f.feed(ACCEL, 61_000, [0.0, 0.0, 9.8], 1); // no events for a minute
        count(&mut f, 61_001, 180.0, 1);
        count(&mut f, 61_002, 181.0, 1);
        assert_eq!(f.pending, 80);
    }

    #[test]
    fn implausible_recovery_is_capped() {
        let mut f = new(COUNTER | DETECTOR);
        count(&mut f, 1000, 100.0, 1);
        let mut g = Fusion::default();
        g.start(DETECTOR | COUNTER, Some(f.checkpoint), "d");
        count(&mut g, 11_000, 5000.0, 1);
        assert_eq!(g.pending, 35); // 10 s at 3.5 steps/s
    }

    #[test]
    fn double_detector_event_keeps_the_rhythm() {
        let mut f = new(DETECTOR);
        for i in 1..=20 {
            f.feed(DETECTOR, i * 500, [1.0, 0.0, 0.0], 1);
            f.feed(DETECTOR, i * 500 + 30, [1.0, 0.0, 0.0], 1);
        }
        assert_eq!(f.pending, 20);
    }

    #[test]
    fn hard_shake_without_rotation_is_rejected() {
        assert_eq!(motion(ALL, 2.5, 7.0, 0.1), 0);
        assert!(motion(ALL, 2.4, 6.0, 0.6) >= 45); // fast walk still counts
    }

    #[test]
    fn silent_detector_falls_back_to_accelerometer() {
        let mut f = new(ALL);
        for t in (20..30_000).step_by(20) {
            let z = 9.8 + 3.0 * (t as f64 / 1000.0 * 1.8 * TAU).sin();
            f.feed(ACCEL, t, [0.0, 0.0, z as f32], 1);
            f.feed(GYRO, t, [1.0, 0.0, 0.0], 1);
        }
        assert_eq!(f.source(), Source::Accelerometer);
        assert!((f.pending as i64 - 54).abs() <= 3, "{}", f.pending);
    }

    #[test]
    fn midnight_keeps_days_apart() {
        let mut f = new(COUNTER);
        count(&mut f, 1000, 100.0, 1);
        count(&mut f, 20_000, 130.0, 1);
        f.set_day("e");
        count(&mut f, 30_000, 135.0, 1);
        assert_eq!(f.take_closed(), Some(("d".into(), 30)));
        assert_eq!(f.pending, 5);
    }

    #[test]
    fn irregular_events_are_rejected() {
        let mut f = new(DETECTOR);
        let mut t = 0;
        for gap in [300, 900, 420, 1100, 340].iter().cycle().take(40) {
            t += gap;
            f.feed(DETECTOR, t, [1.0, 0.0, 0.0], 1);
            f.feed(DETECTOR, t, [1.0, 0.0, 0.0], 1); // duplicate
        }
        assert_eq!(f.pending, 0);
    }

    #[test]
    fn missing_sensors_fall_back() {
        assert_eq!(new(ALL).source(), Source::Detector);
        assert_eq!(new(ACCEL | COUNTER).source(), Source::Accelerometer);
        assert_eq!(new(COUNTER).source(), Source::Counter);
        assert_eq!(new(0).source(), Source::None);
    }

    fn count(f: &mut Fusion, t: i64, value: f32, boot: u64) {
        f.feed(COUNTER, t, [value, 0.0, 0.0], boot);
    }

    #[test]
    fn counter_never_adds_on_top_of_detector() {
        let mut f = new(DETECTOR | COUNTER);
        count(&mut f, 1, 100.0, 1);
        for i in 1..=10 {
            f.feed(DETECTOR, i * 500, [1.0, 0.0, 0.0], 1);
        }
        count(&mut f, 6000, 110.0, 1);
        assert_eq!(f.pending, 10);
    }

    #[test]
    fn recovery_reboot_and_new_day() {
        let mut f = new(COUNTER);
        count(&mut f, 1000, 500.0, 1);
        assert_eq!(f.pending, 0); // baseline
        count(&mut f, 20_000, 520.0, 1);
        count(&mut f, 20_001, 520.0, 1);
        assert_eq!(f.pending, 20);
        let saved = f.checkpoint.clone();
        for (day, boot, value, expected) in [("d", 1, 560.0, 40), ("d", 2, 15.0, 15), ("e", 1, 900.0, 0)] {
            let mut g = Fusion::default();
            g.start(DETECTOR | COUNTER, Some(saved.clone()), day);
            count(&mut g, 60_000, value, boot);
            assert_eq!(g.pending, expected);
        }
    }

    #[test]
    fn riding_adds_nothing() {
        let mut f = new(COUNTER);
        f.riding = true;
        count(&mut f, 1, 10.0, 1);
        count(&mut f, 2, 90.0, 1);
        assert_eq!(f.pending, 0);
    }
}
