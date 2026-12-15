fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn digits(s: &str, a: usize, z: usize) -> Option<i64> {
    let part = s.get(a..z)?;
    if part.bytes().all(|b| b.is_ascii_digit()) {
        part.parse().ok()
    } else {
        None
    }
}

fn zone_offset_ms(rest: &str) -> Option<i64> {
    match rest.as_bytes().first() {
        None | Some(b'Z') if rest.len() <= 1 => Some(0),
        Some(&sign @ (b'+' | b'-')) if rest.len() == 6 && rest.as_bytes()[3] == b':' => {
            let h = digits(rest, 1, 3)?;
            let m = digits(rest, 4, 6)?;
            let v = (h * 60 + m) * 60_000;
            Some(if sign == b'+' { v } else { -v })
        }
        _ => None,
    }
}

fn parse(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let (y, mo, d) = (digits(s, 0, 4)?, digits(s, 5, 7)?, digits(s, 8, 10)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return None;
    }
    let day_ms = days_from_civil(y, mo, d) * 86_400_000;
    if b.len() == 10 {
        return Some(day_ms);
    }
    if b.len() < 16 || b[10] != b'T' || b[13] != b':' {
        return None;
    }
    let (h, mi) = (digits(s, 11, 13)?, digits(s, 14, 16)?);
    let mut at = 16;
    let mut sec = 0;
    let mut ms = 0;
    if b.get(at) == Some(&b':') {
        sec = digits(s, 17, 19)?;
        at = 19;
        if b.get(at) == Some(&b'.') {
            let end = s[at + 1..].find(|c: char| !c.is_ascii_digit()).map_or(s.len(), |i| at + 1 + i);
            let frac = s.get(at + 1..end)?;
            if frac.is_empty() {
                return None;
            }
            let padded: String = frac.chars().chain("000".chars()).take(3).collect();
            ms = padded.parse::<i64>().ok()?;
            at = end;
        }
    }
    if h > 24 || mi > 59 || sec > 59 {
        return None;
    }
    let offset = zone_offset_ms(&s[at..])?;
    Some(day_ms + ((h * 60 + mi) * 60 + sec) * 1000 + ms - offset)
}

pub fn parse_ms(s: &str) -> f64 {
    parse(s).map_or(f64::NAN, |v| v as f64)
}

#[cfg(test)]
mod tests {
    use super::parse_ms;

    #[test]
    fn reads_iso_strings_like_date_parse() {
        assert_eq!(parse_ms("2026-10-07T09:46:45.292Z"), 1_791_366_405_292.0);
        assert_eq!(parse_ms("2027-01-15T08:00:00.000Z"), 1_800_000_000_000.0);
        assert_eq!(parse_ms("2027-01-15T08:00:00Z"), 1_800_000_000_000.0);
        assert_eq!(parse_ms("2027-01-15T15:00:00+07:00"), 1_800_000_000_000.0);
        assert_eq!(parse_ms("2027-01-15"), 1_799_971_200_000.0);
        assert!(parse_ms("").is_nan());
        assert!(parse_ms("x").is_nan());
        assert!(parse_ms("2027-13-15T08:00:00Z").is_nan());
    }
}
