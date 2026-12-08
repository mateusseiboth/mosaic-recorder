//! As gravações e as marcas juntas: a pasta (~/Música/Gravações) e o
//! arquivo de marcas. No modo demo tudo fica na memória.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::library::{self, Recording, delete_file, list_files, list_recordings, rename_file};
use crate::marks::{Marks, parse_marks, prune_marks, rename_marks, serialize_marks, set_marks};
use crate::naming::{build_rename, next_recording_name};

#[derive(Debug)]
struct Paths {
    dir: PathBuf,
    marks: PathBuf,
}

#[derive(Debug, Default)]
pub struct Store {
    pub recordings: Vec<Recording>,
    marks: Marks,
    /// `None` no modo demo.
    paths: Option<Paths>,
}

/// Cada gravação recebe as suas marcas.
pub fn merge_marks(list: &mut [Recording], marks: &Marks) {
    for recording in list {
        recording.marks = marks.get(&recording.file).cloned().unwrap_or_default();
    }
}

impl Store {
    pub fn open(demo: bool) -> Self {
        match demo {
            true => Self::in_memory(crate::demo::demo_recordings(now())),
            false => Self::at(library::recordings_dir(), library::marks_path()),
        }
    }

    pub fn in_memory(recordings: Vec<Recording>) -> Self {
        Self { recordings, marks: Marks::new(), paths: None }
    }

    /// Uma pasta e um arquivo de marcas (os testes usam pastas temporárias).
    pub fn at(dir: PathBuf, marks: PathBuf) -> Self {
        let mut store = Self { recordings: Vec::new(), marks: Marks::new(), paths: Some(Paths { dir, marks }) };
        store.refresh();
        store
    }

    pub fn is_demo(&self) -> bool {
        self.paths.is_none()
    }

    /// A pasta das gravações ("" no modo demo).
    pub fn dir(&self) -> PathBuf {
        self.paths.as_ref().map(|p| p.dir.clone()).unwrap_or_default()
    }

    /// Relê a pasta e as marcas.
    pub fn refresh(&mut self) {
        let Some(paths) = &self.paths else { return };
        let mut list = list_recordings(&paths.dir);
        let mut marks = fs::read_to_string(&paths.marks).map(|t| parse_marks(&t)).unwrap_or_default();
        prune_marks(&mut marks, &list.iter().map(|r| r.file.clone()).collect::<Vec<_>>());
        merge_marks(&mut list, &marks);
        self.recordings = list;
        self.marks = marks;
    }

    /// Onde gravar a próxima ("Gravação (n).<ext>"); cria a pasta. No modo
    /// demo só o nome.
    pub fn next_path(&self, ext: &str) -> io::Result<PathBuf> {
        let name = next_recording_name(&self.file_names(), ext);
        let Some(paths) = &self.paths else { return Ok(PathBuf::from(name)) };
        fs::create_dir_all(&paths.dir)?;
        Ok(paths.dir.join(name))
    }

    /// A gravação terminou: guarda as marcas e relê a lista. No modo demo
    /// ela entra no topo da lista com a duração dada.
    pub fn finish(&mut self, path: &Path, duration_ms: u64, marks: &[u64], now: i64) -> io::Result<()> {
        let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or_else(|| invalid("gravação sem nome"))?;
        if self.is_demo() {
            self.add_demo(file, duration_ms, marks, now);
            return Ok(());
        }
        set_marks(&mut self.marks, &file, marks);
        let saved = self.save_marks();
        self.refresh();
        saved
    }

    /// Renomeia; devolve o novo nome do arquivo.
    pub fn rename(&mut self, file: &str, name: &str) -> io::Result<String> {
        let new_file = build_rename(&self.file_names(), file, name).ok_or_else(|| invalid("nome vazio"))?;
        if new_file == file {
            return Ok(new_file);
        }
        let Some(paths) = &self.paths else {
            let recording = self.recordings.iter_mut().find(|r| r.file == file).ok_or_else(|| invalid("gravação não existe"))?;
            recording.title = library::title_of(&new_file);
            recording.file = new_file.clone();
            return Ok(new_file);
        };
        rename_file(&paths.dir, file, &new_file)?;
        rename_marks(&mut self.marks, file, &new_file);
        let saved = self.save_marks();
        self.refresh();
        saved.map(|()| new_file)
    }

    pub fn delete(&mut self, file: &str) -> io::Result<()> {
        let Some(paths) = &self.paths else {
            self.recordings.retain(|r| r.file != file);
            return Ok(());
        };
        delete_file(&paths.dir, file)?;
        set_marks(&mut self.marks, file, &[]);
        let saved = self.save_marks();
        self.refresh();
        saved
    }

    /// O caminho do arquivo da gravação (`None` no modo demo).
    pub fn path_of(&self, file: &str) -> Option<PathBuf> {
        self.paths.as_ref().map(|p| p.dir.join(file))
    }
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or_default()
}

