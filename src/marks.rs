//! Marcas ("marcar momento"): instantes de cada gravação, guardados fora da
//! pasta de música, em ~/.local/share/mosaic/recorder-marks.json:
//!
//! ```json
//! {"version":1,"marks":{"Gravação (2).m4a":[5000,62000]}}
//! ```
//!
//! A chave é o nome do arquivo; os instantes, em milissegundos.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub type Marks = BTreeMap<String, Vec<u64>>;

#[derive(Debug, Default, Serialize, Deserialize)]
struct MarksFile {
    version: u32,
    #[serde(default)]
    marks: Marks,
}

/// Lê o arquivo; o que não der para ler vira nenhuma marca.
pub fn parse_marks(text: &str) -> Marks {
    serde_json::from_str::<MarksFile>(text).ok().filter(|f| f.version == VERSION).map(|f| f.marks).unwrap_or_default()
}

pub fn serialize_marks(marks: &Marks) -> String {
    let file = MarksFile { version: VERSION, marks: marks.clone() };
    serde_json::to_string(&file).unwrap_or_default()
}

/// Guarda as marcas de `file` em ordem e sem repetir (nenhuma: some a chave).
pub fn set_marks(marks: &mut Marks, file: &str, times: &[u64]) {
    let mut times = times.to_vec();
    times.sort_unstable();
    times.dedup();
    match times.is_empty() {
        true => drop(marks.remove(file)),
        false => drop(marks.insert(file.to_string(), times)),
    }
}

/// A gravação mudou de nome: as marcas vão junto.
pub fn rename_marks(marks: &mut Marks, from: &str, to: &str) {
    if let Some(times) = marks.remove(from) {
        marks.insert(to.to_string(), times);
    }
}

/// Só ficam as marcas de arquivos que ainda existem.
pub fn prune_marks(marks: &mut Marks, files: &[String]) {
    marks.retain(|file, _| files.contains(file));
}

const VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_serialize_round_trip() {
        let mut marks = Marks::new();
        set_marks(&mut marks, "Gravação (2).m4a", &[62_000, 5_000, 5_000]);
        let text = serialize_marks(&marks);
        assert_eq!(text, r#"{"version":1,"marks":{"Gravação (2).m4a":[5000,62000]}}"#);
        assert_eq!(parse_marks(&text), marks);
    }

    #[test]
    fn parse_marks_ignores_broken_files() {
        assert_eq!(parse_marks(""), Marks::new());
        assert_eq!(parse_marks("{"), Marks::new());
        assert_eq!(parse_marks(r#"{"version":2,"marks":{"a.m4a":[1]}}"#), Marks::new());
    }

    #[test]
    fn set_marks_without_times_removes_the_entry() {
        let mut marks = Marks::new();
        set_marks(&mut marks, "a.m4a", &[1]);
        set_marks(&mut marks, "a.m4a", &[]);
        assert!(marks.is_empty());
    }

    #[test]
    fn rename_marks_moves_the_entry() {
        let mut marks = Marks::new();
        set_marks(&mut marks, "a.m4a", &[1, 2]);
        rename_marks(&mut marks, "a.m4a", "b.m4a");
        assert_eq!(marks.get("b.m4a"), Some(&vec![1, 2]));
        assert!(!marks.contains_key("a.m4a"));
        rename_marks(&mut marks, "sumiu.m4a", "c.m4a");
        assert!(!marks.contains_key("c.m4a"));
    }

    #[test]
    fn prune_marks_drops_missing_files() {
        let mut marks = Marks::new();
        set_marks(&mut marks, "a.m4a", &[1]);
        set_marks(&mut marks, "b.m4a", &[2]);
        prune_marks(&mut marks, &["b.m4a".to_string()]);
        assert_eq!(marks.keys().collect::<Vec<_>>(), ["b.m4a"]);
    }
}
