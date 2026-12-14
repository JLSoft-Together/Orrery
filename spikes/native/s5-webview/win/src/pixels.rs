#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PixelStats {
    pub total: usize,
    pub white: usize,
    pub black: usize,
    pub matching: usize,
}

pub fn pixel_stats(bgra: &[u8], target_rgb: (u8, u8, u8), tol: u8) -> PixelStats {
    let mut s = PixelStats::default();
    for px in bgra.chunks_exact(4) {
        let (b, g, r) = (px[0], px[1], px[2]);
        s.total += 1;
        if r >= 238 && g >= 238 && b >= 238 {
            s.white += 1;
        }
        if r <= 10 && g <= 10 && b <= 10 {
            s.black += 1;
        }
        if r.abs_diff(target_rgb.0) <= tol && g.abs_diff(target_rgb.1) <= tol && b.abs_diff(target_rgb.2) <= tol {
            s.matching += 1;
        }
    }
    s
}

impl PixelStats {
    pub fn flash_fraction(&self) -> f64 {
        if self.total == 0 { 0.0 } else { (self.white + self.black) as f64 / self.total as f64 }
    }

    pub fn is_flash(&self, limit: f64) -> bool {
        self.flash_fraction() > limit
    }

    pub fn match_fraction(&self) -> f64 {
        if self.total == 0 { 0.0 } else { self.matching as f64 / self.total as f64 }
    }
}

pub fn solid(w: usize, h: usize, rgb: (u8, u8, u8)) -> Vec<u8> {
    let mut v = Vec::with_capacity(w * h * 4);
    for _ in 0..w * h {
        v.extend_from_slice(&[rgb.2, rgb.1, rgb.0, 255]);
    }
    v
}

pub fn crop_bgra(src: &[u8], src_w: usize, x: usize, y: usize, w: usize, h: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h * 4);
    for row in y..y + h {
        let start = (row * src_w + x) * 4;
        let end = start + w * 4;
        if end > src.len() {
            break;
        }
        out.extend_from_slice(&src[start..end]);
    }
    out
}

pub fn bmp_from_bgra(w: usize, h: usize, bgra: &[u8]) -> Vec<u8> {
    let data = w * h * 4;
    let mut out = Vec::with_capacity(54 + data);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + data) as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(data as u32).to_le_bytes());
    out.extend_from_slice(&[0; 16]);
    for px in bgra.chunks_exact(4) {
        out.extend_from_slice(&[px[0], px[1], px[2], 255]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_takes_the_right_rows() {
        let mut src = Vec::new();
        for i in 0..16u8 {
            src.extend_from_slice(&[i, i, i, 0]);
        }
        let c = crop_bgra(&src, 4, 1, 1, 2, 2);
        assert_eq!(c.len(), 16);
        assert_eq!((c[0], c[4], c[8], c[12]), (5, 6, 9, 10));
    }

    #[test]
    fn crop_out_of_range_is_truncated() {
        let src = vec![0u8; 4 * 4];
        assert_eq!(crop_bgra(&src, 2, 0, 0, 2, 5).len(), 16);
    }

    #[test]
    fn bmp_header_and_alpha() {
        let bmp = bmp_from_bgra(2, 1, &[1, 2, 3, 0, 4, 5, 6, 0]);
        assert_eq!(&bmp[0..2], b"BM");
        assert_eq!(u32::from_le_bytes(bmp[2..6].try_into().unwrap()), 54 + 8);
        assert_eq!(i32::from_le_bytes(bmp[22..26].try_into().unwrap()), -1);
        assert_eq!(&bmp[54..58], &[1, 2, 3, 255]);
        assert_eq!(&bmp[58..62], &[4, 5, 6, 255]);
    }

    #[test]
    fn counts_white_black_and_match() {
        let mut v = solid(2, 2, (31, 165, 122));
        v[0..4].copy_from_slice(&[255, 255, 255, 255]);
        v[4..8].copy_from_slice(&[0, 0, 0, 255]);
        let s = pixel_stats(&v, (31, 165, 122), 4);
        assert_eq!((s.total, s.white, s.black, s.matching), (4, 1, 1, 2));
        assert!((s.flash_fraction() - 0.5).abs() < 1e-9);
        assert!(s.is_flash(0.25));
        assert!(!s.is_flash(0.6));
    }

    #[test]
    fn empty_is_neutral() {
        let s = pixel_stats(&[], (0, 0, 0), 0);
        assert_eq!(s.flash_fraction(), 0.0);
        assert_eq!(s.match_fraction(), 0.0);
    }

    #[test]
    fn tolerance_applies() {
        let v = solid(1, 1, (100, 100, 100));
        assert_eq!(pixel_stats(&v, (104, 96, 100), 4).matching, 1);
        assert_eq!(pixel_stats(&v, (105, 100, 100), 4).matching, 0);
    }
}
