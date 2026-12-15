use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeatGrid {
    pub rows: [[u64; 24]; 7],
    pub max: u64,
    pub total: u64,
    pub peak: Option<(usize, usize)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeatDay {
    pub day: String,
    pub hours: Vec<u64>,
}

impl HeatGrid {
    pub fn add(&mut self, weekday: usize, hour: usize, n: u64) {
        if weekday > 6 || hour > 23 || n == 0 {
            return;
        }
        self.rows[weekday][hour] += n;
        self.total += n;
    }

    fn finish(mut self) -> Self {
        for (weekday, row) in self.rows.iter().enumerate() {
            for (hour, &n) in row.iter().enumerate() {
                if n > self.max {
                    self.max = n;
                    self.peak = Some((weekday, hour));
                }
            }
        }
        self
    }
}

pub fn heat_grid(days: &[HeatDay]) -> HeatGrid {
    let mut grid = HeatGrid::default();
    for d in days {
        let Ok(date) = d.day.parse::<Date>() else { continue };
        let weekday = date.weekday().to_monday_zero_offset() as usize;
        for (hour, &n) in d.hours.iter().enumerate() {
            grid.add(weekday, hour, n);
        }
    }
    grid.finish()
}

pub fn heat_grid_from_timestamps(seconds: &[i64], tz: &TimeZone) -> HeatGrid {
    let mut grid = HeatGrid::default();
    for &s in seconds {
        let Ok(ts) = Timestamp::from_second(s) else { continue };
        let z = ts.to_zoned(tz.clone());
        grid.add(z.weekday().to_monday_zero_offset() as usize, z.hour() as usize, 1);
    }
    grid.finish()
}

pub fn heat_level(n: u64, max: u64) -> u8 {
    if n == 0 || max == 0 {
        return 0;
    }
    ((n * 4).div_ceil(max)).min(4) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hours(h: usize, n: u64) -> Vec<u64> {
        (0..24).map(|i| if i == h { n } else { 0 }).collect()
    }

    #[test]
    fn folds_days_into_monday_first_weekdays_and_finds_peak() {
        let g = heat_grid(&[
            HeatDay { day: "2026-10-26".into(), hours: hours(9, 2) },
            HeatDay { day: "2026-11-02".into(), hours: hours(9, 3) },
            HeatDay { day: "2026-10-28".into(), hours: hours(14, 1) },
        ]);
        assert_eq!(g.rows[0][9], 5);
        assert_eq!(g.rows[2][14], 1);
        assert_eq!((g.max, g.total, g.peak), (5, 6, Some((0, 9))));
        let empty = heat_grid(&[]);
        assert_eq!((empty.total, empty.peak), (0, None));
    }

    #[test]
    fn ignores_bad_days_and_extra_hours() {
        let mut h = hours(3, 1);
        h.extend([9, 9]);
        let g = heat_grid(&[HeatDay { day: "nope".into(), hours: hours(1, 4) }, HeatDay { day: "2026-10-26".into(), hours: h }]);
        assert_eq!(g.total, 1);
    }

    #[test]
    fn levels_by_quartile() {
        let got: Vec<u8> = [0, 1, 3, 6, 10].iter().map(|&n| heat_level(n, 10)).collect();
        assert_eq!(got, vec![0, 1, 2, 3, 4]);
        assert_eq!(heat_level(5, 0), 0);
    }

    #[test]
    fn buckets_timestamps_in_zone() {
        let ts = "2026-10-26T20:30:00Z".parse::<Timestamp>().unwrap().as_second();
        let utc = heat_grid_from_timestamps(&[ts, ts + 60], &TimeZone::UTC);
        assert_eq!(utc.rows[0][20], 2);
        let g = heat_grid_from_timestamps(&[ts], &TimeZone::fixed(jiff::tz::offset(7)));
        assert_eq!(g.rows[1][3], 1);
    }
}
