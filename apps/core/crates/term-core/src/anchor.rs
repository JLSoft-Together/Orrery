pub const RELOCATE_RADIUS: i64 = 5;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

pub fn row_hash(text: &str) -> u64 {
    let body = text.trim_end_matches([' ', '\t', '\0']);
    let mut h = FNV_OFFSET;
    for b in body.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    if h == 0 {
        1
    } else {
        h
    }
}

pub fn relocate_row(hash: u64, old: i64, first_abs: i64, hashes: &[u64]) -> Option<i64> {
    if hash == 0 {
        return Some(old);
    }
    let at = |abs: i64| -> bool {
        let i = abs - first_abs;
        i >= 0 && (i as usize) < hashes.len() && hashes[i as usize] == hash
    };
    if at(old) {
        return Some(old);
    }
    for d in 1..=RELOCATE_RADIUS {
        if at(old - d) {
            return Some(old - d);
        }
        if at(old + d) {
            return Some(old + d);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hashes(rows: &[&str]) -> Vec<u64> {
        rows.iter().map(|r| row_hash(r)).collect()
    }

    #[test]
    fn hash_ignores_trailing_space_only() {
        assert_eq!(row_hash("make test"), row_hash("make test   "));
        assert_eq!(row_hash("make test"), row_hash("make test\t"));
        assert_ne!(row_hash("make test"), row_hash(" make test"));
        assert_ne!(row_hash("a"), 0);
        assert_ne!(row_hash(""), 0);
    }

    #[test]
    fn same_row_stays() {
        let h = hashes(&["a", "b", "c"]);
        assert_eq!(relocate_row(row_hash("b"), 11, 10, &h), Some(11));
    }

    #[test]
    fn row_drifted_up_is_found() {
        let h = hashes(&["x", "y", "target", "z", "w", "v", "u"]);
        assert_eq!(relocate_row(row_hash("target"), 15, 10, &h), Some(12));
    }

    #[test]
    fn row_drifted_down_after_reflow_is_found() {
        let h = hashes(&["p", "q", "r", "s", "t", "u", "target", "v"]);
        assert_eq!(relocate_row(row_hash("target"), 12, 10, &h), Some(16));
    }

    #[test]
    fn duplicate_picks_nearest_and_lower_on_tie() {
        let h = hashes(&["dup", "a", "b", "c", "dup", "d", "e", "f", "dup"]);
        assert_eq!(relocate_row(row_hash("dup"), 13, 10, &h), Some(14));
        assert_eq!(relocate_row(row_hash("dup"), 12, 10, &h), Some(10));
        let tie = hashes(&["dup", "a", "dup"]);
        assert_eq!(relocate_row(row_hash("dup"), 21, 20, &tie), Some(20));
    }

    #[test]
    fn beyond_radius_or_missing_is_none() {
        let h = hashes(&["target", "a", "b", "c", "d", "e", "f", "g"]);
        assert_eq!(relocate_row(row_hash("target"), 16, 10, &h), None);
        assert_eq!(relocate_row(row_hash("nope"), 12, 10, &h), None);
    }

    #[test]
    fn unknown_hash_trusts_old() {
        assert_eq!(relocate_row(0, 7, 0, &[]), Some(7));
    }

    #[test]
    fn window_edges_are_safe() {
        assert_eq!(relocate_row(row_hash("x"), 0, 0, &hashes(&["x"])), Some(0));
        assert_eq!(relocate_row(row_hash("x"), -3, 0, &hashes(&["x"])), Some(0));
    }
}
