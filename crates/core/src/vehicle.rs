//! Decides when the user is riding in a vehicle. GPS speed is never enough on
//! its own below human limits. Thresholds are untested on real journeys.
use crate::sensors::haversine_m;

/// What the motion sensors currently say.
#[derive(Debug, Clone, Copy, Default)]
pub struct Motion {
    /// Spread of acceleration strength over two seconds (m/s²).
    pub shake: f64,
    /// Rotation rate (rad/s).
    pub turn: f64,
    /// Step candidates since the last update, counted or not.
    pub steps: u32,
}

#[derive(Debug, Default)]
pub struct Vehicle {
    pub active: bool,
    overridden: bool,
    fix: Option<(f64, f64, i64)>,
    speed: Option<(f64, i64)>,
    since: Option<i64>,
    stopped: Option<i64>,
    last_step: i64,
    walk: u32,
    gps_until: i64,
}

impl Vehicle {
    /// Speed comes from the distance between accurate fixes.
    pub fn on_fix(&mut self, lat: f64, lon: f64, accuracy_m: f64, now: i64) {
        if accuracy_m > 25.0 {
            return;
        }
        if let Some((a, b, t)) = self.fix {
            let secs = (now - t) as f64 / 1000.0;
            if secs < 3.0 {
                return;
            }
            let v = haversine_m(a, b, lat, lon) / secs;
            // Longer gaps and impossible jumps say nothing.
            if secs <= 15.0 && v < 60.0 {
                self.speed = Some((v, now));
            }
        }
        self.fix = Some((lat, lon, now));
    }

    /// The user says they are not in a vehicle.
    pub fn resume(&mut self) {
        self.active = false;
        self.overridden = true;
        self.since = None;
    }

    /// Call about once a second. Returns the new state when it changes.
    pub fn update(&mut self, now: i64, m: Motion) -> Option<bool> {
        let speed = self.speed.filter(|s| now - s.1 <= 10_000).map(|s| s.0);
        if m.steps > 0 {
            if now - self.last_step > 3000 {
                self.walk = 0;
            }
            self.walk += m.steps;
            self.last_step = now;
        }
        let quiet = now - self.last_step > 10_000;
        if self.overridden {
            // Stay out until the vehicle has clearly stopped.
            self.overridden = !speed.is_some_and(|v| v < 2.0);
            return None;
        }
        if !self.active {
            let riding = m.turn < 2.0
                && speed.is_some_and(|v| (v > 12.0 && m.shake < 4.0) || (v > 6.0 && m.shake < 2.5 && quiet));
            self.since = if riding { self.since.or(Some(now)) } else { None };
            if self.since.is_some_and(|t| now - t >= 30_000) {
                self.active = true;
                self.stopped = None;
                self.walk = 0;
                return Some(true);
            }
            return None;
        }
        self.stopped = if speed.is_some_and(|v| v < 2.0) { self.stopped.or(Some(now)) } else { None };
        let walking = now - self.last_step <= 3000
            && match speed {
                Some(v) => v < 3.0 && self.walk >= 10,
                None => self.walk >= 30,
            };
        // A traffic jam is not an exit: a stop must last three minutes.
        if walking || self.stopped.is_some_and(|t| now - t >= 180_000) {
            self.active = false;
            self.since = None;
            return Some(false);
        }
        None
    }

    /// GPS costs battery: ask for it only when the phone moves without steps.
    pub fn wants_gps(&mut self, now: i64, m: Motion) -> bool {
        if self.active || (now - self.last_step > 20_000 && m.shake > 0.15) {
            self.gps_until = now + 60_000;
        }
        now < self.gps_until
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run `secs` seconds at a speed (m/s) with the given motion.
    fn run(v: &mut Vehicle, from: i64, secs: i64, speed: f64, shake: f64, steps: u32) {
        for s in from..from + secs {
            // About 111 km per degree of latitude.
            v.on_fix(speed * s as f64 / 111_195.0, 0.0, 5.0, s * 1000);
            v.update(s * 1000, Motion { shake, turn: 0.3, steps });
        }
    }

    #[test]
    fn bus_car_and_motorcycle_are_detected() {
        for (speed, shake) in [(8.0, 0.6), (20.0, 0.3), (14.0, 2.8)] {
            let mut v = Vehicle::default();
            run(&mut v, 100, 60, speed, shake, 0);
            assert!(v.active, "{speed} {shake}");
        }
    }

    #[test]
    fn walking_and_running_are_never_vehicles() {
        for (speed, shake, steps) in [(1.4, 2.0, 2), (5.0, 6.0, 3), (7.0, 7.0, 3)] {
            let mut v = Vehicle::default();
            run(&mut v, 100, 120, speed, shake, steps);
            assert!(!v.active);
        }
    }

    #[test]
    fn jam_keeps_pause_and_walking_ends_it() {
        let mut v = Vehicle::default();
        run(&mut v, 100, 60, 10.0, 0.5, 0);
        run(&mut v, 160, 60, 0.0, 0.1, 0);
        assert!(v.active);
        run(&mut v, 220, 20, 0.0, 2.0, 2);
        assert!(!v.active);
    }

    #[test]
    fn manual_resume_holds_until_stopped() {
        let mut v = Vehicle::default();
        run(&mut v, 100, 60, 10.0, 0.5, 0);
        v.resume();
        run(&mut v, 160, 60, 10.0, 0.5, 0);
        assert!(!v.active);
    }

    #[test]
    fn gps_only_when_moving_without_steps() {
        let mut v = Vehicle::default();
        let still = Motion { shake: 0.02, ..Motion::default() };
        assert!(!v.wants_gps(100_000, still));
        assert!(v.wants_gps(100_000, Motion { shake: 0.5, ..still }));
        assert!(!v.wants_gps(200_000, still));
    }
}
