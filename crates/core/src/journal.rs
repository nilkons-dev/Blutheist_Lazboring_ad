//! Steps written to disk by the sensor thread, so that they survive the process
//! being killed while the screen timer is not running.
use crate::{clock::Date, engine::Engine, fusion::Checkpoint};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Journal {
    pub checkpoint: Checkpoint,
    pub pending: u32,
    pub closed: Option<(String, u32)>,
}

pub fn write(path: &Path, journal: &Journal) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string(journal).map_err(io::Error::other)?)?;
    fs::rename(&tmp, path)
}

pub fn read(path: &Path) -> Option<Journal> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// Add the journal's steps to the saved state; the caller then saves it.
/// Returns false when the state already moved on, so nothing is counted twice.
pub fn apply(eng: &mut Engine, journal: Journal) -> bool {
    let Journal { mut checkpoint, pending, closed } = journal;
    if eng.s.step_checkpoint.as_ref().map(|c| c.seq) != Some(checkpoint.seq) {
        return false;
    }
    for (day, n) in closed.into_iter().chain([(checkpoint.day.clone(), pending)]) {
        // Never go back: that would wipe a newer day's activity.
        if n > 0 && eng.s.act.date <= day {
            if let Some(date) = Date::parse_iso(&day) {
                eng.add_steps(&date, n);
            }
        }
    }
    checkpoint.seq += 1;
    eng.s.step_checkpoint = Some(checkpoint);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fusion::{Fusion, COUNTER}, model::State};

    fn counted(from: Checkpoint, value: f32) -> Fusion {
        let mut f = Fusion::default();
        f.start(COUNTER, Some(from), "2026-12-23");
        f.feed(COUNTER, 1_000, [500.0, 0.0, 0.0], 1);
        f.feed(COUNTER, 60_000, [value, 0.0, 0.0], 1);
        f
    }

    fn saved() -> Engine {
        let mut eng = Engine::new(State::default());
        let mut c = Checkpoint::default();
        c.day = "2026-12-23".into();
        eng.s.step_checkpoint = Some(c);
        eng.s.act.date = "2026-12-23".into();
        eng.s.act.steps = 0;
        eng
    }

    #[test]
    fn survives_a_restart_and_applies_once() {
        let mut eng = saved();
        let mut f = counted(eng.s.step_checkpoint.clone().unwrap(), 580.0);
        let path = std::env::temp_dir().join(format!("lz-journal-{}.json", std::process::id()));
        write(&path, &f.journal(10_000).unwrap()).unwrap();
        assert!(f.journal(11_000).is_none(), "throttled");
        assert!(apply(&mut eng, read(&path).unwrap()));
        assert_eq!(eng.s.act.steps, 80);
        assert!(!apply(&mut eng, read(&path).unwrap()));
        assert_eq!(eng.s.act.steps, 80);
        // The counter does not add the same steps again after the restart.
        let g = counted(eng.s.step_checkpoint.clone().unwrap(), 580.0);
        assert_eq!(g.pending, 0);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn stale_after_the_steps_were_collected() {
        let mut eng = saved();
        let mut f = counted(eng.s.step_checkpoint.clone().unwrap(), 580.0);
        let old = f.journal(10_000).unwrap();
        eng.s.act.steps = f.take();
        eng.s.step_checkpoint = Some(f.checkpoint.clone());
        assert!(!apply(&mut eng, old));
        assert_eq!(eng.s.act.steps, 80);
    }

    /// RecoveryReceiver.java and TrackingService.java read these names.
    #[test]
    fn saved_names_the_java_side_reads() {
        let mut s = saved().s;
        let text = serde_json::to_string(&s).unwrap();
        assert!(text.contains("\"step_checkpoint\":{") && text.contains("\"paused\":false"));
        s.step_checkpoint = None;
        assert!(serde_json::to_string(&s).unwrap().contains("\"step_checkpoint\":null"));
    }

    #[test]
    fn ignored_when_counting_was_stopped() {
        let mut eng = saved();
        let mut f = counted(eng.s.step_checkpoint.clone().unwrap(), 580.0);
        let j = f.journal(10_000).unwrap();
        eng.s.step_checkpoint = None;
        assert!(!apply(&mut eng, j));
    }
}
