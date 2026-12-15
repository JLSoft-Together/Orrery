use core_store::extra::UsageHeatmap;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct HeatPeak {
    pub weekday: usize,
    pub hour: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HeatGrid {
    pub rows: Vec<Vec<f64>>,
    pub max: f64,
    pub total: f64,
    pub peak: Option<HeatPeak>,
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn weekday_of(day: &str) -> Option<usize> {
    let mut it = day.split('-').map(|p| p.trim().parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let sunday_first = (days_from_civil(y, m, d) + 4).rem_euclid(7);
    Some(((sunday_first + 6) % 7) as usize)
}

pub fn heat_grid(h: Option<&UsageHeatmap>) -> HeatGrid {
    let mut rows = vec![vec![0.0_f64; 24]; 7];
    let mut total = 0.0;
    for day in h.map_or(&[][..], |h| h.days.as_slice()) {
        let Some(w) = weekday_of(&day.day) else { continue };
        for (hour, n) in day.hours.iter().enumerate() {
            if hour > 23 || *n == 0 {
                continue;
            }
            rows[w][hour] += *n as f64;
            total += *n as f64;
        }
    }
    let mut max = 0.0;
    let mut peak = None;
    for (weekday, row) in rows.iter().enumerate() {
        for (hour, n) in row.iter().enumerate() {
            if *n > max {
                max = *n;
                peak = Some(HeatPeak { weekday, hour });
            }
        }
    }
    HeatGrid { rows, max, total, peak }
}

pub fn heat_level(n: f64, max: f64) -> u8 {
    if n <= 0.0 || max <= 0.0 {
        0
    } else {
        ((n / max * 4.0).ceil() as u8).min(4)
    }
}
