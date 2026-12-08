//! "compartilhar": o email com a gravação anexada.
//!
//! `xdg-email --subject <nome> --attach <arquivo>`

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: &'static str,
    pub args: Vec<String>,
    /// Texto para o usuário se o programa não abrir.
    pub failure: &'static str,
}

pub fn build_share(path: &Path, title: &str) -> Launch {
    Launch {
        program: "xdg-email",
        args: vec!["--subject".into(), title.to_string(), "--attach".into(), path.to_string_lossy().into_owned()],
        failure: "Não foi possível abrir o email.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_share_attaches_the_file() {
        let launch = build_share(Path::new("/m/Gravações/Aula.m4a"), "Aula");
        assert_eq!(launch.program, "xdg-email");
        assert_eq!(launch.args, ["--subject", "Aula", "--attach", "/m/Gravações/Aula.m4a"]);
        assert!(!launch.failure.contains('—'));
    }
}
