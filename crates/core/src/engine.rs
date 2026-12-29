//! Challenge rules engine: streaks, strict mode, milestones, scores and activity.

use crate::clock::{Date, Now};
use crate::model::*;

/// Deterministic pseudo-random value in [0, 1) used for demo data and day scores.
pub fn rnd(i: u32) -> f64 {
    let x = ((i as f64) * 91.7 + 3.3).sin() * 10000.0;
    x - x.floor()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Week,
    Month,
    Days90,
}

impl Period {
    pub fn len(self) -> usize {
        match self {
            Period::Week => 7,
            Period::Month => 30,
            Period::Days90 => 90,
        }
    }
}

/// What happened when a day was closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayOutcome {
    /// Day finished; carries the finished day number.
    Completed(u32),
    /// The whole challenge (or a lifetime milestone) was reached.
    Won(u32),
    /// Strict mode: progress was wiped back to day 1.
    StrictReset,
    /// Flexible mode: the day was recorded as missed.
    Missed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MilestoneProgress {
    pub name: String,
    pub day: u32,
    pub to_go: u32,
    pub progress: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineItem {
    pub name: String,
    pub day: u32,
    pub done: bool,
}

#[derive(Clone, Debug)]
pub struct Engine {
    pub s: State,
}

impl Engine {
    pub fn new(s: State) -> Self {
        Engine { s }
    }

    // ---------- basic derived values ----------

    pub fn lifetime(&self) -> bool {
        self.s.plan == 0
    }

    /// Current day number (1-based).
    pub fn day(&self) -> u32 {
        self.s.log.len() as u32 + 1
    }

    pub fn rules_done(&self) -> usize {
        self.s.rules.iter().filter(|r| r.d).count()
    }

    /// Share of today's rules that are done (0–1).
    pub fn today_progress(&self) -> f64 {
        if self.s.rules.is_empty() {
            0.0
        } else {
            self.rules_done() as f64 / self.s.rules.len() as f64
        }
    }

    pub fn all_done(&self) -> bool {
        !self.s.rules.is_empty() && self.rules_done() == self.s.rules.len()
    }

    /// Target day count: the plan, or the next milestone for lifetime mode.
    pub fn plan_target(&self) -> u32 {
        if self.lifetime() {
            let d = self.day();
            MILESTONES.iter().copied().find(|&m| m >= d).unwrap_or_else(|| d.div_ceil(365) * 365)
        } else {
            self.s.plan
        }
    }

    pub fn days_to_go(&self) -> u32 {
        self.plan_target().saturating_sub(self.day())
    }

    pub fn plan_label(&self) -> String {
        if self.lifetime() { "Lifetime".into() } else { format!("{} days", self.s.plan) }
    }

    pub fn title(&self) -> String {
        if self.lifetime() { "Lifetime Discipline".into() } else { format!("{} Day Reset", self.s.plan) }
    }

    pub fn rank(&self) -> &'static str {
        let d = self.s.best.max(self.day() - 1);
        match d {
            365.. => "Legend",
            90.. => "Elite",
            30.. => "Disciplined",
            7.. => "Committed",
            _ => "Rookie",
        }
    }

    /// Overall challenge progress (0–1) including today's partial progress.
    pub fn progress(&self) -> f64 {
        (((self.day() - 1) as f64 + self.today_progress()) / self.plan_target() as f64).min(1.0)
    }

    /// Percentage of recorded days that were completed.
    pub fn completion(&self) -> u32 {
        let done = self.s.log.iter().filter(|&&v| v > 0).count() as f64;
        (done / (self.s.log.len().max(1) as f64) * 100.0).round() as u32
    }

    /// Percent of the plan finished, capped at 100 (home hero card).
    pub fn hero_percent(&self) -> u32 {
        ((self.s.log.len() as f64 / self.plan_target() as f64 * 100.0).round() as u32).min(100)
    }

    /// How many of the 30 hero ticks are lit.
    pub fn hero_ticks(&self) -> u32 {
        let ratio = (self.day() as f64 / self.plan_target() as f64).min(1.0);
        ((ratio * 30.0).round() as u32).max(1)
    }

    pub fn date_of_day(&self, n: u32) -> Date {
        let start = Date::parse_iso(&self.s.start).unwrap_or(Date::new(2026, 10, 5));
        start.add_days(n as i64 - 1)
    }

    /// Lifetime heat-map window offset (first day of the current 90-day page).
    pub fn heatmap_offset(&self) -> u32 {
        if self.lifetime() { (self.day() - 1) / 90 * 90 } else { 0 }
    }

    pub fn heatmap_len(&self) -> u32 {
        if self.lifetime() { 90 } else { self.s.plan }
    }

    // ---------- milestones ----------

    fn milestone_name(m: u32) -> Option<&'static str> {
        Some(match m {
            7 => "First week",
            30 => "One month",
            60 => "Two months",
            90 => "Quarter",
            180 => "Half year",
            365 => "One year",
            730 => "Two years",
            1000 => "1000 days",
            _ => return None,
        })
    }

    /// The next (up to two) milestones with their progress bars.
    pub fn next_milestones(&self) -> Vec<MilestoneProgress> {
        let d = self.day() - 1;
        let list: Vec<u32> = if self.lifetime() {
            MILESTONES.to_vec()
        } else {
            let mut v: Vec<u32> =
                [7, 30, 60, 90, 180, 365].into_iter().filter(|&m| m < self.s.plan).collect();
            v.push(self.s.plan);
            v
        };
        list.into_iter()
            .filter(|&m| m > d)
            .take(2)
            .map(|m| {
                let prev = std::iter::once(0).chain(MILESTONES).rfind(|&x| x < m).unwrap_or(0);
                let p = ((d as f64 - prev as f64) / (m - prev) as f64).max(0.0);
                MilestoneProgress {
                    name: Self::milestone_name(m).unwrap_or("Challenge complete").into(),
                    day: m,
                    to_go: m - d,
                    progress: p.min(1.0) as f32,
                }
            })
            .collect()
    }

    /// Milestone timeline shown on the challenge detail screen.
    pub fn timeline(&self) -> Vec<TimelineItem> {
        let done_days = self.day() - 1;
        let raw: Vec<(u32, &str)> = if self.lifetime() {
            vec![(7, "First week"), (30, "One month"), (90, "Quarter"), (180, "Half year"), (365, "One year")]
        } else {
            let p = self.s.plan;
            [(7, "First week"), (30, "One month"), (60, "Two months"), (p, "Complete")]
                .into_iter()
                .enumerate()
                .filter(|(i, (m, _))| *m <= p && (*i == 3 || *m < p))
                .map(|(_, x)| x)
                .collect()
        };
        raw.into_iter()
            .map(|(m, n)| TimelineItem { name: n.into(), day: m, done: done_days >= m })
            .collect()
    }

    // ---------- rules ----------

    pub fn toggle_rule(&mut self, i: usize) {
        if let Some(r) = self.s.rules.get_mut(i) {
            r.d = !r.d;
        }
    }

    /// Ticks the first unfinished workout rule after a timed workout. A rule counts as a workout
    /// rule when its name contains "workout"; a number in the name is the minimum minutes
    /// ("Workout 30 minutes"). Untimed sessions (`secs == 0`) never tick anything.
    /// Returns the index of the rule that was ticked.
    pub fn auto_tick_workout(&mut self, secs: u32) -> Option<usize> {
        if secs == 0 {
            return None;
        }
        let minutes = secs / 60;
        let i = self.s.rules.iter().position(|r| {
            let n = r.n.to_lowercase();
            if r.d || !n.contains("workout") {
                return false;
            }
            let need = n.split(|c: char| !c.is_ascii_digit()).find(|t| !t.is_empty()).and_then(|t| t.parse::<u32>().ok()).unwrap_or(0);
            minutes >= need
        })?;
        self.s.rules[i].d = true;
        Some(i)
    }

    pub fn add_rule(&mut self, name: &str) -> bool {
        let n = name.trim();
        if n.is_empty() {
            return false;
        }
        self.s.rules.push(Rule { n: n.chars().take(40).collect(), d: false });
        true
    }

    pub fn remove_rule(&mut self, i: usize) {
        if i < self.s.rules.len() {
            self.s.rules.remove(i);
        }
    }

    fn reset_rules(&mut self) {
        self.s.rules.iter_mut().for_each(|r| r.d = false);
    }

    // ---------- day lifecycle ----------

    /// Close the current day. Mirrors the strict / flexible behaviour of the design.
    pub fn end_day(&mut self) -> DayOutcome {
        if self.all_done() {
            let d = self.day();
            self.s.log.push((88.0 + rnd(d) * 12.0).round() as u32);
            self.s.streak += 1;
            self.s.best = self.s.best.max(self.s.streak);
            self.reset_rules();
            let n = self.s.log.len() as u32;
            let won = if self.lifetime() { MILESTONES.contains(&n) } else { n >= self.s.plan };
            return if won { DayOutcome::Won(n) } else { DayOutcome::Completed(n) };
        }
        if self.s.strict {
            self.s.log.clear();
            self.s.streak = 0;
            self.reset_rules();
            DayOutcome::StrictReset
        } else {
            self.s.log.push(0);
            self.s.streak = 0;
            self.reset_rules();
            DayOutcome::Missed
        }
    }

    /// Fresh start from the welcome screen.
    pub fn start_challenge(&mut self, name: &str, now: &Now) {
        let n = name.trim();
        if !n.is_empty() {
            self.s.name = n.chars().take(18).collect();
        }
        self.s.onb = true;
        self.s.last = now.date.iso();
        self.s.start = now.date.iso();
        self.s.journal.clear();
        self.s.log.clear();
        self.s.streak = 0;
        self.s.best = 0;
        self.reset_rules();
    }

    /// Back to day 1 but keep settings (Settings → Reset challenge).
    pub fn reset_challenge(&mut self) {
        self.s.log.clear();
        self.s.streak = 0;
        self.reset_rules();
    }

    /// Close any days that passed while the app was closed. Returns the last outcome.
    pub fn rollover(&mut self, now: &Now) -> Option<DayOutcome> {
        if !self.s.onb {
            return None;
        }
        let today = now.date;
        let Some(last) = Date::parse_iso(&self.s.last) else {
            self.s.last = today.iso();
            return None;
        };
        if last == today {
            return None;
        }
        let n = last.days_until(today).max(1);
        self.s.last = today.iso();
        let mut out = None;
        for _ in 0..n {
            out = Some(self.end_day());
        }
        out
    }

    // ---------- scores & charts ----------

    /// Daily scores for the progress chart; the last entry is today's live score.
    pub fn scores(&self, period: Period) -> Vec<u32> {
        let mut a = self.s.log.clone();
        a.push((self.today_progress() * 100.0).round() as u32);
        let n = period.len();
        a[a.len().saturating_sub(n)..].to_vec()
    }

    /// Last 14 scores, front-padded with zeros (home trend chart).
    pub fn trend(&self) -> Vec<u32> {
        let mut all = self.s.log.clone();
        all.push((self.today_progress() * 100.0).round() as u32);
        let r: Vec<u32> = all[all.len().saturating_sub(14)..].to_vec();
        let mut v = vec![0; 14 - r.len()];
        v.extend(r);
        v
    }

    pub fn avg_last7(&self) -> u32 {
        let v = &self.s.log;
        let a = &v[v.len().saturating_sub(7)..];
        if a.is_empty() { 0 } else { (a.iter().sum::<u32>() as f64 / a.len() as f64).round() as u32 }
    }

    pub fn best_score(&self) -> u32 {
        self.s.log.iter().copied().max().unwrap_or(0)
    }

    pub fn perfect_days(&self) -> usize {
        self.s.log.iter().filter(|&&x| x >= 95).count()
    }

    pub fn projected_finish(&self) -> String {
        if self.lifetime() { "Lifetime ∞".into() } else { self.date_of_day(self.s.plan).medium() }
    }

    pub fn total_checkins(&self) -> usize {
        self.s.log.len() * self.s.rules.len() + self.rules_done()
    }

    // ---------- challenges / targets / reminders / journal ----------

    pub fn add_challenge(&mut self, name: &str, days: u32) -> bool {
        let n = name.trim();
        if n.is_empty() {
            return false;
        }
        self.s.challenges.push(Challenge { n: n.chars().take(28).collect(), d: 0, of: days, ck: false });
        true
    }

    pub fn join_challenge(&mut self, name: &str) {
        self.s.challenges.push(Challenge { n: name.into(), d: 0, of: 30, ck: false });
    }

    /// Toggle today's check on a challenge. Returns the new day count when checked.
    pub fn toggle_challenge(&mut self, i: usize) -> Option<(String, u32)> {
        let c = self.s.challenges.get_mut(i)?;
        if c.ck {
            c.ck = false;
            c.d = c.d.saturating_sub(1);
            None
        } else {
            c.ck = true;
            c.d = (c.d + 1).min(c.of);
            Some((c.n.clone(), c.d))
        }
    }

    pub fn add_target(&mut self, name: &str, category: &str, minutes: u32) -> bool {
        let n = name.trim();
        if n.is_empty() {
            return false;
        }
        self.s.targets.push(Target {
            n: n.chars().take(36).collect(),
            t: crate::format::time_24h(minutes),
            c: category.into(),
            d: false,
        });
        true
    }

    pub fn toggle_target(&mut self, i: usize) {
        if let Some(t) = self.s.targets.get_mut(i) {
            t.d = !t.d;
        }
    }

    pub fn remove_target(&mut self, i: usize) {
        if i < self.s.targets.len() {
            self.s.targets.remove(i);
        }
    }

    pub fn targets_done(&self) -> usize {
        self.s.targets.iter().filter(|t| t.d).count()
    }

    pub fn add_reminder(&mut self, name: &str, minutes: u32) {
        let n = name.trim();
        self.s.reminders.push(Reminder {
            t: crate::format::time_24h(minutes),
            n: if n.is_empty() { "Reminder".into() } else { n.chars().take(30).collect() },
            on: true,
        });
    }

    pub fn add_journal(&mut self, mood: usize, text: &str) -> bool {
        let x = text.trim();
        if x.is_empty() {
            return false;
        }
        self.s.journal.insert(
            0,
            JournalEntry { m: MOODS[mood.min(3)].into(), x: x.into(), d: format!("Day {}", self.day()) },
        );
        true
    }

    // ---------- activity ----------

    /// Today's activity, resetting the counters when the date rolled over.
    pub fn activity(&mut self, today: &Date) -> &mut Activity {
        let key = today.iso();
        if self.s.act.date != key {
            // keep the finished day's steps before it is cleared
            if !self.s.act.date.is_empty() && self.s.act.steps > 0 {
                self.s.total_steps += u64::from(self.s.act.steps);
                self.s.step_days.push((self.s.act.date.clone(), self.s.act.steps));
                let extra = self.s.step_days.len().saturating_sub(30);
                self.s.step_days.drain(..extra);
            }
            // a reached goal rises for the next day, if the user asked for that
            if self.s.act.hit && self.s.goal_inc > 0 && self.s.act.date < key {
                let next = raised_goal(self.s.sg, self.s.goal_inc);
                self.s.sg = next.min(goal_cap(self.s.goal_base.max(1_000), self.s.age)).max(self.s.sg);
            }
            self.s.act = Activity { date: key, ..Activity::default() };
        }
        &mut self.s.act
    }

    /// Steps walked on `day`: today's live count or a finished day's saved one.
    pub fn steps_on(&self, day: &Date) -> u32 {
        let key = day.iso();
        if self.s.act.date == key {
            return self.s.act.steps;
        }
        self.s.step_days.iter().filter(|(d, _)| *d == key).map(|(_, n)| *n).sum()
    }

    pub fn all_time_steps(&self) -> u64 {
        self.s.total_steps + u64::from(self.s.act.steps)
    }

    /// Stride length in metres (height × 0.415).
    pub fn stride_m(&self) -> f64 {
        self.s.h as f64 * 0.415 / 100.0
    }

    pub fn walk_km(&self) -> f64 {
        self.s.act.steps as f64 * self.stride_m() / 1000.0
    }

    /// Returns true the first time today's goal is reached.
    pub fn add_steps(&mut self, today: &Date, n: u32) -> bool {
        let goal = self.s.sg;
        let a = self.activity(today);
        a.steps += n;
        if a.steps >= goal && !a.hit {
            a.hit = true;
            return true;
        }
        false
    }

    /// Sets the daily step goal (clamped to 1,000..=40,000) and re-evaluates today.
    pub fn set_step_goal(&mut self, today: &Date, goal: u32) {
        self.s.sg = goal.clamp(1_000, 40_000);
        let goal = self.s.sg;
        let a = self.activity(today);
        a.hit = a.steps >= goal;
    }

    /// Default length for new challenges (never 0 for old saves).
    pub fn default_len(&self) -> u32 {
        if self.s.dl == 0 { 30 } else { self.s.dl }
    }

    pub fn export_json(&self) -> String {
        serde_json::json!({
            "day": self.day(),
            "streak": self.s.streak,
            "log": self.s.log,
            "rules": self.s.rules,
            "train": self.s.train,
        })
        .to_string()
    }

    pub fn share_text(&self) -> String {
        format!("Day {} · {}-day streak on Lazboring", self.day(), self.s.streak)
    }
}

