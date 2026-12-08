//! Durações como o gravador mostra: "0:05", "12:30", "1:05:03".

/// Milissegundos → "m:ss" (ou "h:mm:ss" a partir de uma hora). Frações de
/// segundo são descartadas.
pub fn format_duration(ms: u64) -> String {
    let secs = ms / 1000;
    let (hours, minutes, seconds) = (secs / 3600, secs % 3600 / 60, secs % 60);
    match hours {
        0 => format!("{minutes}:{seconds:02}"),
        _ => format!("{hours}:{minutes:02}:{seconds:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_duration_under_an_hour() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(999), "0:00");
        assert_eq!(format_duration(5_000), "0:05");
        assert_eq!(format_duration(65_400), "1:05");
        assert_eq!(format_duration(750_000), "12:30");
        assert_eq!(format_duration(3_599_999), "59:59");
    }

    #[test]
    fn format_duration_with_hours() {
        assert_eq!(format_duration(3_600_000), "1:00:00");
        assert_eq!(format_duration(3_903_000), "1:05:03");
        assert_eq!(format_duration(36_000_000 + 61_000), "10:01:01");
    }
}
