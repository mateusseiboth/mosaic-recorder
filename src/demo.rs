//! Gravações inventadas para o modo demo (`MOSAIC_RECORDER_DEMO=1`): nada
//! é lido, gravado nem tocado.

use crate::library::Recording;

/// As gravações do demo, com datas relativas a `now`.
pub fn demo_recordings(now: i64) -> Vec<Recording> {
    vec![
        build("Reunião de pauta.m4a", 25 * MINUTE, 754_000, &[95_000, 312_000, 640_000], now),
        build("Gravação (3).m4a", 3 * HOUR, 12_000, &[], now),
        build("Ideia de música.m4a", DAY + 2 * HOUR, 83_000, &[41_000], now),
        build("Gravação (2).m4a", DAY + 5 * HOUR, 5_000, &[], now),
        build("Aula de violão.m4a", 3 * DAY, 3_903_000, &[600_000, 1_800_000], now),
        build("Gravação.m4a", 9 * DAY, 47_000, &[], now),
    ]
}

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

fn build(file: &str, age: i64, duration_ms: u64, marks: &[u64], now: i64) -> Recording {
    Recording {
        file: file.to_string(),
        title: crate::library::title_of(file),
        url: String::new(),
        created: now - age,
        duration_ms,
        marks: marks.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_recordings_are_valid_and_unique() {
        let list = demo_recordings(1_796_650_200);
        assert!(list.len() >= 5);
        let mut files: Vec<&str> = list.iter().map(|r| r.file.as_str()).collect();
        files.sort_unstable();
        files.dedup();
        assert_eq!(files.len(), list.len());
        assert!(list.windows(2).all(|w| w[0].created >= w[1].created));
        assert!(list.iter().all(|r| r.url.is_empty() && r.duration_ms > 0));
        assert!(list.iter().any(|r| !r.marks.is_empty()));
        assert!(list.iter().any(|r| r.duration_ms >= 3_600_000));
        assert!(list.iter().all(|r| r.marks.iter().all(|m| *m <= r.duration_ms)));
    }
}
