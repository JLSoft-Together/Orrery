pub fn find_origins(data: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for marker in [&b"_http://"[..], &b"_https://"[..]] {
        let mut i = 0;
        while i + marker.len() < data.len() {
            if &data[i..i + marker.len()] == marker {
                let start = i + 1;
                let mut j = i + marker.len();
                while j < data.len() && (data[j].is_ascii_alphanumeric() || matches!(data[j], b'.' | b':' | b'-')) {
                    j += 1;
                }
                let s = String::from_utf8_lossy(&data[start..j]).to_string();
                if s.len() > marker.len() && !out.contains(&s) {
                    out.push(s);
                }
                i = j;
            } else {
                i += 1;
            }
        }
    }
    out.sort();
    out
}

pub fn has_key(data: &[u8], key: &str) -> bool {
    let k = key.as_bytes();
    !k.is_empty() && data.windows(k.len()).any(|w| w == k)
}

pub fn port_of(origin: &str) -> Option<u16> {
    origin.rsplit(':').next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_origins_and_dedupes() {
        let mut d = Vec::new();
        d.extend_from_slice(b"\x00\x01_http://127.0.0.1:4399\x00\x01ccm.theme");
        d.extend_from_slice(b"junk_http://127.0.0.1:4399\x00_https://example.com\x00");
        let o = find_origins(&d);
        assert_eq!(o, vec!["http://127.0.0.1:4399".to_string(), "https://example.com".to_string()]);
    }

    #[test]
    fn empty_and_noise() {
        assert!(find_origins(b"").is_empty());
        assert!(find_origins(b"_http://").is_empty());
    }

    #[test]
    fn key_and_port() {
        assert!(has_key(b"xxccm.themeyy", "ccm.theme"));
        assert!(!has_key(b"xx", "ccm.theme"));
        assert_eq!(port_of("http://127.0.0.1:4399"), Some(4399));
        assert_eq!(port_of("https://example.com"), None);
    }
}
