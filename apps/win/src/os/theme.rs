pub fn colorref(color: gpui::Hsla) -> u32 {
    let rgb = color.to_rgb();
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    byte(rgb.r) | (byte(rgb.g) << 8) | (byte(rgb.b) << 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colorref_is_bgr() {
        assert_eq!(colorref(gpui::black()), 0);
        assert_eq!(colorref(gpui::white()), 0x00ff_ffff);
        assert_eq!(colorref(gpui::rgb(0x112233).into()), 0x0033_2211);
    }
}
