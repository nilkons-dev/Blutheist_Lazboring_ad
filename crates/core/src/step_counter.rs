//! Reconciles Android's cumulative TYPE_STEP_COUNTER. Persist this struct with
//! the day's total so a restart neither loses nor double-counts steps.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StepCounter {
    last: Option<(u64, u64)>, // (boot id, counter value)
}

impl StepCounter {
    /// Boot id of the last reading.
    pub fn boot(&self) -> Option<u64> {
        self.last.map(|l| l.0)
    }

    /// New steps since the previous reading. The first reading is only a
    /// baseline; after a reboot the counter restarts from zero.
    pub fn advance(&mut self, boot_id: u64, value: u64) -> u64 {
        let delta = match self.last {
            None => 0,
            Some((b, v)) if b == boot_id => value.saturating_sub(v),
            Some(_) => value,
        };
        // A late, older event must not lower the baseline.
        let floor = self.last.filter(|l| l.0 == boot_id).map_or(0, |l| l.1);
        self.last = Some((boot_id, value.max(floor)));
        delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_duplicates_and_survives_reboot() {
        let mut c = StepCounter::default();
        assert_eq!(c.advance(1, 5000), 0);
        assert_eq!(c.advance(1, 5100), 100);
        assert_eq!(c.advance(1, 5100), 0);
        assert_eq!(c.advance(1, 5050), 0);
        assert_eq!(c.advance(1, 5101), 1);
        assert_eq!(c.advance(2, 30), 30);
    }
}
