use crate::qr_seg::{self, Mode};
use qrcode::bits::Bits;
use qrcode::canvas::{Canvas, MaskPattern};
use qrcode::ec::construct_codewords;
use qrcode::types::{EcLevel, Version};
use qrcode::Color;

const PATTERNS: [MaskPattern; 8] = [
    MaskPattern::Checkerboard,
    MaskPattern::HorizontalLines,
    MaskPattern::VerticalLines,
    MaskPattern::DiagonalLines,
    MaskPattern::LargeCheckerboard,
    MaskPattern::Fields,
    MaskPattern::Diamonds,
    MaskPattern::Meadow,
];

fn penalty_runs(cells: &[bool], w: usize) -> u32 {
    let mut points = 0;
    for a in 0..w {
        for transposed in [false, true] {
            let at = |b: usize| if transposed { cells[b * w + a] } else { cells[a * w + b] };
            let (mut same, mut last) = (0u32, None);
            for b in 0..w {
                let m = at(b);
                if Some(m) == last {
                    same += 1;
                } else {
                    if same >= 5 {
                        points += 3 + (same - 5);
                    }
                    last = Some(m);
                    same = 1;
                }
            }
            if same >= 5 {
                points += 3 + (same - 5);
            }
        }
    }
    points
}

fn penalty_blocks(cells: &[bool], w: usize) -> u32 {
    let mut points = 0;
    for y in 0..w - 1 {
        for x in 0..w - 1 {
            let s = u8::from(cells[y * w + x]) + u8::from(cells[y * w + x + 1]) + u8::from(cells[(y + 1) * w + x]) + u8::from(cells[(y + 1) * w + x + 1]);
            if s == 0 || s == 4 {
                points += 3;
            }
        }
    }
    points
}

fn penalty_finder(cells: &[bool], w: usize) -> u32 {
    let mut points = 0;
    for a in 0..w {
        for transposed in [false, true] {
            let mut bits = 0u32;
            for b in 0..w {
                let m = if transposed { cells[b * w + a] } else { cells[a * w + b] };
                bits = ((bits << 1) & 0x7FF) | u32::from(m);
                if b >= 10 && (bits == 0x5D0 || bits == 0x05D) {
                    points += 40;
                }
            }
        }
    }
    points
}

fn penalty_balance(cells: &[bool]) -> u32 {
    let dark = cells.iter().filter(|c| **c).count() as f64;
    let pct = dark * 100.0 / cells.len() as f64;
    let k = ((pct / 5.0).ceil() - 10.0).abs() as u32;
    k * 10
}

pub fn penalty(cells: &[bool], w: usize) -> u32 {
    penalty_runs(cells, w) + penalty_blocks(cells, w) + penalty_finder(cells, w) + penalty_balance(cells)
}

pub fn encode(data: &[u8]) -> Option<(usize, Vec<bool>)> {
    let text = std::str::from_utf8(data).ok()?;
    let raw = qr_seg::raw_split(text);
    let est = qr_seg::estimate_version(&raw).unwrap_or(40);
    let segs = qr_seg::optimize(&raw, est);
    let version_no = qr_seg::best_version(&segs.iter().map(|s| (s.mode, s.len)).collect::<Vec<_>>()).or_else(|| segs.is_empty().then_some(1))?;
    let version = Version::Normal(version_no as i16);
    let mut bits = Bits::new(version);
    for s in &segs {
        match s.mode {
            Mode::Numeric => bits.push_numeric_data(&s.data).ok()?,
            Mode::Alnum => bits.push_alphanumeric_data(&s.data).ok()?,
            Mode::Byte => bits.push_byte_data(&s.data).ok()?,
        }
    }
    bits.push_terminator(EcLevel::M).ok()?;
    let (encoded, ec) = construct_codewords(&bits.into_bytes(), version, EcLevel::M).ok()?;
    let mut canvas = Canvas::new(version, EcLevel::M);
    canvas.draw_all_functional_patterns();
    canvas.draw_data(&encoded, &ec);
    let w = version.width() as usize;
    let mut best: Option<(u32, Vec<bool>)> = None;
    for p in PATTERNS {
        let mut c = canvas.clone();
        c.apply_mask(p);
        let cells: Vec<bool> = c.into_colors().into_iter().map(|c| c == Color::Dark).collect();
        let score = penalty(&cells, w);
        if best.as_ref().is_none_or(|(s, _)| score < *s) {
            best = Some((score, cells));
        }
    }
    best.map(|(_, cells)| (w, cells))
}
