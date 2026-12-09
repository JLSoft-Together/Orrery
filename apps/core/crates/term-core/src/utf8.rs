pub fn incomplete_tail(bytes: &[u8]) -> usize {
    let len = bytes.len();
    for back in 1..=3.min(len) {
        let b = bytes[len - back];
        if b & 0xC0 == 0x80 {
            continue;
        }
        if b < 0xC0 {
            return 0;
        }
        let need = if b >= 0xF0 {
            4
        } else if b >= 0xE0 {
            3
        } else {
            2
        };
        return if need > back { back } else { 0 };
    }
    0
}

#[cfg(test)]
mod tests {
    use super::incomplete_tail;

    #[test]
    fn complete_text_holds_nothing() {
        assert_eq!(incomplete_tail(b""), 0);
        assert_eq!(incomplete_tail(b"abc"), 0);
        assert_eq!(incomplete_tail("caf\u{e9}".as_bytes()), 0);
        assert_eq!(incomplete_tail("x\u{1f600}".as_bytes()), 0);
    }

    #[test]
    fn cut_sequences_are_held_back() {
        assert_eq!(incomplete_tail(&"caf\u{e9}".as_bytes()[..4]), 1);
        assert_eq!(incomplete_tail(&"\u{4f60}".as_bytes()[..1]), 1);
        assert_eq!(incomplete_tail(&"\u{4f60}".as_bytes()[..2]), 2);
        assert_eq!(incomplete_tail(&"\u{1f600}".as_bytes()[..1]), 1);
        assert_eq!(incomplete_tail(&"\u{1f600}".as_bytes()[..3]), 3);
    }

    #[test]
    fn stray_continuation_bytes_are_not_held() {
        assert_eq!(incomplete_tail(&[0x80, 0x80, 0x80]), 0);
        assert_eq!(incomplete_tail(&[b'a', 0xA9]), 0);
    }
}
