use super::rgba::Rgba8;

const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];

pub fn indexed_extended(i: u8) -> Rgba8 {
    match i {
        16..=231 => {
            let n = (i - 16) as usize;
            Rgba8::rgb(CUBE[n / 36], CUBE[(n / 6) % 6], CUBE[n % 6])
        }
        232..=255 => {
            let v = 8 + (i - 232) * 10;
            Rgba8::rgb(v, v, v)
        }
        _ => Rgba8::rgb(0, 0, 0),
    }
}
