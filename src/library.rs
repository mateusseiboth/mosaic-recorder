//! A pasta das gravações (~/Música/Gravações, pela pasta Música do
//! user-dirs.dirs): listar com duração (lofty), renomear e apagar.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use lofty::prelude::*;
use serde::Serialize;

/// Subpasta da pasta Música onde as gravações ficam.
pub const RECORDINGS_DIR: &str = "Gravações";
const AUDIO_EXTENSIONS: &[&str] = &["m4a", "ogg", "oga", "opus", "mp3", "wav", "aac", "flac"];

/// Uma gravação na lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Recording {
    /// Nome do arquivo ("Gravação (2).m4a").
    pub file: String,
    /// O nome sem a extensão, como a lista mostra.
    pub title: String,
    /// URL file:// para o MediaPlayer ("" no modo demo).
    pub url: String,
    /// Segundos Unix (data do arquivo).
    pub created: i64,
    pub duration_ms: u64,
    /// Instantes marcados, em milissegundos.
    pub marks: Vec<u64>,
}

/// Valor de uma chave de ~/.config/user-dirs.dirs
/// (`XDG_MUSIC_DIR="$HOME/Música"`).
pub fn parse_user_dir(text: &str, key: &str, home: &str) -> Option<PathBuf> {
    let value = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| line.strip_prefix(key)?.trim_start().strip_prefix('='))?
        .trim()
        .trim_matches('"');
    let path = value.replacen("$HOME", home, 1);
    (!path.is_empty()).then(|| PathBuf::from(path))
}

/// É um arquivo de áudio que o gravador lista.
pub fn is_audio(path: &Path) -> bool {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .is_some_and(|e| AUDIO_EXTENSIONS.contains(&e.as_str()))
}

/// O nome sem a extensão.
pub fn title_of(file: &str) -> String {
    file.rsplit_once('.').map_or(file, |(stem, _)| stem).to_string()
}

/// Duração em milissegundos lida pelo lofty (0 se não der).
pub fn read_duration(path: &Path) -> u64 {
    lofty::read_from_path(path)
        .map(|f| u64::try_from(f.properties().duration().as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

/// As gravações da pasta, mais nova primeiro (sem marcas).
pub fn list_recordings(dir: &Path) -> Vec<Recording> {
    let mut list: Vec<Recording> = audio_entries(dir).iter().filter_map(|(p, m)| read_recording(p, m)).collect();
    list.sort_by(|a, b| b.created.cmp(&a.created).then_with(|| a.file.cmp(&b.file)));
    list
}

/// Os nomes dos arquivos de áudio da pasta.
pub fn list_files(dir: &Path) -> Vec<String> {
    audio_entries(dir).iter().filter_map(|(p, _)| Some(p.file_name()?.to_string_lossy().into_owned())).collect()
}

/// Renomeia dentro da pasta, sem nunca sobrescrever outro arquivo.
pub fn rename_file(dir: &Path, from: &str, to: &str) -> io::Result<()> {
    let source = inside(dir, from)?;
    let target = inside(dir, to)?;
    if target.exists() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "já existe um arquivo com esse nome"));
    }
    fs::rename(source, target)
}

/// Apaga; já apagado não é erro.
pub fn delete_file(dir: &Path, file: &str) -> io::Result<()> {
    match fs::remove_file(inside(dir, file)?) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

/// A pasta Música: user-dirs.dirs, senão `xdg-user-dir MUSIC`, senão ~/Música.
pub fn music_dir() -> PathBuf {
    let home = home();
    let config = std::env::var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(&home).join(".config"));
    let from_file = fs::read_to_string(config.join("user-dirs.dirs")).ok().and_then(|t| parse_user_dir(&t, "XDG_MUSIC_DIR", &home));
    from_file.or_else(|| xdg_user_dir("MUSIC", &home)).unwrap_or_else(|| PathBuf::from(&home).join("Música"))
}

/// `xdg-user-dir <nome>`; ele responde a própria home quando não sabe.
fn xdg_user_dir(name: &str, home: &str) -> Option<PathBuf> {
    let out = std::process::Command::new("xdg-user-dir").arg(name).output().ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let useful = out.status.success() && !path.is_empty() && path.trim_end_matches('/') != home.trim_end_matches('/');
    useful.then(|| PathBuf::from(path))
}

/// ~/Música/Gravações.
pub fn recordings_dir() -> PathBuf {
    music_dir().join(RECORDINGS_DIR)
}

/// $XDG_DATA_HOME/mosaic/recorder-marks.json.
pub fn marks_path() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(home()).join(".local/share"))
        .join("mosaic/recorder-marks.json")
}

fn modified_secs(meta: &fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or_default()
}

/// Só um nome de arquivo dentro da pasta (nada de "../").
fn inside(dir: &Path, file: &str) -> io::Result<PathBuf> {
    let plain = !file.is_empty() && !file.contains('/') && file != "." && file != "..";
    match plain {
        true => Ok(dir.join(file)),
        false => Err(io::Error::new(io::ErrorKind::InvalidInput, "nome de arquivo inválido")),
    }
}

