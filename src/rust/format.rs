use crate::types::CashflowDirection;

pub fn format_thousands_dot(abs_amount: u64) -> String {
    let digits = abs_amount.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

pub fn format_idr(amount: i64, with_prefix: bool) -> String {
    let abs = amount.unsigned_abs();
    let formatted = format_thousands_dot(abs);
    if with_prefix {
        if amount < 0 {
            format!("-Rp {formatted}")
        } else {
            format!("Rp {formatted}")
        }
    } else if amount < 0 {
        format!("-{formatted}")
    } else {
        formatted
    }
}

pub fn format_signed_idr(amount: i64, direction: CashflowDirection) -> String {
    let sign = match direction {
        CashflowDirection::In => "+",
        CashflowDirection::Out => "-",
    };
    let abs = amount.unsigned_abs();
    format!("{sign}Rp {}", format_thousands_dot(abs))
}

pub fn format_compact_idr(amount: i64) -> String {
    let abs = amount.unsigned_abs();
    if abs >= 1_000_000_000 {
        format!("{:.1}M", amount as f64 / 1_000_000_000.0)
    } else if abs >= 1_000_000 {
        format!("{:.1}jt", amount as f64 / 1_000_000.0)
    } else if abs >= 1_000 {
        format!("{:.0}rb", amount as f64 / 1_000.0)
    } else {
        format_idr(amount, false)
    }
}

pub fn format_pnl_percent(pct: f64) -> String {
    if pct >= 0.0 {
        format!("+{pct:.2}%")
    } else {
        format!("{pct:.2}%")
    }
}

pub fn now_unix_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Converts Unix epoch seconds (UTC) into `(year, month 1..=12, day 1..=31)`.
/// Uses Howard Hinnant's civil-from-days algorithm (stdlib-only, exact).
pub fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    (year, m as u32, d as u32)
}

/// Inverse of `civil_from_days`: returns days since 1970-01-01.
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

pub fn month_short_id(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "Mei",
        6 => "Jun",
        7 => "Jul",
        8 => "Agu",
        9 => "Sep",
        10 => "Okt",
        11 => "Nov",
        12 => "Des",
        _ => "?",
    }
}

pub fn format_date_short(ms: i64) -> String {
    let total_secs = ms.div_euclid(1_000);
    let days = total_secs.div_euclid(86_400);
    let (_y, m, d) = civil_from_days(days);
    format!("{d:02} {}", month_short_id(m))
}

pub fn format_datetime_short(ms: i64) -> String {
    // WIB (+07:00) offset for local display parity when OS tz isn't linked
    // ponytail: fixed +7h offset; replace with jiff/chrono only if multi-TZ becomes a requirement.
    let local_ms = ms + 7 * 3_600_000;
    let secs = local_ms.div_euclid(1_000);
    let days = secs.div_euclid(86_400);
    let day_sec = secs.rem_euclid(86_400);
    let hour = day_sec / 3_600;
    let min = (day_sec % 3_600) / 60;
    let (y, m, d) = civil_from_days(days);
    format!("{d:02} {} {y} {hour:02}:{min:02}", month_short_id(m))
}

pub fn format_iso_utc(ms: i64) -> String {
    let secs = ms.div_euclid(1_000);
    let days = secs.div_euclid(86_400);
    let day_sec = secs.rem_euclid(86_400);
    let hour = day_sec / 3_600;
    let min = (day_sec % 3_600) / 60;
    let sec = day_sec % 60;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{min:02}:{sec:02}.000Z")
}

const WIB_OFFSET_MS: i64 = 7 * 3_600_000;

fn local_parts(ms: i64) -> (i64, u32, u32, u32, u32) {
    let local_secs = (ms + WIB_OFFSET_MS).div_euclid(1_000);
    let days = local_secs.div_euclid(86_400);
    let day_sec = local_secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    (y, m, d, (day_sec / 3_600) as u32, ((day_sec % 3_600) / 60) as u32)
}

pub fn format_datetime_input_wib(ms: i64) -> String {
    let (y, m, d, hour, min) = local_parts(ms);
    format!("{y:04}-{m:02}-{d:02} {hour:02}:{min:02}")
}

