pub type Offset<'a> = &'a dyn Fn(i64) -> i32;

pub const DAY_MS: f64 = 86_400_000.0;

pub fn civil_days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

pub fn month_len(y: i64, m: i64) -> i64 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub fn local_to_utc(local_ms: i64, off: Offset) -> i64 {
    let first = local_ms - i64::from(off(local_ms)) * 60_000;
    local_ms - i64::from(off(first)) * 60_000
}

pub struct LocalParts {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub rest_ms: i64,
}

pub fn local_parts(utc_ms: i64, off: Offset) -> LocalParts {
    let local = utc_ms + i64::from(off(utc_ms)) * 60_000;
    let days = local.div_euclid(86_400_000);
    let (year, month, day) = civil_from_days(days);
    LocalParts { year, month, day, rest_ms: local.rem_euclid(86_400_000) }
}

pub fn local_midnight(y: i64, m: i64, d: i64, off: Offset) -> i64 {
    let months = y * 12 + (m - 1);
    let (yy, mm) = (months.div_euclid(12), months.rem_euclid(12) + 1);
    local_to_utc((civil_days(yy, mm, 1) + d - 1) * 86_400_000, off)
}