/// Highest step goal the automatic rise may reach: twice the chosen one, within an age limit.
pub fn goal_cap(base: u32, age: u32) -> u32 {
    (base * 2).min(if age >= 60 { 9_000 } else { 15_000 }).max(base)
}

/// The goal after one rise of `inc` percent, rounded to 10 steps.
pub fn raised_goal(goal: u32, inc: u32) -> u32 {
    ((goal as f64 * (1.0 + inc as f64 / 100.0) / 10.0).round() as u32) * 10
}

/// Suggested starting goal for the setup flow.
pub fn suggested_goal(goal_type: u32, age: u32, kg: f64, cm: u32) -> u32 {
    let mut n: i64 = [5_000, 6_000, 7_000][goal_type.min(2) as usize];
    if age >= 60 {
        n -= 1_500;
    }
    if cm > 0 && kg / (cm as f64 / 100.0).powi(2) >= 30.0 {
        n -= 1_500;
    }
    n.max(3_000) as u32
}

#[cfg(test)]
mod tests {
    #[test]
    fn goal_rises_only_after_a_reached_day() {
        let mut e = super::Engine::new(crate::model::State::default());
        e.s.act = Default::default();
        (e.s.sg, e.s.goal_base, e.s.goal_inc, e.s.age) = (5_000, 5_000, 2, 30);
        let d = crate::clock::Date::parse_iso("2026-12-01").unwrap();
        e.add_steps(&d, 5_000);
        e.add_steps(&d.add_days(1), 10);
        assert_eq!(e.s.sg, 5_100);
        e.add_steps(&d.add_days(2), 10);
        assert_eq!(e.s.sg, 5_100);
        assert_eq!((super::goal_cap(8_000, 30), super::goal_cap(8_000, 65), super::goal_cap(10_000, 65)), (15_000, 9_000, 10_000));
        assert_eq!(super::suggested_goal(2, 65, 100.0, 170), 4_000);
    }

