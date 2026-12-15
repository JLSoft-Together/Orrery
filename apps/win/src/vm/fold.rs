const GROUPS: [(&str, char); 7] = [("àáạảãâầấậẩẫăằắặẳẵ", 'a'), ("èéẹẻẽêềếệểễ", 'e'), ("ìíịỉĩ", 'i'), ("òóọỏõôồốộổỗơờớợởỡ", 'o'), ("ùúụủũưừứựửữ", 'u'), ("ỳýỵỷỹ", 'y'), ("đ", 'd')];

pub fn fold_char(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let lower = c.to_lowercase().next().unwrap_or(c);
    GROUPS.iter().find(|(set, _)| set.contains(lower)).map_or(lower, |(_, base)| *base)
}

pub fn fold(s: &str) -> String {
    s.chars().map(fold_char).collect()
}

pub fn matches(query_folded: &str, hay_folded: &str) -> bool {
    query_folded.split_whitespace().all(|w| hay_folded.contains(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_vietnamese_and_case() {
        assert_eq!(fold("Quỹ Đạo"), "quy dao");
        assert_eq!(fold("Sửa RAIL"), "sua rail");
        assert!(matches(&fold("dao quy"), &fold("Quỹ đạo")));
        assert!(!matches(&fold("orbit"), &fold("Quỹ đạo")));
        assert!(matches("", "x"));
    }
}
