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
    /// Grows each time steps are collected, so a journal is applied only once.
    #[serde(default)]
    pub seq: u64,
    /// Paused by the user from the notification; steps meanwhile are never counted.
    #[serde(default)]
    pub paused: bool,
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
    last_detect: i64,
    pub checkpoint: Checkpoint,
    pub pending: u32,
    /// Steps of a day that ended before they were collected.
    closed: Option<(String, u32)>,
    /// Accelerometer steps seen while the step detector stayed silent.
    shadow: u32,
    detector_dead: bool,
    /// Steps the other sensors saw since the hardware counter last moved.
    quiet: u32,
    counter_dead: bool,
    /// Events received per sensor: detector, counter, accelerometer, gyroscope.
    events: [u32; 4],
    /// What this phone's accelerometer reads when still (0 until measured).
    rest: f64,
    rest_block: Vec<f64>,
    /// Wall clock ms of the last event per sensor, set by `note`.
    seen_at: [i64; 4],
    counted: u32,
    /// Counted steps already taken by the app.
    handed: u32,
    /// Steps taken while the app was not running, added at the next start.
    recovered_steps: u32,
    /// Detector steps that the counter's first reading already contained.
    before_first: u32,
    largest_jump: u64,
    rejected: u32,
    counter_value: u64,
    /// Where this session's steps came from or went, for the diagnostics report.
    raw: u64,
    stand_in: u32,
    shake_dropped: u64,
    /// Wall clock of the last journal snapshot.
    journal_at: i64,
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
        // A pause outlives midnight and restarts.
        let paused = saved.as_ref().is_some_and(|c| c.paused);
        self.checkpoint = saved.filter(|c| c.day == day).unwrap_or_default();
        self.checkpoint.paused = paused;
        self.checkpoint.day = day.into();
    }

    /// Set the sensors once the platform reports which ones started.
    pub fn set_mask(&mut self, mask: u32) {
        self.mask = mask;
    }

    pub fn source(&self) -> Source {
        // The hardware counter is the most accurate source, so it comes first.
        if self.mask & COUNTER != 0 && !self.counter_dead { Source::Counter }
        else if self.mask & DETECTOR != 0 && !self.detector_dead { Source::Detector }
        else if self.mask & ACCEL != 0 { Source::Accelerometer }
        else { Source::None }
    }

    /// One line for the screen, to show which part of the chain is silent.
    pub fn diagnostics(&self) -> String {
        let [d, c, a, g] = self.events;
        format!("Using: {}. Events: counter {c}, detector {d}, accel {a}, gyro {g}", self.algorithm())
    }

    fn algorithm(&self) -> &'static str {
        match self.source() {
            Source::Counter => "hardware step counter",
            Source::Detector => "step detector + motion filter",
            Source::Accelerometer if self.mask & GYRO != 0 => "accelerometer + gyroscope",
            Source::Accelerometer => "accelerometer only (lower accuracy)",
            Source::None => "none",
        }
    }

    /// Full session report; `now_ms` is the same clock as `note`.
    pub fn report(&self, now_ms: i64) -> String {
        let mut out = String::new();
        for (name, bit, i) in [("Step counter", COUNTER, 1), ("Step detector", DETECTOR, 0), ("Accelerometer", ACCEL, 2), ("Gyroscope", GYRO, 3)] {
            let registered = if self.mask & bit != 0 { "registered" } else { "not registered" };
            let last = if self.seen_at[i] == 0 { "never".to_string() } else { format!("{} s ago", (now_ms - self.seen_at[i]).max(0) / 1000) };
            out += &format!("{name}: {registered}, {} events, last {last}\n", self.events[i]);
        }
        let fallback = self.counter_dead || self.detector_dead;
        out += &format!("Algorithm: {}\n", self.algorithm());
        out += &format!("Fallback active: {}{}{}\n", if fallback { "yes" } else { "no" },
            if self.counter_dead { " (counter silent)" } else { "" },
            if self.detector_dead { " (detector silent)" } else { "" });
        out += &format!("Hardware counter value: {}\n", self.counter_value);
        out += &format!("Steps this session: {}, events rejected by motion filter: {}\n", self.counted, self.rejected);
        out += &format!("Counter rise this session: {}, dropped as shaking: {}, added by other sensors: {}\n", self.raw, self.shake_dropped, self.stand_in);
        out += &format!("Counted before the first counter reading: {}\n", self.before_first);
        out += &format!("Recovered after a restart: {}\n", self.recovered_steps);
        out += &format!("Taken by the app: {}, not yet taken: {}, largest single counter jump: {}\n", self.handed, self.pending, self.largest_jump);
        out += &format!("Still-phone gravity: {:.2} m/s2 ({})\n", self.gravity(), if self.rest > 0.0 { "measured" } else { "default" });
        out
    }

    /// A step seen by a sensor other than the counter while the counter leads.
    fn watch_counter(&mut self, n: u32) {
        self.quiet += n;
        // Vehicle detection needs live steps; counter readings arrive in batches.
        self.seen += n;
        // 40 clear steps and no counter movement: the counter is not working.
        if n > 0 && self.quiet >= 40 {
            self.counter_dead = true;
            self.stand_in += self.quiet;
            self.add(self.quiet);
            self.quiet = 0;
        }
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
        let c = self.closed.take();
        if c.is_some() {
            self.checkpoint.seq += 1;
        }
        c
    }

    /// Collect the steps waiting to be added.
    /// Steps counted since counting started, and how many of them were recovered.
    pub fn totals(&self) -> (u32, u32) {
        (self.counted, self.recovered_steps)
    }

    pub fn take(&mut self) -> u32 {
        self.handed += self.pending;
        if self.pending > 0 {
            self.checkpoint.seq += 1;
        }
        std::mem::take(&mut self.pending)
    }

    /// Uncollected steps to write to disk, at most once in 5 s. They pile up
    /// only while the screen timer is not running.
    pub fn journal(&mut self, wall_ms: i64) -> Option<crate::journal::Journal> {
        if (self.pending == 0 && self.closed.is_none()) || wall_ms - self.journal_at < 5_000 {
            return None;
        }
        self.journal_at = wall_ms;
        Some(self.snapshot())
    }

    pub fn snapshot(&self) -> crate::journal::Journal {
        crate::journal::Journal { checkpoint: self.checkpoint.clone(), pending: self.pending, closed: self.closed.clone() }
    }

    fn gravity(&self) -> f64 {
        if self.rest > 0.0 { self.rest } else { 9.8 }
    }

    /// Per-phone calibration: a quiet second shows what "still" reads here.
    fn calibrate(&mut self, magnitude: f64) {
        self.rest_block.push(magnitude);
        if self.rest_block.len() < 50 {
            return;
        }
        let mean = self.rest_block.iter().sum::<f64>() / 50.0;
        let var = self.rest_block.iter().map(|a| (a - mean).powi(2)).sum::<f64>() / 50.0;
        if var < 0.15 * 0.15 && (8.8..=11.0).contains(&mean) {
            self.rest = mean;
        }
        self.rest_block.clear();
    }

    /// Remember when a sensor last delivered, by the wall clock.
    pub fn note(&mut self, kind: u32, wall_ms: i64) {
        self.seen_at[(kind.trailing_zeros() as usize).min(3)] = wall_ms;
    }

    /// Clear hand-shaking in the two seconds up to `at`; `None` without data.
    /// Only strong signs, so that gentle walking is never thrown away.
    fn shaking(&self, at: i64) -> Option<bool> {
        let inside = |t: i64| t <= at && at - t <= WINDOW_MS;
        let a: Vec<(i64, f64)> = self.accel.iter().copied().filter(|a| inside(a.0)).collect();
        if a.len() < 10 {
            return None;
        }
        let n = a.len() as f64;
        let mean = a.iter().map(|a| a.1).sum::<f64>() / n;
        let std = (a.iter().map(|a| (a.1 - mean).powi(2)).sum::<f64>() / n).sqrt();
        let lifts = a.iter().filter(|a| a.1 < self.gravity() - 0.5).count() as f64 / n;
        let turns: Vec<f64> = self.gyro.iter().filter(|g| inside(g.0)).map(|g| g.1 * g.1).collect();
        let spin = (turns.iter().sum::<f64>() / turns.len().max(1) as f64).sqrt();
        let crossings = a.windows(2)
            .filter(|w| (w[0].1 - mean) * (w[1].1 - mean) < 0.0 && (w[0].1 - w[1].1).abs() > 0.3)
            .count() as f64;
        let hz = crossings / 2.0 / ((a[a.len() - 1].0 - a[0].0).max(1) as f64 / 1000.0);
        Some(spin > 7.0 || (std > 0.7 && lifts < 0.08) || (std > 2.0 && hz > 4.5))
    }

    /// Was the phone being shaken for most of the last few seconds?
    fn mostly_shaking(&self, t: i64) -> bool {
        let seen: Vec<bool> = (0..4).filter_map(|i| self.shaking(t - i * WINDOW_MS)).collect();
        seen.iter().filter(|s| **s).count() * 2 > seen.len()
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
        if (accel.iter().filter(|a| a.1 < self.gravity() - 0.5).count() as f64) < n * 0.08 {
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
        let strength = fade(std, 11.0, 16.0) * fade(-std, -0.7, -0.3);
        strength * fade(gyro, 6.0, 9.0) * fade(crossings / secs / 2.0, 6.0, 10.0)
    }

    /// Feed one sensor event; `kind` is one of the constants above.
    pub fn feed(&mut self, kind: u32, t_ms: i64, v: [f32; 3], boot: u64) {
        let slot = (kind.trailing_zeros() as usize).min(3);
        if t_ms <= self.last_t[slot] {
            return; // duplicate or out of order
        }
        self.last_t[slot] = t_ms;
        self.events[slot] = self.events[slot].saturating_add(1);
        let [x, y, z] = v.map(f64::from);
        let magnitude = (x * x + y * y + z * z).sqrt();
        match kind {
            GYRO => push(&mut self.gyro, t_ms, magnitude),
            ACCEL => {
                push(&mut self.accel, t_ms, magnitude);
                self.calibrate(magnitude);
                let source = self.source();
                if source != Source::None {
                    let n = self.peaks.feed(t_ms, x, y, z);
                    if n > 0 && self.confidence(t_ms) < 0.5 {
                        self.peaks.reset();
                        self.shadow = 0;
                        self.rejected += 1;
                    } else if source == Source::Accelerometer {
                        self.add(n);
                    } else if source == Source::Counter && self.mask & DETECTOR == 0 {
                        self.watch_counter(n);
                    } else if source == Source::Counter && self.detector_dead {
                        self.watch_counter(n);
                    } else {
                        // 30 clear steps and not one detector event: stop trusting it.
                        self.shadow += n;
                        if self.shadow >= 30 {
                            self.detector_dead = true;
                            let n = std::mem::take(&mut self.shadow);
                            // A leading counter already has these steps.
                            if source == Source::Counter { self.watch_counter(n) } else { self.add(n) }
                        }
                    }
                }
            }
            DETECTOR if matches!(self.source(), Source::Detector | Source::Counter) => {
                if t_ms - self.last_detect < 200 {
                    return; // the same step reported twice
                }
                self.last_detect = t_ms;
                self.shadow = 0;
                if self.confidence(t_ms) < 0.5 {
                    self.rejected += 1;
                    self.rhythm = Rhythm::default();
                } else {
                    let n = self.rhythm.step(t_ms);
                    if self.source() == Source::Counter {
                        self.watch_counter(n);
                    } else {
                        self.add(n);
                    }
                }
            }
            COUNTER => {
                self.counter_value = v[0] as u64;
                // After a reboot the counter and the uptime both start again.
                let rebooted = self.checkpoint.counter.boot().is_some_and(|b| b != boot);
                let first_ever = self.checkpoint.counter.boot().is_none();
                let delta = self.checkpoint.counter.advance(boot, v[0] as u64);
                let ahead = if rebooted { 0 } else { self.checkpoint.ahead };
                // A lagging counter may cover only part of `ahead`: keep the rest.
                // Capped, so a counter that restarts late is not muted for long.
                let rest = if delta == 0 { 0 } else { ahead.saturating_sub(delta).min(60) };
                // `ahead` holds what a stand-in source already added: never count twice.
                let fresh = delta.saturating_sub(ahead);
                let c = &self.checkpoint;
                let since = if !rebooted && t_ms > c.t_ms { t_ms - c.t_ms } else { t_ms };
                let same_day = c.read_day.is_empty() || c.read_day == c.day;
                if delta > 0 {
                    self.quiet = 0;
                    self.counter_dead = false;
                }
                if self.recovered {
                    self.raw += delta;
                    self.largest_jump = self.largest_jump.max(delta);
                    // Live readings count in full; a long gap across midnight does not.
                    if self.mostly_shaking(t_ms) {
                        self.shake_dropped += fresh;
                    } else if same_day || since <= 60_000 {
                        self.add(fresh as u32);
                    }
                } else if first_ever {
                    // The first value is only a baseline. Steps the detector saw before it
                    // arrived are inside that value, so no later reading will bring them.
                    self.before_first = std::mem::take(&mut self.quiet);
                    self.add(self.before_first);
                } else if same_day {
                    // First reading after a restart: at most 3.5 steps a second,
                    // and a handful with no other evidence is likely noise.
                    let missed = fresh.min(since as u64 * 7 / 2000);
                    if missed >= 10 {
                        self.add(missed as u32);
                        self.recovered_steps += missed as u32;
                    }
                }
                self.recovered = true;
                self.checkpoint.ahead = rest;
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
        if self.source() != Source::Counter || self.mask & (DETECTOR | ACCEL) == 0 {
            self.seen += n;
        }
        if !self.riding && !self.held && !self.checkpoint.paused {
            self.counted += n;
            self.pending += n;
            self.checkpoint.ahead += n as u64;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// A phone without a hardware counter: the motion filters decide.
    const ALL: u32 = DETECTOR | ACCEL | GYRO;

    #[test]
    fn steps_before_a_late_first_counter_reading_are_counted_once() {
        let detect = |f: &mut Fusion, from: i64| {
            for i in 0..12 {
                f.feed(DETECTOR, from + i * 500, [1.0, 0.0, 0.0], 1);
            }
        };
        // The counter says nothing until the walk is under way: its first value includes it.
        let mut late = new(DETECTOR | COUNTER);
        detect(&mut late, 1000);
        late.feed(COUNTER, 7000, [1012.0, 0.0, 0.0], 1);
        late.feed(COUNTER, 9000, [1017.0, 0.0, 0.0], 1);
        assert_eq!(late.pending, 17);
        // A counter that answers at once must not get anything extra.
        let mut early = new(DETECTOR | COUNTER);
        early.feed(COUNTER, 100, [1000.0, 0.0, 0.0], 1);
        detect(&mut early, 1000);
        early.feed(COUNTER, 7000, [1012.0, 0.0, 0.0], 1);
        assert_eq!(early.pending, 12);
    }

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
        assert_eq!(f.pending, 81);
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
        assert_eq!(new(ALL | COUNTER).source(), Source::Counter);
        assert_eq!(new(ALL).source(), Source::Detector);
        assert_eq!(new(ACCEL).source(), Source::Accelerometer);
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
    fn counter_counts_even_when_motion_filters_reject() {
        let mut f = new(ALL | COUNTER);
        for i in 0..=100 {
            let t = 1000 + i * 600;
            f.feed(ACCEL, t, [0.0, 0.0, 9.8], 1); // phone reads as perfectly still
            count(&mut f, t + 1, 500.0 + i as f32, 1);
        }
        assert_eq!(f.pending, 100);
    }

    #[test]
    fn silent_counter_falls_back_without_double_counting() {
        let mut f = new(DETECTOR | COUNTER);
        count(&mut f, 1, 100.0, 1);
        for i in 1..=60 {
            f.feed(DETECTOR, i * 500, [1.0, 0.0, 0.0], 1);
        }
        assert_eq!(f.pending, 60);
        count(&mut f, 31_000, 160.0, 1); // the counter wakes up with the same 60
        assert_eq!(f.pending, 60);
        assert_eq!(f.source(), Source::Counter);
    }

    #[test]
    fn gentle_walking_counts() {
        let n = motion(ALL, 1.5, 0.8, 0.8);
        assert!(n >= 25, "gentle {n}");
    }

    #[test]
    fn silent_counter_and_detector_fall_back_to_accelerometer() {
        let mut f = new(ALL | COUNTER);
        for t in (20..60_000).step_by(20) {
            let z = 9.8 + 3.0 * (t as f64 / 1000.0 * 1.8 * TAU).sin();
            f.feed(ACCEL, t, [0.0, 0.0, z as f32], 1);
        }
        assert!(f.pending >= 100, "accel only {}", f.pending);
    }

    #[test]
    fn sprinting_counts_without_hardware_sensors() {
        let n = motion(ACCEL | GYRO, 3.8, 8.0, 2.0);
        assert!(n >= 65, "sprint {n}");
    }

    #[test]
    fn biased_accelerometer_still_counts() {
        // Reads 10.7 at rest: a light stride never drops below 9.3.
        let mut f = new(ACCEL);
        for t in (20..40_000).step_by(20) {
            let still = t < 4000;
            let z = 10.7 + if still { 0.0 } else { 1.3 * (t as f64 / 1000.0 * 1.8 * TAU).sin() };
            f.feed(ACCEL, t, [0.0, 0.0, z as f32], 1);
        }
        assert!(f.pending >= 55, "biased {}", f.pending);
    }

    /// Ten seconds of motion with the hardware counter rising twice a second.
    fn counted_with(amp: f64, hz: f64, spin: f32, sideways: bool) -> u32 {
        let mut f = new(ALL | COUNTER);
        count(&mut f, 1, 100.0, 1);
        for t in (20..=10_000).step_by(20) {
            let a = amp * (t as f64 / 1000.0 * hz * TAU).sin();
            let v = if sideways { [a as f32, 0.0, 9.8] } else { [0.0, 0.0, (9.8 + a) as f32] };
            f.feed(ACCEL, t, v, 1);
            f.feed(GYRO, t, [spin, 0.0, 0.0], 1);
            if t % 500 == 0 {
                count(&mut f, t + 1, 100.0 + (t / 500) as f32, 1);
            }
        }
        f.pending
    }

    #[test]
    fn counter_ignores_clear_shaking_but_not_walking() {
        assert!(counted_with(8.0, 3.0, 9.0, false) <= 2);
        assert!(counted_with(8.0, 1.5, 2.0, true) <= 4);
        assert_eq!(counted_with(0.8, 1.5, 0.8, false), 20);
        assert_eq!(counted_with(2.5, 1.8, 2.0, false), 20);
        assert_eq!(counted_with(9.0, 2.8, 5.0, false), 20);
    }

    #[test]
    fn silent_detector_never_adds_on_top_of_counter() {
        let mut f = new(ALL | COUNTER);
        count(&mut f, 1, 100.0, 1);
        for t in (20..60_000).step_by(20) {
            let z = 9.8 + 3.0 * (t as f64 / 1000.0 * 1.8 * TAU).sin();
            f.feed(ACCEL, t, [0.0, 0.0, z as f32], 1);
            if t % 5000 == 0 {
                count(&mut f, t + 1, 100.0 + (t as f32 * 0.0018).floor(), 1);
            }
        }
        count(&mut f, 60_001, 208.0, 1);
        assert_eq!(f.pending, 108);
    }

    #[test]
    fn lagging_counter_does_not_repeat_stand_in_steps() {
        let mut f = new(DETECTOR | COUNTER);
        count(&mut f, 1, 100.0, 1);
        for i in 1..=60 {
            f.feed(DETECTOR, i * 500, [1.0, 0.0, 0.0], 1);
        }
        count(&mut f, 31_000, 130.0, 1); // the counter catches up in two parts
        count(&mut f, 32_000, 160.0, 1);
        assert_eq!(f.pending, 60);
    }

    #[test]
    fn paused_steps_are_never_counted_even_after_a_restart() {
        let mut f = new(COUNTER);
        count(&mut f, 1, 100.0, 1);
        count(&mut f, 20_000, 120.0, 1);
        f.checkpoint.paused = true;
        count(&mut f, 40_000, 150.0, 1);
        assert_eq!(f.pending, 20);
        let mut g = Fusion::default();
        g.start(COUNTER, Some(f.checkpoint.clone()), "d");
        count(&mut g, 60_000, 190.0, 1);
        assert!(g.checkpoint.paused && g.pending == 0);
        g.checkpoint.paused = false;
        count(&mut g, 70_000, 195.0, 1);
        assert_eq!(g.pending, 5);
        let mut next = Fusion::default();
        next.start(COUNTER, Some(f.checkpoint), "e");
        assert!(next.checkpoint.paused);
    }

    /// The new uptime is larger than the old one, so it looks like a short gap.
    #[test]
    fn steps_since_a_reboot_are_capped_by_uptime_not_by_the_old_clock() {
        let mut f = new(COUNTER);
        count(&mut f, 3_600_000, 900.0, 1);
        f.checkpoint.ahead = 30; // added by a stand-in before the reboot
        let mut g = Fusion::default();
        g.start(COUNTER, Some(f.checkpoint), "d");
        count(&mut g, 3_610_000, 2000.0, 2);
        assert_eq!(g.pending, 2000);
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
