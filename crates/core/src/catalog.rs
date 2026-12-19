//! Exercise catalogue. Rows come from `data/exercises.tsv` (embedded at compile time).
//!
//! Columns: `id  name  bodyPart  target  equipment  category`. The file shipped in the repo is a
//! small starter set; `tools/build_catalog.py` regenerates it from the full OpenGym catalogue.

use std::sync::OnceLock;

const BUILTIN: &str = include_str!("../data/exercises.tsv");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exercise {
    pub id: String,
    pub name: String,
    pub body_part: String,
    pub target: String,
    pub equipment: String,
    pub category: String,
}

#[derive(Clone, Debug, Default)]
pub struct Filter<'a> {
    pub query: &'a str,
    pub body_part: Option<&'a str>,
    pub target: Option<&'a str>,
    pub equipment: Option<&'a str>,
}

#[derive(Debug, Default)]
pub struct Catalog {
    items: Vec<Exercise>,
}

impl Catalog {
    /// Parses TSV text. The header row, blank lines, `#` comments and rows with fewer than six
    /// columns are skipped, so a damaged line can never break the whole catalogue.
    pub fn parse(text: &str) -> Catalog {
        let mut items = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() || line.starts_with('#') || (i == 0 && line.starts_with("id\t")) {
                continue;
            }
            let c: Vec<&str> = line.split('\t').map(str::trim).collect();
            if c.len() < 6 || c[0].is_empty() || c[1].is_empty() {
                continue;
            }
            items.push(Exercise {
                id: c[0].into(),
                name: c[1].into(),
                body_part: c[2].into(),
                target: c[3].into(),
                equipment: c[4].into(),
                category: c[5].into(),
            });
        }
        Catalog { items }
    }

    /// The catalogue embedded in the app, parsed once.
    pub fn builtin() -> &'static Catalog {
        static CAT: OnceLock<Catalog> = OnceLock::new();
        CAT.get_or_init(|| Catalog::parse(BUILTIN))
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn all(&self) -> &[Exercise] {
        &self.items
    }

    pub fn get(&self, id: &str) -> Option<&Exercise> {
        self.items.iter().find(|e| e.id == id)
    }

    /// Case-insensitive exact name lookup.
    pub fn find_by_name(&self, name: &str) -> Option<&Exercise> {
        self.items.iter().find(|e| e.name.eq_ignore_ascii_case(name.trim()))
    }

    /// Every word of the query must appear in the name (any order, case-insensitive); the optional
    /// filters must match exactly (case-insensitive). Results keep catalogue order.
    pub fn search(&self, f: &Filter) -> Vec<&Exercise> {
        let words: Vec<String> = f.query.split_whitespace().map(str::to_lowercase).collect();
        let same = |a: &str, b: Option<&str>| b.map_or(true, |b| a.eq_ignore_ascii_case(b));
        self.items
            .iter()
            .filter(|e| {
                let n = e.name.to_lowercase();
                words.iter().all(|w| n.contains(w.as_str()))
                    && same(&e.body_part, f.body_part)
                    && same(&e.target, f.target)
                    && same(&e.equipment, f.equipment)
            })
            .collect()
    }

    fn uniq(&self, pick: impl Fn(&Exercise) -> &str) -> Vec<String> {
        let mut v: Vec<String> = self.items.iter().map(|e| pick(e).to_string()).collect();
        v.sort();
        v.dedup();
        v
    }

    pub fn body_parts(&self) -> Vec<String> {
        self.uniq(|e| &e.body_part)
    }

    pub fn targets(&self) -> Vec<String> {
        self.uniq(|e| &e.target)
    }

    pub fn equipment(&self) -> Vec<String> {
        self.uniq(|e| &e.equipment)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_loads_without_dropping_rows() {
        let raw = BUILTIN.lines().filter(|l| !l.trim().is_empty()).count() - 1;
        let c = Catalog::builtin();
        assert!(c.len() >= 50);
        assert_eq!(c.len(), raw, "a data row was skipped by the parser");
    }

    #[test]
    fn ids_are_unique() {
        let c = Catalog::builtin();
        let mut ids: Vec<&str> = c.all().iter().map(|e| e.id.as_str()).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }

    #[test]
    fn parse_skips_bad_lines() {
        let c = Catalog::parse("id\tname\tbodyPart\ttarget\tequipment\tcategory\n# note\n\na\tA\tb\tt\te\tc\r\nbroken\tline\nb\tB\tb\tt\te\tc\n");
        assert_eq!(c.len(), 2);
        assert_eq!(c.get("a").unwrap().category, "c");
    }

    #[test]
    fn search_matches_all_words_in_any_order() {
        let c = Catalog::builtin();
        let r = c.search(&Filter { query: "press BENCH", ..Default::default() });
        assert!(r.iter().any(|e| e.id == "barbell-bench-press"));
        assert!(r.iter().all(|e| e.name.contains("bench")));
        assert!(c.search(&Filter { query: "zzzz", ..Default::default() }).is_empty());
    }

    #[test]
    fn filters_combine() {
        let c = Catalog::builtin();
        let r = c.search(&Filter { body_part: Some("Chest"), equipment: Some("dumbbell"), ..Default::default() });
        assert!(!r.is_empty());
        assert!(r.iter().all(|e| e.body_part == "chest" && e.equipment == "dumbbell"));
        assert!(c.body_parts().contains(&"back".to_string()));
        assert!(c.equipment().contains(&"barbell".to_string()));
        assert!(c.targets().contains(&"quads".to_string()));
    }

    #[test]
    fn name_lookup_ignores_case() {
        assert_eq!(Catalog::builtin().find_by_name("  Barbell Back Squat ").unwrap().id, "barbell-back-squat");
    }
}
