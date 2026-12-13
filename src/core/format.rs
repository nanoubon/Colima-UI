/// Parses IEC/SI byte strings such as `"48.5MiB"`, `"7.77GiB"`, `"12.3MB"`, `"840B"`.
pub struct ByteSizeParser;

impl ByteSizeParser {
    const UNIT_MULTIPLIERS: &'static [(&'static str, f64)] = &[
        ("tib", 1024.0 * 1024.0 * 1024.0 * 1024.0),
        ("gib", 1024.0 * 1024.0 * 1024.0),
        ("mib", 1024.0 * 1024.0),
        ("kib", 1024.0),
        ("tb", 1000.0 * 1000.0 * 1000.0 * 1000.0),
        ("gb", 1000.0 * 1000.0 * 1000.0),
        ("mb", 1000.0 * 1000.0),
        ("kb", 1000.0),
        ("b", 1.0),
    ];

    pub fn parse_bytes(raw: &str) -> Option<i64> {
        let trimmed = raw.trim().to_ascii_lowercase();
        if trimmed.is_empty() || trimmed == "--" {
            return None;
        }

        for (suffix, multiplier) in Self::UNIT_MULTIPLIERS {
            if let Some(number_part) = trimmed.strip_suffix(suffix) {
                let number_part = number_part.trim();
                if let Ok(value) = number_part.parse::<f64>()
                    && value.is_finite()
                    && value >= 0.0
                {
                    return Some((value * multiplier).round() as i64);
                }
                return None;
            }
        }

        if let Ok(value) = trimmed.parse::<f64>()
            && value.is_finite()
            && value >= 0.0
        {
            return Some(value.round() as i64);
        }

        None
    }
}

/// Formats a byte count using binary IEC units matching Swift's `.formatted(.byteCount(style: .binary))`.
pub fn format_bytes_binary(bytes: i64) -> String {
    if bytes <= 0 {
        return "0 B".to_string();
    }
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    const TIB: f64 = GIB * 1024.0;

    let b = bytes as f64;
    if b >= TIB {
        format_clean(b / TIB, "TiB")
    } else if b >= GIB {
        format_clean(b / GIB, "GiB")
    } else if b >= MIB {
        format_clean(b / MIB, "MiB")
    } else if b >= KIB {
        format_clean(b / KIB, "KiB")
    } else {
        format!("{bytes} B")
    }
}

/// Formats a byte count using decimal SI units matching Swift's `ByteCountFormatter(countStyle: .file)`.
pub fn format_bytes_decimal(bytes: i64) -> String {
    if bytes <= 0 {
        return "Zero KB".to_string();
    }
    const KB: f64 = 1000.0;
    const MB: f64 = KB * 1000.0;
    const GB: f64 = MB * 1000.0;
    const TB: f64 = GB * 1000.0;

    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{} KB", (b / KB).round() as i64)
    } else {
        format!("{bytes} bytes")
    }
}

fn format_clean(value: f64, unit: &str) -> String {
    let rounded_two = (value * 100.0).round() / 100.0;
    if (rounded_two - rounded_two.round()).abs() < 0.005 {
        format!("{} {unit}", rounded_two.round() as i64)
    } else if ((rounded_two * 10.0) - (rounded_two * 10.0).round()).abs() < 0.05 {
        format!("{:.1} {unit}", rounded_two)
    } else {
        format!("{:.2} {unit}", rounded_two)
    }
}
