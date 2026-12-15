const FILL: [u8; 4] = [0xe5, 0x39, 0x35, 0xff];
const INK: [u8; 4] = [0xff, 0xff, 0xff, 0xff];
const GLYPH_W: u32 = 3;
const GLYPH_H: u32 = 5;

const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b001, 0b001, 0b001],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];
const PLUS: [u8; 5] = [0b000, 0b010, 0b111, 0b010, 0b000];

fn glyphs(count: usize) -> Vec<[u8; 5]> {
    match count {
        0 => Vec::new(),
        1..=9 => vec![DIGITS[count]],
        _ => vec![DIGITS[9], PLUS],
    }
}

fn put(px: &mut [u8], size: u32, x: u32, y: u32, c: [u8; 4]) {
    if x < size && y < size {
        let i = ((y * size + x) * 4) as usize;
        px[i..i + 4].copy_from_slice(&c);
    }
}

pub fn badge_rgba(size: u32, count: usize) -> Vec<u8> {
    let mut px = vec![0u8; (size * size * 4) as usize];
    if count == 0 || size == 0 {
        return px;
    }
    let r = size as f32 / 2.0;
    for y in 0..size {
        for x in 0..size {
            let (dx, dy) = (x as f32 + 0.5 - r, y as f32 + 0.5 - r);
            if dx * dx + dy * dy <= r * r {
                put(&mut px, size, x, y, FILL);
            }
        }
    }
    let rows = glyphs(count);
    let n = rows.len() as u32;
    let gap = (size / 16).max(1);
    let inner = size * 6 / 10;
    let scale = (inner / (n * GLYPH_W + (n - 1))).min(inner / GLYPH_H).max(1);
    let width = n * GLYPH_W * scale + (n - 1) * gap;
    let left = size.saturating_sub(width) / 2;
    let top = size.saturating_sub(GLYPH_H * scale) / 2;
    for (gi, glyph) in rows.iter().enumerate() {
        let gx = left + gi as u32 * (GLYPH_W * scale + gap);
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..GLYPH_W {
                if (bits >> (GLYPH_W - 1 - col)) & 1 == 0 {
                    continue;
                }
                for sy in 0..scale {
                    for sx in 0..scale {
                        put(&mut px, size, gx + col * scale + sx, top + row as u32 * scale + sy, INK);
                    }
                }
            }
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha(px: &[u8], size: u32, x: u32, y: u32) -> u8 {
        px[((y * size + x) * 4 + 3) as usize]
    }

    #[test]
    fn dims_corners_and_center() {
        for size in [16u32, 24, 32, 48] {
            for count in [1usize, 5, 9, 10, 99] {
                let px = badge_rgba(size, count);
                assert_eq!(px.len(), (size * size * 4) as usize);
                for (x, y) in [(0, 0), (size - 1, 0), (0, size - 1), (size - 1, size - 1)] {
                    assert_eq!(alpha(&px, size, x, y), 0);
                }
                assert_eq!(alpha(&px, size, size / 2, size / 2), 0xff);
            }
        }
    }

    #[test]
    fn digits_are_white_and_zero_is_empty() {
        let px = badge_rgba(32, 7);
        assert!(px.chunks(4).any(|c| c == INK));
        assert!(px.chunks(4).any(|c| c == FILL));
        assert_ne!(badge_rgba(32, 9), badge_rgba(32, 10));
        assert_eq!(badge_rgba(32, 10), badge_rgba(32, 42));
        assert!(badge_rgba(32, 0).iter().all(|b| *b == 0));
    }
}
