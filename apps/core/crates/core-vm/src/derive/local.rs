use crate::entities::parse_ms;

pub trait Zone {
    fn offset_min(&self, utc_ms: i64) -> i32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FixedZone(pub i32);

impl Zone for FixedZone {
    fn offset_min(&self, _utc_ms: i64) -> i32 {
        self.0
    }
}

impl<F: Fn(i64) -> i32> Zone for F {
    fn offset_min(&self, utc_ms: i64) -> i32 {
        self(utc_ms)
    }
}

pub(crate) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub(crate) fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn format_day(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn local_days(utc_ms: i64, zone: &dyn Zone) -> i64 {
    (utc_ms + i64::from(zone.offset_min(utc_ms)) * 60_000).div_euclid(86_400_000)
}

pub fn day_key(utc_ms: i64, zone: &dyn Zone) -> String {
    format_day(local_days(utc_ms, zone))
}

pub fn local_day_of(iso: &str, zone: &dyn Zone) -> Option<String> {
    let ms = parse_ms(iso);
    ms.is_finite().then(|| day_key(ms as i64, zone))
}

pub fn start_of_day(utc_ms: i64, zone: &dyn Zone) -> i64 {
    let midnight = local_days(utc_ms, zone) * 86_400_000;
    let guess = midnight - i64::from(zone.offset_min(utc_ms)) * 60_000;
    midnight - i64::from(zone.offset_min(guess)) * 60_000
}

pub fn parse_day(day: &str) -> Option<i64> {
    let mut it = day.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some(days_from_civil(y, 1, 1) + month_offset(y, m) + d - 1)
}

fn month_offset(y: i64, m: i64) -> i64 {
    let years = (m - 1).div_euclid(12);
    let month = (m - 1).rem_euclid(12) + 1;
    days_from_civil(y + years, month, 1) - days_from_civil(y, 1, 1)
}

pub fn shift_day(day: &str, delta: i64) -> String {
    match parse_day(day) {
        Some(d) => format_day(d + delta),
        None => day.to_string(),
    }
}

pub fn parse_opt(iso: Option<&str>) -> Option<i64> {
    let n = parse_ms(iso?);
    n.is_finite().then_some(n as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_round_trip_and_shift() {
        for d in [-1_000_000, -1, 0, 1, 20_000, 2_000_000] {
            let (y, m, dd) = civil_from_days(d);
            assert_eq!(days_from_civil(y, m, dd), d);
        }
        assert_eq!(shift_day("2026-11-02", -3), "2026-10-30");
        assert_eq!(shift_day("2024-03-01", -1), "2024-02-29");
        assert_eq!(shift_day("2026-12-31", 1), "2027-01-01");
        assert_eq!(day_key(0, &FixedZone(-60)), "1969-12-31");
        assert_eq!(start_of_day(3_600_000 * 30, &FixedZone(0)), 86_400_000);
    }
}