    #[test]
    fn finished_days_keep_their_steps() {
        let mut e = super::Engine::new(crate::model::State::default());
        e.s.act = Default::default();
        let d = crate::clock::Date::parse_iso("2026-12-01").unwrap();
        for i in 0..40 {
            e.add_steps(&d.add_days(i), 100 + i as u32);
        }
        assert_eq!(e.s.step_days.len(), 30);
        assert_eq!(e.steps_on(&d.add_days(38)), 138);
        assert_eq!(e.steps_on(&d.add_days(39)), 139);
        assert_eq!(e.all_time_steps(), (100..140).sum::<u64>());
    }

    use super::*;

    fn fresh(plan: u32, strict: bool) -> Engine {
        let mut e = Engine::new(State::default());
        e.s.plan = plan;
        e.s.strict = strict;
        e.s.onb = true;
        e.start_challenge("", &Now::new(Date::new(2026, 10, 5), 8, 0, 0));
        e
    }

    fn finish_all(e: &mut Engine) -> DayOutcome {
        e.s.rules.iter_mut().for_each(|r| r.d = true);
        e.end_day()
    }

    #[test]
    fn start_resets_everything() {
        let e = fresh(90, true);
        assert_eq!(e.day(), 1);
        assert_eq!(e.s.streak, 0);
        assert_eq!(e.s.best, 0);
        assert!(e.s.journal.is_empty());
        assert_eq!(e.s.start, "2026-10-05");
        assert_eq!(e.rank(), "Rookie");
    }

