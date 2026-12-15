//! JSON persistence. Writes are atomic (temp file + rename) so a crash never corrupts data.

use crate::model::State;
use std::{fs, io, path::Path};

pub fn load(path: &Path) -> Option<State> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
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

pub fn erase(path: &Path) {
    let _ = fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
