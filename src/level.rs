//! Nível do microfone para a forma de onda ao vivo. O QtMultimedia grava
//! mas não entrega o nível da captura ao QML, então um segundo leitor do
//! microfone (`pw-record`, senão `parec`, senão `arecord`) manda PCM cru
//! (8 kHz, mono, 16 bits) e daqui sai um número de 0 a 1.

/// Taxa do leitor do medidor: pouco, só para o nível.
pub const METER_RATE: u32 = 8_000;
/// Abaixo disto (dBFS) a barra fica no chão.
const FLOOR_DB: f32 = -60.0;

/// Um programa que lê o microfone e escreve PCM s16le em stdout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeterCommand {
    pub program: &'static str,
    pub args: Vec<String>,
}

/// Os leitores, na ordem de preferência.
pub fn build_meter_commands() -> Vec<MeterCommand> {
    let rate = METER_RATE.to_string();
    let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    vec![
        MeterCommand { program: "pw-record", args: args(&["--rate", &rate, "--channels", "1", "--format", "s16", "-"]) },
        MeterCommand {
            program: "parec",
            args: args(&[&format!("--rate={rate}"), "--channels=1", "--format=s16le", "--raw"]),
        },
        MeterCommand { program: "arecord", args: args(&["-q", "-t", "raw", "-r", &rate, "-c", "1", "-f", "S16_LE"]) },
    ]
}

/// Bytes s16le → amostras (um byte sobrando no fim é ignorado).
pub fn parse_s16le(bytes: &[u8]) -> Vec<i16> {
    bytes.chunks_exact(2).map(|pair| i16::from_le_bytes([pair[0], pair[1]])).collect()
}

/// O pico das amostras, de 0 a 1.
pub fn peak(samples: &[i16]) -> f32 {
    let loudest = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    f32::from(loudest) / 32_768.0
}

/// Pico (0 a 1) → altura da barra (0 a 1) em escala de decibéis.
pub fn to_meter(peak: f32) -> f32 {
    if peak <= 0.0 {
        return 0.0;
    }
    let db = 20.0 * peak.log10();
    ((db - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0)
}

/// Nível de mentira para o modo demo: uma fala que sobe e desce, igual
/// para o mesmo instante.
pub fn demo_level(ms: u64) -> f32 {
    // Duas ondas lentas (frases e sílabas) e um pouco de "ruído" fixo.
    let t = ms as f32 / 1000.0;
    let phrase = (t * 0.9).sin() * 0.5 + 0.5;
    let syllable = (t * 7.3).sin().abs();
    let grain = ((ms / 60).wrapping_mul(2_654_435_761) % 1000) as f32 / 1000.0;
    (0.15 + 0.75 * phrase * syllable + 0.1 * grain).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meter_commands_try_pipewire_then_pulse_then_alsa() {
        let commands = build_meter_commands();
        let programs: Vec<&str> = commands.iter().map(|c| c.program).collect();
        assert_eq!(programs, ["pw-record", "parec", "arecord"]);
        assert_eq!(commands[0].args, ["--rate", "8000", "--channels", "1", "--format", "s16", "-"]);
        assert_eq!(commands[1].args, ["--rate=8000", "--channels=1", "--format=s16le", "--raw"]);
        assert_eq!(commands[2].args, ["-q", "-t", "raw", "-r", "8000", "-c", "1", "-f", "S16_LE"]);
    }

    #[test]
    fn parse_s16le_reads_little_endian() {
        assert_eq!(parse_s16le(&[0x01, 0x00, 0xff, 0x7f, 0x00, 0x80, 0x07]), vec![1, i16::MAX, i16::MIN]);
        assert_eq!(parse_s16le(&[]), Vec::<i16>::new());
    }

    #[test]
    fn peak_is_the_loudest_sample() {
        assert_eq!(peak(&[]), 0.0);
        assert_eq!(peak(&[0, 0]), 0.0);
        assert_eq!(peak(&[100, -16384, 50]), 0.5);
        assert_eq!(peak(&[i16::MIN]), 1.0);
    }

    #[test]
    fn to_meter_uses_decibels() {
        assert_eq!(to_meter(0.0), 0.0);
        assert_eq!(to_meter(1.0), 1.0);
        assert_eq!(to_meter(0.0005), 0.0);
        // -30 dBFS fica no meio.
        assert!((to_meter(0.031_622_8) - 0.5).abs() < 0.001);
        assert_eq!(to_meter(2.0), 1.0);
    }

    #[test]
    fn demo_level_stays_in_range_and_moves() {
        let levels: Vec<f32> = (0..200).map(|i| demo_level(i * 60)).collect();
        assert!(levels.iter().all(|l| (0.0..=1.0).contains(l)));
        assert!(levels.iter().any(|l| *l > 0.6));
        assert!(levels.iter().any(|l| *l < 0.3));
        assert_eq!(demo_level(1234), demo_level(1234));
    }
}
