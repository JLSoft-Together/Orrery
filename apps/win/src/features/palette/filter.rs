pub fn score(query: &str, label: &str) -> Option<u32> {
    let q: Vec<char> = crate::vm::fold::fold(query.trim()).chars().collect();
    if q.is_empty() {
        return Some(0);
    }
    let l: Vec<char> = crate::vm::fold::fold(label).chars().collect();
    let hay: String = l.iter().collect();
    let needle: String = q.iter().collect();
    if let Some(pos) = hay.find(&needle) {
        return Some(if pos == 0 { 1 } else { 10 + pos as u32 });
    }
    let mut qi = 0;
    let mut gaps = 0u32;
    let mut last: Option<usize> = None;
    for (i, c) in l.iter().enumerate() {
        if qi < q.len() && *c == q[qi] {
            if let Some(p) = last {
                gaps += (i - p - 1) as u32;
            }
            last = Some(i);
            qi += 1;
        }
    }
    (qi == q.len()).then_some(1000 + gaps)
}

pub fn rank<T>(query: &str, items: &[T], label: impl Fn(&T) -> &str) -> Vec<usize> {
    let mut scored: Vec<(u32, usize)> = items.iter().enumerate().filter_map(|(i, it)| score(query, label(it)).map(|s| (s, i))).collect();
    scored.sort_by_key(|(s, i)| (*s, *i));
    scored.into_iter().map(|(_, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_beats_substring_beats_subsequence() {
        assert_eq!(score("", "x"), Some(0));
        assert!(score("new", "New terminal") < score("term", "New terminal"));
        assert!(score("term", "New terminal") < score("ntl", "New terminal"));
        assert_eq!(score("zz", "New terminal"), None);
    }

    #[test]
    fn rank_filters_and_orders() {
        let items = ["Split right", "New terminal", "Theme: Galaxy"];
        assert_eq!(rank("t", &items, |s| s), vec![2, 0, 1]);
        assert_eq!(rank("gal", &items, |s| s), vec![2]);
        assert_eq!(rank("", &items, |s| s), vec![0, 1, 2]);
    }

    #[test]
    fn vietnamese_marks_fold_away() {
        assert!(score("dang", "Đăng nhập").is_some());
        assert!(score("cai dat", "Cài đặt").is_some());
    }
}