    #[test]
    fn completing_days_builds_streak_and_rank() {
        let mut e = fresh(90, true);
        for n in 1..=7 {
            assert_eq!(finish_all(&mut e), DayOutcome::Completed(n));
        }
        assert_eq!(e.s.streak, 7);
        assert_eq!(e.day(), 8);
        assert_eq!(e.rank(), "Committed");
        assert!(e.s.log.iter().all(|&v| (88..=100).contains(&v)));
        assert!(!e.all_done(), "rules reset after a day");
    }

    #[test]
    fn strict_miss_resets_to_day_one_but_keeps_best() {
        let mut e = fresh(90, true);
        for _ in 0..3 {
            finish_all(&mut e);
        }
        e.s.rules[0].d = true; // incomplete
        assert_eq!(e.end_day(), DayOutcome::StrictReset);
        assert_eq!(e.day(), 1);
        assert_eq!(e.s.streak, 0);
        assert_eq!(e.s.best, 3);
    }

    #[test]
    fn flexible_miss_records_zero() {
        let mut e = fresh(30, false);
        finish_all(&mut e);
        assert_eq!(e.end_day(), DayOutcome::Missed);
        assert_eq!(e.s.log.len(), 2);
        assert_eq!(e.s.log[1], 0);
        assert_eq!(e.s.streak, 0);
        assert_eq!(e.completion(), 50);
    }

