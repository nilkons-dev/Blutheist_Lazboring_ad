//! A short saved history of what happened while counting, so that one report
//! can show the result of several field tests.

/// Oldest lines are dropped beyond this.
const KEEP: usize = 150;

pub fn push(log: &mut Vec<String>, line: String) {
    log.push(line);
    let extra = log.len().saturating_sub(KEEP);
    log.drain(..extra);
}

/// What the screen timer can see.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    pub counting: bool,
    pub held_by_vehicle: bool,
    pub gps_off: bool,
    pub recovered: u32,
    pub dropped: u32,
}

#[derive(Default)]
pub struct Watch {
    last: Option<Seen>,
}

impl Watch {
    /// Messages for what changed since the previous call. `gap_s` is the time since that call.
    pub fn observe(&mut self, now: Seen, gap_s: i64) -> Vec<String> {
        let mut out = Vec::new();
        let old = match self.last.replace(now) {
            Some(old) => old,
            None => {
                out.push("App opened".into());
                Seen::default()
            }
        };
        if gap_s >= 60 {
            out.push(format!("Screen timer was stopped for {gap_s} s"));
        }
        if now.counting != old.counting {
            out.push(if now.counting { "Counting on" } else { "Counting off" }.into());
        }
        if now.held_by_vehicle != old.held_by_vehicle {
            out.push(if now.held_by_vehicle { "Vehicle: paused" } else { "Vehicle: ended" }.into());
        }
        if now.gps_off != old.gps_off {
            out.push(if now.gps_off { "Location off" } else { "Location on" }.into());
        }
        // Both numbers restart from zero with a new session.
        if now.recovered > old.recovered {
            out.push(format!("Recovered {} steps after a restart", now.recovered - old.recovered));
        }
        if now.dropped > old.dropped {
            out.push(format!("GPS check dropped {} steps", now.dropped - old.dropped));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changes_are_reported_and_the_log_is_capped() {
        let mut w = Watch::default();
        let mut s = Seen::default();
        assert_eq!(w.observe(s, 0), ["App opened"]);
        assert!(w.observe(s, 1).is_empty());
        s.counting = true;
        assert_eq!(w.observe(s, 1), ["Counting on"]);
        s.dropped = 5;
        s.recovered = 20;
        assert_eq!(w.observe(s, 90).len(), 3);
        s.dropped = 0;
        assert!(w.observe(s, 1).is_empty());

        let mut log = Vec::new();
        for i in 0..200 {
            push(&mut log, i.to_string());
        }
        assert_eq!((log.len(), log[0].as_str()), (150, "50"));
    }

    #[test]
    fn a_save_without_a_log_still_loads() {
        let s: crate::State = serde_json::from_str("{}").unwrap();
        assert!(s.events.is_empty());
    }
}
