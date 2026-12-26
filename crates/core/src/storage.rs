//! JSON persistence. Writes are atomic (temp file + rename) so a crash never corrupts data.

use crate::model::State;
use std::{fs, io, path::Path};

pub fn load(path: &Path) -> Option<State> {
    let text = fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(s) => Some(s),
        Err(_) => {
            // Never lose a damaged save silently: keep it next to the live file for recovery.
            let _ = fs::copy(path, path.with_extension("json.corrupt"));
            None
        }
    }
}

/// Name of the marker file that records "the welcome screen was completed".
const ONBOARDED: &str = "onboarded";

/// The welcome screen must appear only once. That fact lives in its own tiny file, apart from
/// `state.json`, so even a damaged or unreadable save can never bring the welcome screen back.
pub fn is_onboarded(dir: &Path) -> bool {
    dir.join(ONBOARDED).exists()
}

pub fn set_onboarded(dir: &Path, onboarded: bool) {
    let file = dir.join(ONBOARDED);
    if onboarded {
        let _ = fs::create_dir_all(dir);
        let _ = fs::write(file, b"1");
    } else {
        let _ = fs::remove_file(file);
    }
}

/// Marker for "continue as guest". The session lives only in this folder on the phone.
pub fn is_signed_in(dir: &Path) -> bool {
    dir.join("guest").exists()
}

pub fn clear_guest(dir: &Path) {
    let _ = fs::remove_file(dir.join("guest"));
}

pub fn set_guest(dir: &Path) {
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(dir.join("guest"), b"1");
}

pub fn save(path: &Path, state: &State) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string(state).map_err(io::Error::other)?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)
}

/// Vehicle distance that was still in memory when the process had to end. Added only to the day
/// already open in the save: opening a new day here would skip the day rollover.
pub fn add_vehicle_km(path: &Path, day: &str, km: f64) -> bool {
    let Some(mut state) = load(path) else { return false };
    if state.act.date != day {
        return false;
    }
    state.act.bike += km;
    save(path, &state).is_ok()
}

pub fn erase(path: &Path) {
    let _ = fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicle_km_is_added_to_the_open_day_only() {
        let path = std::env::temp_dir().join(format!("lz-vkm-{}.json", std::process::id()));
        let mut state = State::default();
        state.act.date = "2026-12-24".into();
        save(&path, &state).unwrap();
        assert!(add_vehicle_km(&path, "2026-12-24", 1.5));
        assert!(!add_vehicle_km(&path, "2026-12-25", 2.0));
        let after = load(&path).unwrap();
        assert_eq!((after.act.date.as_str(), after.act.bike), ("2026-12-24", 1.5));
        erase(&path);
    }

    #[test]
    fn roundtrip_and_partial_files() {
        let dir = std::env::temp_dir().join(format!("s90-test-{}", std::process::id()));
        let file = dir.join("state.json");
        let mut s = State::default();
        s.name = "Ankan".into();
        s.onb = true;
        save(&file, &s).unwrap();
        assert_eq!(load(&file).unwrap(), s);

        // Older / partial save files fall back to defaults per field.
        fs::write(&file, r#"{"name":"X","plan":30}"#).unwrap();
        let p = load(&file).unwrap();
        assert_eq!(p.name, "X");
        assert_eq!(p.plan, 30);
        assert_eq!(p.sg, 10000);

        erase(&file);
        assert!(load(&file).is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn onboarded_marker_survives_a_broken_save() {
        let dir = std::env::temp_dir().join(format!("lz-onb-{}", std::process::id()));
        let file = dir.join("state.json");
        assert!(!is_onboarded(&dir));
        set_onboarded(&dir, true);
        assert!(is_onboarded(&dir));

        // A garbled save is rejected but kept for recovery, and the marker is untouched.
        fs::write(&file, "{ not json").unwrap();
        assert!(load(&file).is_none());
        assert!(dir.join("state.json.corrupt").exists());
        assert!(is_onboarded(&dir));

        set_onboarded(&dir, false);
        assert!(!is_onboarded(&dir));
        let _ = fs::remove_dir_all(dir);
    }
}
