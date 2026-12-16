#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rgba(pub u32);

impl Rgba {
    pub const fn rgb8(r: u8, g: u8, b: u8) -> Rgba {
        Rgba::rgba8(r, g, b, 0xff)
    }

    pub const fn rgba8(r: u8, g: u8, b: u8, a: u8) -> Rgba {
        Rgba(((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | a as u32)
    }

    pub const fn r(self) -> u8 {
        (self.0 >> 24) as u8
    }

    pub const fn g(self) -> u8 {
        (self.0 >> 16) as u8
    }

    pub const fn b(self) -> u8 {
        (self.0 >> 8) as u8
    }

    pub const fn a(self) -> u8 {
        self.0 as u8
    }

    pub fn parse(s: &str) -> Option<Rgba> {
        let h = s.strip_prefix('#')?;
        if !h.is_ascii() {
            return None;
        }
        match h.len() {
            6 => u32::from_str_radix(h, 16).ok().map(|v| Rgba((v << 8) | 0xff)),
            8 => u32::from_str_radix(h, 16).ok().map(Rgba),
            _ => None,
        }
    }

    pub fn to_hex(self) -> String {
        if self.a() == 0xff {
            format!("#{:02x}{:02x}{:02x}", self.r(), self.g(), self.b())
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r(), self.g(), self.b(), self.a())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_format_round_trip() {
        assert_eq!(Rgba::parse("#eef3f6"), Some(Rgba(0xeef3f6ff)));
        assert_eq!(Rgba::parse("#1c3c501a"), Some(Rgba(0x1c3c501a)));
        assert_eq!(Rgba(0xeef3f6ff).to_hex(), "#eef3f6");
        assert_eq!(Rgba(0x1c3c501a).to_hex(), "#1c3c501a");
        assert_eq!(Rgba::parse("eef3f6"), None);
        assert_eq!(Rgba::parse("#12345"), None);
        assert_eq!(Rgba::rgba8(1, 2, 3, 4).0, 0x01020304);
    }
}