pub fn parse_datetime_input_wib(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() < 16 {
        return None;
    }
    let digits: Vec<u32> = bytes
        .iter()
        .filter(|b| b.is_ascii_digit())
        .map(|b| (b - b'0') as u32)
        .collect();
    if digits.len() < 12 {
        return None;
    }
    let (y, mo, d, h, mi) = (
        digits[0] * 1000 + digits[1] * 100 + digits[2] * 10 + digits[3],
        digits[4] * 10 + digits[5],
        digits[6] * 10 + digits[7],
        digits[8] * 10 + digits[9],
        digits[10] * 10 + digits[11],
    );
    if !(1..=12).contains(&mo) || h > 23 || mi > 59 || d == 0 || d > days_in_month(y, mo) {
        return None;
    }
    let days = days_from_civil(y as i64, mo, d);
    let utc_ms = days * 86_400_000 + (h as i64 * 3_600 + mi as i64 * 60) * 1_000 - WIB_OFFSET_MS;
    Some(utc_ms)
}

pub fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            if leap { 29 } else { 28 }
        }
        _ => 0,
    }
}

const WEEKDAYS_ID: [&str; 7] = ["Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu"];
const MONTHS_ID: [&str; 12] = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni",
    "Juli", "Agustus", "September", "Oktober", "November", "Desember",
];

pub fn weekday_id(ms: i64) -> &'static str {
    let local_days = (ms + WIB_OFFSET_MS).div_euclid(86_400_000);
    let idx = (local_days + 4).rem_euclid(7) as usize;
    WEEKDAYS_ID[idx]
}

pub fn format_long_date_id(ms: i64) -> String {
    let (y, m, d, _, _) = local_parts(ms);
    format!("{}, {} {} {}", weekday_id(ms), d, MONTHS_ID[(m - 1) as usize], y)
}

pub fn format_time_hm_wib(ms: i64) -> String {
    let (_, _, _, h, mi) = local_parts(ms);
    format!("{h:02}:{mi:02}")
}

pub fn format_date_iso_wib(ms: i64) -> String {
    let (y, m, d, _, _) = local_parts(ms);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn format_date_axis(ms: i64) -> String {
    let (_, m, d, _, _) = local_parts(ms);
    format!("{} {}", d, month_short_id(m))
}

pub fn format_date_short_with_year(ms: i64) -> String {
    let (y, m, d, _, _) = local_parts(ms);
    format!("{d:02} {} {y}", month_short_id(m))
}

pub fn format_compact_axis(amount: i64) -> String {
    let abs = amount.unsigned_abs();
    let sign = if amount < 0 { "-" } else { "" };
    if abs >= 1_000_000_000 {
        format!("{sign}{:.1}M", abs as f64 / 1_000_000_000.0)
    } else if abs >= 1_000_000 {
        format!("{sign}{:.1}jt", abs as f64 / 1_000_000.0)
    } else if abs >= 1_000 {
        format!("{sign}{:.0}rb", abs as f64 / 1_000.0)
    } else {
        format!("{sign}{abs}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_idr_and_signed() {
        assert_eq!(format_idr(1_250_000, true), "Rp 1.250.000");
        assert_eq!(format_idr(0, true), "Rp 0");
        assert_eq!(format_idr(-50_000, true), "-Rp 50.000");
        assert_eq!(format_signed_idr(25_000, CashflowDirection::In), "+Rp 25.000");
        assert_eq!(format_signed_idr(25_000, CashflowDirection::Out), "-Rp 25.000");
    }

    #[test]
    fn civil_roundtrip_matches_epoch() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(days_from_civil(2026, 11, 24), 20_781);
        assert_eq!(civil_from_days(20_781), (2026, 11, 24));
    }

    #[test]
    fn datetime_input_wib_roundtrips_and_rejects_invalid() {
        let ms = parse_datetime_input_wib("2026-11-24 14:05").expect("valid datetime");
        assert_eq!(format_datetime_input_wib(ms), "2026-11-24 14:05");
        assert_eq!(format_datetime_input_wib(0), "1970-01-01 07:00");
        assert!(parse_datetime_input_wib("2026-02-30 10:00").is_none());
        assert!(parse_datetime_input_wib("2026-11-24 25:00").is_none());
        assert!(parse_datetime_input_wib("bukan tanggal").is_none());
    }
}
