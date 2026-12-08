//! Nomes dos arquivos de gravação: "Gravação.m4a", "Gravação (2).m4a"… e
//! os nomes que o usuário dá ao renomear.

/// O nome de uma gravação nova, antes do número.
pub const BASE_NAME: &str = "Gravação";
/// Tamanho máximo de um nome (em caracteres, sem a extensão).
const MAX_NAME: usize = 100;

/// O primeiro nome livre para uma gravação nova com a extensão `ext`
/// ("m4a"). Um nome está ocupado se já existe com qualquer extensão.
pub fn next_recording_name(existing: &[String], ext: &str) -> String {
    let taken: Vec<String> = existing.iter().map(|f| stem_key(f)).collect();
    first_free(BASE_NAME, ext, &taken)
}

/// O nome digitado, pronto para virar arquivo: sem "/", sem caracteres de
/// controle, sem ponto no começo, aparado. `None` se não sobrou nada.
pub fn sanitize_name(input: &str) -> Option<String> {
    let cleaned: String = input.chars().map(clean_char).collect();
    let flat = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = flat.trim_start_matches('.').trim().chars().take(MAX_NAME).collect();
    let name = name.trim_end().to_string();
    (!name.is_empty()).then_some(name)
}

/// O novo nome do arquivo `current` renomeado para `name` (a extensão
/// fica). Se outro arquivo já tem esse nome, ganha " (2)", " (3)"…
/// `None` se o nome não serve.
pub fn build_rename(existing: &[String], current: &str, name: &str) -> Option<String> {
    let name = sanitize_name(name)?;
    let taken: Vec<String> = existing.iter().filter(|f| f.as_str() != current).map(|f| stem_key(f)).collect();
    Some(first_free(&name, extension_of(current), &taken))
}

/// O nome sem a extensão, em minúsculas, para comparar.
fn stem_key(file: &str) -> String {
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    stem.to_lowercase()
}

fn extension_of(file: &str) -> &str {
    file.rsplit_once('.').map_or("", |(_, ext)| ext)
}

/// "Nome.ext", "Nome (2).ext"…: o primeiro cuja base não está em `taken`.
fn first_free(base: &str, ext: &str, taken: &[String]) -> String {
    let with_ext = |stem: String| match ext.is_empty() {
        true => stem,
        false => format!("{stem}.{ext}"),
    };
    (1..)
        .map(|n| match n {
            1 => base.to_string(),
            n => format!("{base} ({n})"),
        })
        .find(|stem| !taken.contains(&stem.to_lowercase()))
        .map(with_ext)
        .unwrap_or_default()
}

fn clean_char(c: char) -> char {
    match c {
        '/' | '\\' => '-',
        c if c.is_control() => ' ',
        c => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn next_recording_name_starts_plain_then_numbers() {
        assert_eq!(next_recording_name(&[], "m4a"), "Gravação.m4a");
        assert_eq!(next_recording_name(&names(&["Gravação.m4a"]), "m4a"), "Gravação (2).m4a");
        assert_eq!(next_recording_name(&names(&["Gravação.m4a", "Gravação (2).ogg"]), "m4a"), "Gravação (3).m4a");
    }

    #[test]
    fn next_recording_name_fills_gaps_and_ignores_case() {
        assert_eq!(next_recording_name(&names(&["Gravação.m4a", "Gravação (3).m4a"]), "ogg"), "Gravação (2).ogg");
        assert_eq!(next_recording_name(&names(&["GRAVAÇÃO.M4A"]), "m4a"), "Gravação (2).m4a");
        assert_eq!(next_recording_name(&names(&["Reunião.m4a"]), "m4a"), "Gravação.m4a");
    }

    #[test]
    fn sanitize_name_cleans_what_the_user_typed() {
        assert_eq!(sanitize_name("  Reunião de pauta  "), Some("Reunião de pauta".into()));
        assert_eq!(sanitize_name("a/b\\c"), Some("a-b-c".into()));
        assert_eq!(sanitize_name("..oculto"), Some("oculto".into()));
        assert_eq!(sanitize_name("linha\nquebrada\t"), Some("linha quebrada".into()));
        assert_eq!(sanitize_name("   "), None);
        assert_eq!(sanitize_name("..."), None);
        assert_eq!(sanitize_name(&"é".repeat(150)).map(|n| n.chars().count()), Some(100));
    }

    #[test]
    fn build_rename_keeps_the_extension() {
        let existing = names(&["Gravação.m4a", "Aula.ogg"]);
        assert_eq!(build_rename(&existing, "Gravação.m4a", "Reunião"), Some("Reunião.m4a".into()));
        assert_eq!(build_rename(&existing, "Gravação.m4a", " Gravação "), Some("Gravação.m4a".into()));
        assert_eq!(build_rename(&existing, "Gravação.m4a", "  "), None);
    }

    #[test]
    fn build_rename_avoids_other_files() {
        let existing = names(&["Gravação.m4a", "Aula.ogg", "Aula (2).m4a"]);
        assert_eq!(build_rename(&existing, "Gravação.m4a", "aula"), Some("aula (3).m4a".into()));
    }
}