    #[test]
    fn finishing_the_plan_wins() {
        let mut e = fresh(30, true);
        for _ in 1..30 {
            assert!(matches!(finish_all(&mut e), DayOutcome::Completed(_)));
        }
        assert_eq!(finish_all(&mut e), DayOutcome::Won(30));
    }

    #[test]
    fn lifetime_targets_and_milestones() {
        let mut e = fresh(0, true);
        assert_eq!(e.plan_target(), 7);
        for _ in 0..6 {
            finish_all(&mut e);
        }
        assert_eq!(finish_all(&mut e), DayOutcome::Won(7));
        assert_eq!(e.plan_target(), 30);
        let ms = e.next_milestones();
        assert_eq!(ms[0].name, "One month");
        assert_eq!(ms[0].to_go, 23);
        assert_eq!(e.heatmap_len(), 90);
        assert_eq!(e.title(), "Lifetime Discipline");
    }

    #[test]
    fn fixed_plan_timeline_and_milestones() {
        let e = fresh(30, true);
        let t = e.timeline();
        assert_eq!(t.iter().map(|x| x.day).collect::<Vec<_>>(), vec![7, 30]);
        assert_eq!(t[1].name, "Complete");
        let e = fresh(90, true);
        assert_eq!(e.timeline().iter().map(|x| x.day).collect::<Vec<_>>(), vec![7, 30, 60, 90]);
        assert_eq!(e.next_milestones()[0].name, "First week");
        assert_eq!(e.projected_finish(), "Jan 2, 2027");
    }

