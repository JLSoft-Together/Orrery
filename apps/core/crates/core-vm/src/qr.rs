#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    pub width: usize,
    pub cells: Vec<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QrRun {
    pub x: usize,
    pub y: usize,
    pub len: usize,
}

pub fn matrix(text: &str) -> Option<QrMatrix> {
    let (width, cells) = crate::qr_mask::encode(text.as_bytes())?;
    Some(QrMatrix { width, cells })
}

impl QrMatrix {
    pub fn dark(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.width && self.cells[y * self.width + x]
    }

    pub fn runs(&self) -> Vec<QrRun> {
        let mut out = Vec::new();
        for y in 0..self.width {
            let mut x = 0;
            while x < self.width {
                if !self.dark(x, y) {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < self.width && self.dark(x, y) {
                    x += 1;
                }
                out.push(QrRun { x: start, y, len: x - start });
            }
        }
        out
    }

    pub fn rows_hex(&self) -> Vec<String> {
        (0..self.width)
            .map(|y| {
                let mut s = String::new();
                let mut x = 0;
                while x < self.width {
                    let mut nib = 0u8;
                    for b in 0..4 {
                        nib = (nib << 1) | u8::from(self.dark(x + b, y));
                    }
                    s.push(char::from_digit(u32::from(nib), 16).unwrap_or('0'));
                    x += 4;
                }
                s
            })
            .collect()
    }

    pub fn version(&self) -> usize {
        (self.width.saturating_sub(17)) / 4
    }
}

pub fn quiet_size(width: usize, module: f32, quiet: usize) -> f32 {
    (width + 2 * quiet) as f32 * module
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_is_square_with_finder_patterns() {
        let m = matrix("hello").unwrap();
        assert_eq!(m.width, 21);
        assert_eq!(m.version(), 1);
        for (x, y) in [(0, 0), (6, 0), (0, 6), (20, 0), (0, 20), (14, 0)] {
            assert!(m.dark(x, y), "{x},{y}");
        }
        assert!(!m.dark(1, 1));
        assert!(!m.dark(99, 99));
    }

    #[test]
    fn runs_cover_exactly_the_dark_cells() {
        let m = matrix("orrery://pair?code=ABC-123").unwrap();
        let mut seen = vec![false; m.cells.len()];
        for r in m.runs() {
            for x in r.x..r.x + r.len {
                assert!(!seen[r.y * m.width + x]);
                seen[r.y * m.width + x] = true;
            }
        }
        assert_eq!(seen, m.cells);
        assert!(m.runs().len() < m.cells.iter().filter(|c| **c).count());
    }

    #[test]
    fn too_long_payload_is_none() {
        assert!(matrix(&"x".repeat(4000)).is_none());
    }

    #[test]
    fn rows_hex_round_trip_width() {
        let m = matrix("a").unwrap();
        let rows = m.rows_hex();
        assert_eq!(rows.len(), m.width);
        assert!(rows.iter().all(|r| r.len() == m.width.div_ceil(4)));
    }

    #[test]
    fn quiet_zone_adds_both_sides() {
        assert_eq!(quiet_size(21, 5.0, 2), 125.0);
    }
}
