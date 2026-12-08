//! `Recordings` QML element: a lista de gravações como JSON e as ações
//! (onde gravar, terminar com as marcas, renomear, excluir, compartilhar)
//! e o medidor de nível da forma de onda.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// [{file, title, url, created, duration_ms, marks}], mais nova primeiro.
        #[qproperty(QString, recordings_json)]
        #[qproperty(bool, demo)]
        type Recordings = super::RecordingsRust;

        /// Relê a pasta (o app voltou para a frente).
        #[qinvokable]
        fn refresh(self: Pin<&mut Recordings>);

        /// Caminho da próxima gravação com a extensão `ext` ("m4a", "ogg");
        /// "" (e `failed`) se a pasta não pôde ser criada.
        #[qinvokable]
        fn next_path(self: Pin<&mut Recordings>, ext: &QString) -> QString;

        /// A gravação em `path` terminou; `marks`: lista JSON de instantes
        /// (ms). `duration_ms` só vale no modo demo.
        #[qinvokable]
        fn finish(self: Pin<&mut Recordings>, path: &QString, duration_ms: i64, marks: &QString);

        /// Devolve o novo nome do arquivo ("" se não deu).
        #[qinvokable]
        fn rename(self: Pin<&mut Recordings>, file: &QString, name: &QString) -> QString;

        #[qinvokable]
        fn remove(self: Pin<&mut Recordings>, file: &QString);

        /// Email (xdg-email) com a gravação anexada.
        #[qinvokable]
        fn share(self: Pin<&mut Recordings>, file: &QString);

        /// Uma gravação da lista; "{}" se não existir.
        #[qinvokable]
        fn find(self: &Recordings, file: &QString) -> QString;

        /// "0:05", "12:30", "1:05:03".
        #[qinvokable]
        fn format_duration(self: &Recordings, ms: i64) -> QString;

        #[qinvokable]
        fn start_meter(self: Pin<&mut Recordings>);

        #[qinvokable]
        fn stop_meter(self: Pin<&mut Recordings>);

        /// Nível do microfone de 0 a 1 (no modo demo, de mentira, pelo
        /// tempo de gravação `elapsed_ms`).
        #[qinvokable]
        fn level(self: &Recordings, elapsed_ms: i64) -> f64;

        /// Algo que o usuário pediu não deu certo; `message` vai para a tela.
        #[qsignal]
        fn failed(self: Pin<&mut Recordings>, message: &QString);
    }

    impl cxx_qt::Initialize for Recordings {}
}

use core::pin::Pin;
use std::path::PathBuf;
use std::process::Command;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::duration::format_duration;
use crate::level::demo_level;
use crate::meter::Meter;
use crate::share::{Launch, build_share};
use crate::store::{self, Store};

const FOLDER_FAILED: &str = "Não foi possível criar a pasta Gravações.";
const SAVE_FAILED: &str = "Não foi possível salvar as marcas.";
const RENAME_FAILED: &str = "Não foi possível renomear a gravação.";
const DELETE_FAILED: &str = "Não foi possível excluir a gravação.";

#[derive(Default)]
pub struct RecordingsRust {
    recordings_json: QString,
    demo: bool,
    store: Store,
    meter: Meter,
}

fn qstring(text: &str) -> QString {
    QString::from(text)
}

fn non_negative(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

impl cxx_qt::Initialize for qobject::Recordings {
    fn initialize(mut self: Pin<&mut Self>) {
        let demo = std::env::var("MOSAIC_RECORDER_DEMO").as_deref() == Ok("1");
        self.as_mut().rust_mut().store = Store::open(demo);
        self.as_mut().set_demo(demo);
        self.publish();
    }
}

impl qobject::Recordings {
    fn publish(mut self: Pin<&mut Self>) {
        let json = serde_json::to_string(&self.store.recordings).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_recordings_json(qstring(&json));
    }

    /// Avisa a tela e deixa o detalhe no log.
    fn fail(mut self: Pin<&mut Self>, message: &str, detail: impl std::fmt::Display) {
        eprintln!("mosaic-recorder: {detail}");
        self.as_mut().failed(&qstring(message));
    }

    fn refresh(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().store.refresh();
        self.publish();
    }

    fn next_path(mut self: Pin<&mut Self>, ext: &QString) -> QString {
        match self.store.next_path(&ext.to_string()) {
            Ok(path) => qstring(&path.to_string_lossy()),
            Err(e) => {
                let detail = format!("{}: {e}", self.store.dir().display());
                self.as_mut().fail(FOLDER_FAILED, detail);
                QString::default()
            }
        }
    }

    fn finish(mut self: Pin<&mut Self>, path: &QString, duration_ms: i64, marks: &QString) {
        let path = path.to_string();
        let path = PathBuf::from(path.strip_prefix("file://").unwrap_or(&path));
        let marks: Vec<u64> = serde_json::from_str(&marks.to_string()).unwrap_or_default();
        let result = self.as_mut().rust_mut().store.finish(&path, non_negative(duration_ms), &marks, store::now());
        if let Err(e) = result {
            self.as_mut().fail(SAVE_FAILED, format!("{}: {e}", path.display()));
        }
        self.publish();
    }

    fn rename(mut self: Pin<&mut Self>, file: &QString, name: &QString) -> QString {
        let file = file.to_string();
        let result = self.as_mut().rust_mut().store.rename(&file, &name.to_string());
        self.as_mut().publish();
        match result {
            Ok(new_file) => qstring(&new_file),
            Err(e) => {
                self.as_mut().fail(RENAME_FAILED, format!("{file}: {e}"));
                QString::default()
            }
        }
    }

    fn remove(mut self: Pin<&mut Self>, file: &QString) {
        let file = file.to_string();
        let result = self.as_mut().rust_mut().store.delete(&file);
        self.as_mut().publish();
        if let Err(e) = result {
            self.as_mut().fail(DELETE_FAILED, format!("{file}: {e}"));
        }
    }

    /// Abre o outro programa sem esperar por ele; o processo é recolhido
    /// numa thread.
    fn run(mut self: Pin<&mut Self>, launch: Launch) {
        match Command::new(launch.program).args(&launch.args).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
            }
            Err(e) => self.as_mut().fail(launch.failure, format!("{}: {e}", launch.program)),
        }
    }

    fn share(self: Pin<&mut Self>, file: &QString) {
        let file = file.to_string();
        let Some(recording) = self.store.recordings.iter().find(|r| r.file == file) else { return };
        let Some(path) = self.store.path_of(&file) else { return };
        let launch = build_share(&path, &recording.title);
        self.run(launch);
    }

    fn find(&self, file: &QString) -> QString {
        let file = file.to_string();
        let found = self.store.recordings.iter().find(|r| r.file == file);
        let json = found.and_then(|r| serde_json::to_string(r).ok()).unwrap_or_else(|| "{}".into());
        qstring(&json)
    }

    fn format_duration(&self, ms: i64) -> QString {
        qstring(&format_duration(non_negative(ms)))
    }

    fn start_meter(mut self: Pin<&mut Self>) {
        if self.store.is_demo() {
            return;
        }
        self.as_mut().rust_mut().meter.start();
    }

    fn stop_meter(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().meter.stop();
    }

    fn level(&self, elapsed_ms: i64) -> f64 {
        let level = match self.store.is_demo() {
            true => demo_level(non_negative(elapsed_ms)),
            false => self.meter.level(),
        };
        f64::from(level)
    }
}