    #[test]
    fn rollover_closes_missed_days() {
        let mut e = fresh(90, true);
        e.s.rules[0].d = true;
        let tomorrow = Now::new(Date::new(2026, 10, 6), 9, 0, 0);
        assert_eq!(e.rollover(&tomorrow), Some(DayOutcome::StrictReset));
        assert_eq!(e.s.last, "2026-10-06");
        assert_eq!(e.rollover(&tomorrow), None);
    }

    #[test]
    fn rollover_is_idle_before_onboarding() {
        let mut e = Engine::new(State::default());
        assert_eq!(e.rollover(&Now::new(Date::new(2027, 1, 1), 0, 0, 0)), None);
    }

    #[test]
    fn scores_windows() {
        let mut e = fresh(90, true);
        for _ in 0..10 {
            finish_all(&mut e);
        }
        e.s.rules[0].d = true;
        assert_eq!(e.scores(Period::Week).len(), 7);
        assert_eq!(*e.scores(Period::Week).last().unwrap(), 20);
        assert_eq!(e.scores(Period::Month).len(), 11);
        assert_eq!(e.trend().len(), 14);
        assert_eq!(e.trend()[0], 0);
    }

    #[test]
    fn demo_state_matches_design() {
        let e = Engine::new(State::default());
        assert_eq!(e.day(), 66);
        assert_eq!(e.s.streak, 65);
        assert_eq!(e.rank(), "Disciplined");
        assert_eq!(e.completion(), 100);
        assert_eq!(e.hero_ticks(), 22);
        assert_eq!(e.plan_target(), 90);
        assert_eq!(e.days_to_go(), 24);
    }

