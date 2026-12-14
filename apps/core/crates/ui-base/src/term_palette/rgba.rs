use crate::theme::color::{contrast, parse_color, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Rgba8 {
        Rgba8 { r, g, b, a: 255 }
    }

    pub fn parse(s: &str) -> Option<Rgba8> {
        let c = parse_color(s)?;
        let q = |x: f64| (x.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8;
        Some(Rgba8 { r: q(c.rgb[0]), g: q(c.rgb[1]), b: q(c.rgb[2]), a: q(c.a) })
    }

    pub fn to_unit(self) -> Rgb {
        [self.r as f64 / 255.0, self.g as f64 / 255.0, self.b as f64 / 255.0]
    }

    pub fn with_alpha(self, a: u8) -> Rgba8 {
        Rgba8 { a, ..self }
    }

    pub fn opaque(self) -> Rgba8 {
        self.with_alpha(255)
    }

    pub fn hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    pub fn contrast_with(self, other: Rgba8) -> f64 {
        contrast(self.to_unit(), other.to_unit())
    }
}
