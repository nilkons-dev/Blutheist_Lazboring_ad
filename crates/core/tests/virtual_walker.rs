//! A virtual walker carrying the app. The sensors are modelled, so this checks the counting
//! logic only: not Android, the real chip, or what the phone does with the screen off.

use lazboring_core::{engine::Engine, fusion::*, journal, State};
use std::f64::consts::TAU;

const DAY: &str = "2026-12-27";
const ALL: u32 = DETECTOR | COUNTER | ACCEL | GYRO;

struct Phone {
    f: Fusion,
    eng: Engine,
    t: i64,
    /// The step chip: it counts whether or not the app is alive.
    chip: u64,
    reported: u64,
    answered: bool,
}

impl Phone {
    fn new(answers_at_once: bool) -> Self {
        let mut eng = Engine::new(State::default());
        eng.s.act.date = DAY.into();
        let mut f = Fusion::default();
        f.start(ALL, None, DAY);
        let mut p = Phone { f, eng, t: 1_000, chip: 5_000, reported: 0, answered: false };
        if answers_at_once {
            p.read_counter();
        }
        p
    }

    fn read_counter(&mut self) {
        if !self.answered || self.chip != self.reported {
            self.f.feed(COUNTER, self.t, [self.chip as f32, 0.0, 0.0], 1);
            self.reported = self.chip;
            self.answered = true;
        }
    }

    /// The once-a-second timer: collect steps and save the checkpoint with them.
    fn tick(&mut self) {
        self.eng.s.act.steps += self.f.take();
        self.eng.s.step_checkpoint = Some(self.f.checkpoint.clone());
    }

    /// `seconds` of movement at `hz` steps a second. `awake` is false when nothing reaches the
    /// app. A shake moves and turns the phone hard and the chip does not count it.
    fn go(&mut self, seconds: i64, hz: f64, awake: bool, shake: bool) -> u64 {
        let (start, mut beats) = (self.t, 0);
        while self.t < start + seconds * 1000 {
            self.t += 20;
            let phase = (self.t - start) as f64 / 1000.0 * hz;
            let stepped = phase as u64 > beats;
            if stepped {
                beats = phase as u64;
                if !shake {
                    self.chip += 1;
                }
            }
            if !awake {
                continue;
            }
            let (amp, turn) = match (hz > 0.0, shake) {
                (false, _) => (0.0, 0.0),
                (true, false) => (3.0, 1.5),
                (true, true) => (12.0, 9.0),
            };
            self.f.feed(ACCEL, self.t, [0.0, 0.0, (9.8 + amp * (phase * TAU).sin()) as f32], 1);
            self.f.feed(GYRO, self.t, [turn, 0.0, 0.0], 1);
            if stepped {
                self.f.feed(DETECTOR, self.t, [1.0, 0.0, 0.0], 1);
            }
            if (self.t - start) % 2000 == 0 {
                self.read_counter();
            }
            if (self.t - start) % 1000 == 0 {
                self.tick();
            }
        }
        if awake {
            self.read_counter();
            self.tick();
        }
        beats
    }

    fn rest(&mut self) {
        self.go(10, 0.0, true, false);
    }

    /// The process dies, the walker goes on, the app is opened again.
    fn killed_while_walking(&mut self, seconds: i64, hz: f64) -> u64 {
        let left = self.f.snapshot();
        let steps = self.go(seconds, hz, false, false);
        journal::apply(&mut self.eng, left);
        let mut f = Fusion::default();
        f.start(ALL, self.eng.s.step_checkpoint.clone(), DAY);
        self.f = f;
        self.answered = false;
        self.read_counter();
        self.tick();
        steps
    }

    fn check(&self, name: &str, walked: u64) {
        self.check_within(name, walked, 0);
    }

    /// `short` is the known loss at the edge of the motion filter. Never more steps than walked.
    fn check_within(&self, name: &str, walked: u64, short: u64) {
        let counted = self.eng.s.act.steps as u64;
        println!("{name}: walked {walked}, counted {counted}");
        assert!(counted <= walked && walked - counted <= short, "{name}");
    }
}

#[test]
fn walks_of_different_speeds() {
    for (name, hz) in [("slow indoor", 1.2), ("walk", 1.8), ("run", 2.8)] {
        let mut p = Phone::new(true);
        let n = p.go(100, hz, true, false);
        p.rest();
        p.check(name, n);
    }
}

#[test]
fn counter_that_answers_late() {
    let mut p = Phone::new(false);
    let n = p.go(60, 1.8, true, false);
    // The filter has not seen enough movement to judge the very first steps.
    p.check_within("late first reading", n, 3);
}

#[test]
fn a_whole_day_with_screen_off_app_killed_and_shaking() {
    let mut p = Phone::new(true);
    let mut walked = p.go(120, 1.8, true, false);
    p.check("start of day", walked);
    walked += p.go(1800, 1.7, false, false);
    p.go(2, 0.0, true, false);
    p.check("30 min with nothing delivered", walked);
    walked += p.killed_while_walking(600, 1.6);
    p.check("app killed for 10 min", walked);
    p.go(60, 3.0, true, true);
    p.check("60 s of hard shaking", walked);
    walked += p.go(90, 1.5, true, false);
    // Walking at once after a shake: the first reading still looks like shaking.
    p.check_within("walking again", walked, 3);
}

#[test]
fn paused_steps_are_left_out() {
    let mut p = Phone::new(true);
    let mut walked = p.go(60, 1.8, true, false);
    p.rest();
    p.f.checkpoint.paused = true;
    p.go(60, 1.8, true, false);
    p.rest();
    p.f.checkpoint.paused = false;
    walked += p.go(60, 1.8, true, false);
    p.check("pause and resume", walked);
}