fn read_recording(path: &Path, meta: &fs::Metadata) -> Option<Recording> {
    let file = path.file_name()?.to_string_lossy().into_owned();
    Some(Recording {
        title: title_of(&file),
        url: format!("file://{}", path.display()),
        created: modified_secs(meta),
        duration_ms: read_duration(path),
        marks: Vec::new(),
        file,
    })
}

/// Os arquivos de áudio da pasta com os metadados.
fn audio_entries(dir: &Path) -> Vec<(PathBuf, fs::Metadata)> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    entries
        .flatten()
        .filter_map(|e| Some((e.path(), e.metadata().ok()?)))
        .filter(|(path, meta)| meta.is_file() && is_audio(path))
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    pub fn temp_dir() -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("mosaic-recorder-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Um WAV de verdade: `ms` de silêncio, 8 kHz, mono, 16 bits.
    pub fn write_wav(path: &Path, ms: u32) {
        let rate: u32 = 8_000;
        let data_len = rate * 2 * ms / 1000;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&rate.to_le_bytes());
        bytes.extend_from_slice(&(rate * 2).to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_len.to_le_bytes());
        bytes.resize(bytes.len() + data_len as usize, 0);
        fs::write(path, bytes).unwrap();
    }

    fn set_mtime(path: &Path, secs: u64) {
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(secs)).unwrap();
    }

    #[test]
    fn parse_user_dir_reads_the_music_folder() {
        let text = "# comentário\nXDG_MUSIC_DIR=\"$HOME/Música\"\n";
        assert_eq!(parse_user_dir(text, "XDG_MUSIC_DIR", "/home/u"), Some(PathBuf::from("/home/u/Música")));
        assert_eq!(parse_user_dir(text, "XDG_VIDEOS_DIR", "/home/u"), None);
        assert_eq!(parse_user_dir("XDG_MUSIC_DIR=\"\"", "XDG_MUSIC_DIR", "/home/u"), None);
    }

    #[test]
    fn is_audio_and_title_of() {
        assert!(is_audio(Path::new("/m/Gravação.m4a")));
        assert!(is_audio(Path::new("/m/a.OGG")));
        assert!(!is_audio(Path::new("/m/capa.jpg")));
        assert!(!is_audio(Path::new("/m/sem-extensao")));
        assert_eq!(title_of("Gravação (2).m4a"), "Gravação (2)");
        assert_eq!(title_of("v1.2 final.ogg"), "v1.2 final");
    }

    #[test]
    fn read_duration_uses_the_file_header() {
        let dir = temp_dir();
        write_wav(&dir.join("a.wav"), 1_500);
        assert_eq!(read_duration(&dir.join("a.wav")), 1_500);
        fs::write(dir.join("ruim.m4a"), "não é áudio").unwrap();
        assert_eq!(read_duration(&dir.join("ruim.m4a")), 0);
        assert_eq!(read_duration(&dir.join("sumiu.m4a")), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn list_recordings_lists_audio_newest_first() {
        let dir = temp_dir();
        write_wav(&dir.join("Gravação.wav"), 2_000);
        fs::write(dir.join("Gravação (2).m4a"), "x").unwrap();
        fs::write(dir.join("notas.txt"), "x").unwrap();
        fs::create_dir_all(dir.join("sub.m4a")).unwrap();
        set_mtime(&dir.join("Gravação.wav"), 1_000);
        set_mtime(&dir.join("Gravação (2).m4a"), 2_000);
        let list = list_recordings(&dir);
        let titles: Vec<&str> = list.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles, ["Gravação (2)", "Gravação"]);
        assert_eq!(list[1].duration_ms, 2_000);
        assert_eq!(list[1].created, 1_000);
        assert_eq!(list[1].file, "Gravação.wav");
        assert_eq!(list[1].url, format!("file://{}", dir.join("Gravação.wav").display()));
        assert_eq!(list_files(&dir).len(), 2);
        assert_eq!(list_recordings(&dir.join("não existe")), vec![]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rename_file_never_overwrites() {
        let dir = temp_dir();
        fs::write(dir.join("a.m4a"), "a").unwrap();
        fs::write(dir.join("b.m4a"), "b").unwrap();
        rename_file(&dir, "a.m4a", "c.m4a").unwrap();
        assert_eq!(fs::read_to_string(dir.join("c.m4a")).unwrap(), "a");
        assert!(rename_file(&dir, "c.m4a", "b.m4a").is_err());
        assert_eq!(fs::read_to_string(dir.join("b.m4a")).unwrap(), "b");
        assert!(rename_file(&dir, "c.m4a", "../fora.m4a").is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn delete_file_removes_it_and_tolerates_missing() {
        let dir = temp_dir();
        fs::write(dir.join("a.m4a"), "a").unwrap();
        delete_file(&dir, "a.m4a").unwrap();
        assert!(!dir.join("a.m4a").exists());
        delete_file(&dir, "a.m4a").unwrap();
        assert!(delete_file(&dir, "../x.m4a").is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
