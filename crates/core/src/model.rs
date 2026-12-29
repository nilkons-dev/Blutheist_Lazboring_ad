//! Persistent data model. Every field has a default so older save files keep loading.

use serde::{Deserialize, Serialize};

pub const MILESTONES: [u32; 8] = [7, 30, 60, 90, 180, 365, 730, 1000];
// (main, deep, light) per accent, from the design prototype.
pub const ACCENTS: [&str; 5] = ["#f26b1d", "#e4570f", "#ffa23a", "#e9c9a0", "#ff8059"];
pub const ACCENT_DEEP: [&str; 5] = ["#d4560f", "#bf460a", "#e68a20", "#cfae84", "#e66a43"];
pub const ACCENT_LIGHT: [&str; 5] = ["#f4a672", "#ee8d5c", "#ffc37a", "#f4dfc2", "#ffaa8f"];
pub const ACCENT_NAMES: [&str; 5] = ["Ember", "Deep orange", "Amber", "Sand", "Coral"];
pub const CATEGORIES: [&str; 4] = ["Health", "Work", "Study", "Personal"];
pub const MOODS: [&str; 4] = ["Great", "Good", "Okay", "Low"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub n: String,
    pub d: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub n: String,
    pub t: String,
    pub c: String,
    pub d: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Challenge {
    pub n: String,
    pub d: u32,
    pub of: u32,
    #[serde(default)]
    pub ck: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reminder {
    pub t: String,
    pub n: String,
    pub on: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub m: String,
    pub x: String,
    pub d: String,
}

/// Today's movement totals. Reset automatically when the date changes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    pub date: String,
    pub steps: u32,
    pub bike: f64,
    pub floors: u32,
    pub hit: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Present only while step counting is on; used to recover after a restart.
    pub step_checkpoint: Option<crate::fusion::Checkpoint>,
    /// Challenge length in days; 0 means lifetime.
    pub plan: u32,
    pub strict: bool,
    pub name: String,
    pub streak: u32,
    pub best: u32,
    /// One score (0–100) per finished day; 0 = missed.
    pub log: Vec<u32>,
    /// Recent counting events for the diagnostics report.
    pub events: Vec<String>,
    pub rem: bool,
    pub hap: bool,
    pub sync: bool,
    pub acc: usize,
    pub rules: Vec<Rule>,
    pub targets: Vec<Target>,
    pub challenges: Vec<Challenge>,
    pub reminders: Vec<Reminder>,
    pub journal: Vec<JournalEntry>,
    pub onb: bool,
    pub demo: bool,
    /// Height in cm, used to estimate stride length.
    pub h: u32,
    /// Daily step goal.
    pub sg: u32,
    /// Default length (days) for new challenges.
    pub dl: u32,
    pub act: Activity,
    /// Steps of finished days as (ISO date, steps), newest last, at most 30. For the weekly chart.
    pub step_days: Vec<(String, u32)>,
    /// Steps of all finished days since this was first recorded (today is in `act`).
    pub total_steps: u64,
    /// Answers from the setup flow (0 / empty until it has been done).
    pub age: u32,
    /// 0 = stay fit, 1 = walk more, 2 = lose weight.
    pub goal_type: u32,
    /// Daily step goal rise in percent after a day it is reached (0 = off).
    pub goal_inc: u32,
    /// Step goal chosen in setup; the rise stops at twice this.
    pub goal_base: u32,
    /// ISO date of the last day that was processed.
    pub last: String,
    /// ISO date on which a day was last completed by hand (for the week strip on Home).
    #[serde(default)]
    pub done_on: String,
    /// Glasses of water drunk on `water_on` (0..=8).
    #[serde(default)]
    pub water: u32,
    #[serde(default)]
    pub water_on: String,
    /// ISO date the challenge started.
    pub start: String,
    /// Training module data (routines, sessions, body log).
    #[serde(default)]
    pub train: crate::workout::WorkoutState,
}

impl Default for State {
    fn default() -> Self {
        State {
            done_on: String::new(),
            water: 0,
            water_on: String::new(),
            step_days: Vec::new(),
            total_steps: 0,
            age: 0,
            goal_type: 0,
            goal_inc: 0,
            goal_base: 0,
            plan: 90,
            strict: true,
            name: "Champion".into(),
            streak: 65,
            best: 65,
            log: (0..65).map(|i| (78.0 + crate::engine::rnd(i) * 22.0).round() as u32).collect(),
            rem: true,
            hap: true,
            step_checkpoint: None,
            sync: true,
            acc: 0,
            rules: vec![
                Rule { n: "Workout 30 minutes".into(), d: true },
                Rule { n: "No sugar or junk food".into(), d: true },
                Rule { n: "Read 20 pages".into(), d: false },
                Rule { n: "Drink 3L water".into(), d: false },
                Rule { n: "Sleep before 11 PM".into(), d: false },
            ],
            targets: vec![
                tg("Morning workout", "06:00", "Health", true),
                tg("Read 20 pages", "07:30", "Study", true),
                tg("Drink 3L water", "All day", "Health", true),
                tg("Finish project proposal", "14:00", "Work", false),
                tg("Call family", "18:00", "Personal", false),
                tg("Journal", "21:30", "Personal", false),
            ],
            challenges: vec![
                ch("No Sugar", 21, 30),
                ch("Cold Showers", 12, 21),
                ch("Deep Work 4h", 38, 60),
                ch("Early Rise 5 AM", 9, 30),
            ],
            reminders: vec![
                Reminder { t: "06:00".into(), n: "Morning workout".into(), on: true },
                Reminder { t: "21:30".into(), n: "Journal".into(), on: true },
                Reminder { t: "22:00".into(), n: "Evening check-in".into(), on: true },
            ],
            journal: vec![JournalEntry {
                m: "Good".into(),
                x: "Skipped dessert at the party. Proud of that.".into(),
                d: "Day 65".into(),
            }],
            onb: false,
            demo: true,
            h: 170,
            sg: 10000,
            events: Vec::new(),
            dl: 30,
            act: Activity::default(),
            last: String::new(),
            start: "2026-10-05".into(),
            train: crate::workout::WorkoutState::default(),
        }
    }
}

fn tg(n: &str, t: &str, c: &str, d: bool) -> Target {
    Target { n: n.into(), t: t.into(), c: c.into(), d }
}

fn ch(n: &str, d: u32, of: u32) -> Challenge {
    Challenge { n: n.into(), d, of, ck: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_from_before_the_training_module_still_load() {
        let s: State = serde_json::from_str(r#"{"name":"Old","plan":30,"streak":4}"#).unwrap();
        assert_eq!((s.name.as_str(), s.plan, s.streak), ("Old", 30, 4));
        assert_eq!(s.train, crate::workout::WorkoutState::default());
    }

    #[test]
    fn training_data_survives_a_save_round_trip() {
        let mut s = State::default();
        s.train.goal_kg = Some(72.5);
        s.train.favs.push("push-up".into());
        let back: State = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.train, s.train);
    }
}