/// Grava num temporário ao lado e renomeia: quem lê nunca vê meio arquivo.
pub fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| io::Error::other("caminho sem pasta"))?;
    fs::create_dir_all(dir)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let written = fs::File::create(&tmp).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    });
    if let Err(e) = written.and_then(|()| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.to_string())
}

impl Store {
    fn file_names(&self) -> Vec<String> {
        match &self.paths {
            Some(paths) => list_files(&paths.dir),
            None => self.recordings.iter().map(|r| r.file.clone()).collect(),
        }
    }

    fn save_marks(&self) -> io::Result<()> {
        let Some(paths) = &self.paths else { return Ok(()) };
        write_atomic(&paths.marks, &serialize_marks(&self.marks))
    }

    /// Modo demo: a gravação nova entra no topo, só na memória.
    fn add_demo(&mut self, file: String, duration_ms: u64, marks: &[u64], now: i64) {
        let recording = Recording {
            title: library::title_of(&file),
            url: String::new(),
            created: now,
            duration_ms,
            marks: marks.to_vec(),
            file,
        };
        self.recordings.insert(0, recording);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::tests::{temp_dir, write_wav};

    fn store_in(root: &Path) -> Store {
        Store::at(root.join("Gravações"), root.join("data/recorder-marks.json"))
    }

    fn files(store: &Store) -> Vec<&str> {
        store.recordings.iter().map(|r| r.file.as_str()).collect()
    }

    #[test]
    fn merge_marks_gives_each_recording_its_marks() {
        let mut list = crate::demo::demo_recordings(0);
        let mut marks = Marks::new();
        set_marks(&mut marks, &list[1].file, &[3_000]);
        merge_marks(&mut list, &marks);
        assert_eq!(list[1].marks, vec![3_000]);
        assert!(list[0].marks.is_empty());
    }

    #[test]
    fn next_path_creates_the_folder_and_numbers_names() {
        let root = temp_dir();
        let store = store_in(&root);
        let first = store.next_path("m4a").unwrap();
        assert_eq!(first, root.join("Gravações/Gravação.m4a"));
        assert!(root.join("Gravações").is_dir());
        fs::write(&first, "x").unwrap();
        assert_eq!(store.next_path("ogg").unwrap(), root.join("Gravações/Gravação (2).ogg"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn finish_saves_marks_and_lists_the_recording() {
        let root = temp_dir();
        let mut store = store_in(&root);
        let path = store.next_path("wav").unwrap();
        write_wav(&path, 1_000);
        store.finish(&path, 0, &[700, 200], 0).unwrap();
        assert_eq!(files(&store), ["Gravação.wav"]);
        assert_eq!(store.recordings[0].marks, vec![200, 700]);
        assert_eq!(store.recordings[0].duration_ms, 1_000);
        // As marcas sobrevivem a abrir de novo.
        assert_eq!(store_in(&root).recordings[0].marks, vec![200, 700]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn rename_moves_the_file_and_its_marks() {
        let root = temp_dir();
        let mut store = store_in(&root);
        let path = store.next_path("wav").unwrap();
        write_wav(&path, 500);
        store.finish(&path, 0, &[100], 0).unwrap();
        assert_eq!(store.rename("Gravação.wav", " Aula / parte 1 ").unwrap(), "Aula - parte 1.wav");
        assert_eq!(files(&store), ["Aula - parte 1.wav"]);
        assert_eq!(store.recordings[0].marks, vec![100]);
        assert!(store.rename("Aula - parte 1.wav", "  ").is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn delete_removes_the_file_and_its_marks() {
        let root = temp_dir();
        let mut store = store_in(&root);
        let path = store.next_path("wav").unwrap();
        write_wav(&path, 500);
        store.finish(&path, 0, &[100], 0).unwrap();
        store.delete("Gravação.wav").unwrap();
        assert!(store.recordings.is_empty());
        assert_eq!(fs::read_to_string(root.join("data/recorder-marks.json")).unwrap(), r#"{"version":1,"marks":{}}"#);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn demo_store_works_in_memory() {
        let mut store = Store::in_memory(crate::demo::demo_recordings(1_000_000));
        let count = store.recordings.len();
        let path = store.next_path("m4a").unwrap();
        assert_eq!(path, PathBuf::from("Gravação (4).m4a"));
        store.finish(&path, 9_000, &[1_000], 1_000_000).unwrap();
        assert_eq!(store.recordings.len(), count + 1);
        assert_eq!((store.recordings[0].title.as_str(), store.recordings[0].duration_ms), ("Gravação (4)", 9_000));
        assert_eq!(store.rename("Gravação (4).m4a", "Recado").unwrap(), "Recado.m4a");
        assert_eq!(store.recordings[0].title, "Recado");
        store.delete("Recado.m4a").unwrap();
        assert_eq!(store.recordings.len(), count);
        assert_eq!(store.path_of("x.m4a"), None);
    }
}