    #[test]
    fn challenge_check_toggles() {
        let mut e = Engine::new(State::default());
        assert_eq!(e.toggle_challenge(0), Some(("No Sugar".into(), 22)));
        assert_eq!(e.toggle_challenge(0), None);
        assert_eq!(e.s.challenges[0].d, 21);
    }

    #[test]
    fn steps_goal_and_distance() {
        let mut e = Engine::new(State::default());
        let d = Date::new(2026, 12, 14);
        assert!(!e.add_steps(&d, 9_999));
        assert!(e.add_steps(&d, 1));
        assert!(!e.add_steps(&d, 5));
        assert!((e.walk_km() - 10_005.0 * 1.7 * 0.415 / 1000.0).abs() < 1e-9);
        // new day resets counters
        assert_eq!(e.activity(&Date::new(2026, 12, 15)).steps, 0);
    }

    #[test]
    fn step_goal_and_default_length_settings() {
        let mut e = Engine::new(State::default());
        let d = Date::new(2026, 12, 14);
        e.add_steps(&d, 7_000);
        e.set_step_goal(&d, 6_500);
        assert_eq!(e.s.sg, 6_500);
        assert!(e.activity(&d).hit);
        e.set_step_goal(&d, 9_000);
        assert!(!e.activity(&d).hit);
        e.set_step_goal(&d, 10);
        assert_eq!(e.s.sg, 1_000);
        assert_eq!(e.default_len(), 30);
        e.s.dl = 0; // an old save without the field
        assert_eq!(e.default_len(), 30);
        e.s.dl = 14;
        assert_eq!(e.default_len(), 14);
    }

    #[test]
    fn rules_validation() {
        let mut e = Engine::new(State::default());
        assert!(!e.add_rule("   "));
        assert!(e.add_rule("Meditate"));
        assert_eq!(e.s.rules.len(), 6);
        e.remove_rule(5);
        assert_eq!(e.s.rules.len(), 5);
    }
    #[test]
    fn a_long_enough_workout_ticks_the_workout_rule_once() {
        let mut e = Engine::new(State::default());
        let i = e.s.rules.iter().position(|r| r.n == "Workout 30 minutes").unwrap();
        e.s.rules[i].d = false; // the stock demo state ships with this rule already ticked
        assert_eq!(e.auto_tick_workout(0), None, "untimed sessions do nothing");
        assert_eq!(e.auto_tick_workout(29 * 60), None, "too short");
        assert!(!e.s.rules[i].d);
        assert_eq!(e.auto_tick_workout(30 * 60), Some(i));
        assert!(e.s.rules[i].d);
        assert_eq!(e.auto_tick_workout(60 * 60), None, "already ticked");
        e.add_rule("Gym session");
        e.add_rule("Evening WORKOUT");
        assert_eq!(e.auto_tick_workout(60), Some(e.s.rules.len() - 1), "no number in the name means any length; only names containing workout");
    }

    #[test]
    fn export_includes_the_training_data() {
        let mut e = Engine::new(State::default());
        e.s.train.sessions.push(crate::workout::Session { id: 1, date: "2026-01-01".into(), ..Default::default() });
        let v: serde_json::Value = serde_json::from_str(&e.export_json()).unwrap();
        assert_eq!(v["train"]["sessions"][0]["date"], "2026-01-01");
        assert!(v["rules"].is_array());
    }
}
