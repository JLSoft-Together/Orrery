pub fn matrix(text: &str) -> Option<(usize, Vec<bool>)> {
    let code = qrcode::QrCode::new(text.as_bytes()).ok()?;
    let w = code.width();
    let cells = code.to_colors().into_iter().map(|c| c == qrcode::Color::Dark).collect();
    Some((w, cells))
}

pub fn b64_decode(s: &str) -> Option<Vec<u8>> {
    let body = s.split_once("base64,").map_or(s, |(_, b)| b);
    let mut out = Vec::with_capacity(body.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in body.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_is_square() {
        let (w, cells) = matrix("orrery://pair?x=1").unwrap();
        assert!(w >= 21);
        assert_eq!(cells.len(), w * w);
        assert!(cells.iter().any(|c| *c) && cells.iter().any(|c| !*c));
    }

    #[test]
    fn base64_round_trips_known_values() {
        assert_eq!(b64_decode("aGVsbG8=").as_deref(), Some(&b"hello"[..]));
        assert_eq!(b64_decode("data:image/png;base64,iVBORw==").map(|v| v[..4].to_vec()), Some(vec![0x89, b'P', b'N', b'G']));
        assert!(b64_decode("**").is_none());
    }
}
