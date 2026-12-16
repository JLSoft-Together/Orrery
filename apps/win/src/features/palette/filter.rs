use core_vm::search::fuzzy::{FilterOpts, fuzzy_filter};
use core_vm::search::palette::{FILE_LIMIT, Searchable, match_text, searchable};

struct Hay(Searchable, usize);

impl AsRef<Searchable> for Hay {
    fn as_ref(&self) -> &Searchable {
        &self.0
    }
}

pub fn rank<T>(query: &str, items: &[T], label: impl Fn(&T) -> &str) -> Vec<usize> {
    let hay: Vec<Hay> = items.iter().enumerate().map(|(i, it)| Hay(searchable(label(it), &[]), i)).collect();
    match_text(&hay, query).into_iter().map(|h| h.1).collect()
}

pub fn match_files(files: &[String], query: &str, scoped: bool) -> (Vec<usize>, bool) {
    let q = query.trim();
    if !scoped && q.encode_utf16().count() < crate::vm::palette_rank::FILES_MIN_QUERY {
        return (Vec::new(), false);
    }
    let opts = FilterOpts { limit: Some(FILE_LIMIT + 1), recent: Vec::new() };
    let hits = fuzzy_filter(files, q, &opts);
    let cut = hits.len() > FILE_LIMIT;
    let ix = hits.iter().take(FILE_LIMIT).filter_map(|h| files.iter().position(|f| *f == h.item)).collect();
    (ix, cut)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_start_beats_inside_and_stable_order() {
        let items = ["Split right", "New terminal", "Theme: Galaxy"];
        assert_eq!(rank("t", &items, |s| s), vec![1, 2, 0]);
        assert_eq!(rank("gal", &items, |s| s), vec![2]);
        assert_eq!(rank("", &items, |s| s), vec![0, 1, 2]);
        assert!(rank("zz", &items, |s| s).is_empty());
    }

    #[test]
    fn vietnamese_marks_fold_away() {
        let items = ["Đăng nhập", "Cài đặt"];
        assert_eq!(rank("dang", &items, |s| s), vec![0]);
        assert_eq!(rank("cai dat", &items, |s| s), vec![1]);
        assert_eq!(rank("đăng", &items, |s| s), vec![0]);
    }

    #[test]
    fn files_need_two_chars_unless_scoped_and_cap_at_fifty() {
        let files: Vec<String> = (0..80).map(|i| format!("src/m{i}.rs")).collect();
        assert!(match_files(&files, "m", false).0.is_empty());
        let (hits, cut) = match_files(&files, "", true);
        assert_eq!((hits.len(), cut), (FILE_LIMIT, true));
        let (hits, cut) = match_files(&files, "m7.rs", false);
        assert!(!cut);
        assert_eq!(files[hits[0]], "src/m7.rs");
    }
}
