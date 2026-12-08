//! O leitor do microfone para o medidor: roda o primeiro programa de
//! `build_meter_commands` que abrir e, numa thread, transforma cada 50 ms
//! de PCM no nível de 0 a 1 que a forma de onda desenha.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::level::{METER_RATE, build_meter_commands, parse_s16le, peak, to_meter};

/// 50 ms de amostras de 16 bits.
const CHUNK_BYTES: usize = (METER_RATE as usize / 20) * 2;

#[derive(Default)]
pub struct Meter {
    child: Option<Child>,
    level: Arc<AtomicU32>,
}

impl Meter {
    /// Começa a ler o microfone. Sem nenhum leitor instalado, o nível fica
    /// em zero (a gravação segue normalmente).
    pub fn start(&mut self) {
        self.stop();
        let Some(mut child) = build_meter_commands().into_iter().find_map(|c| spawn(c.program, &c.args)) else {
            eprintln!("mosaic-recorder: nenhum leitor de microfone para o medidor (pw-record, parec, arecord)");
            return;
        };
        let Some(mut out) = child.stdout.take() else { return };
        let level = Arc::clone(&self.level);
        std::thread::spawn(move || {
            let mut chunk = vec![0u8; CHUNK_BYTES];
            while out.read_exact(&mut chunk).is_ok() {
                let value = to_meter(peak(&parse_s16le(&chunk)));
                level.store(value.to_bits(), Ordering::Relaxed);
            }
        });
        self.child = Some(child);
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.level.store(0f32.to_bits(), Ordering::Relaxed);
    }

    /// O último nível lido, de 0 a 1.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.stop();
    }
}

fn spawn(program: &str, args: &[String]) -> Option<Child> {
    Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()
}
