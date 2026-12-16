use std::path::{Path, PathBuf};

pub type Filters = [(String, Vec<String>)];

fn bare(ext: &str) -> &str {
    ext.trim_start_matches("*.").trim_start_matches('.')
}

fn open_filter(exts: &[String]) -> bool {
    exts.is_empty() || exts.iter().any(|e| matches!(bare(e), "*" | ""))
}

pub fn accepts(path: &Path, filters: &Filters) -> bool {
    if filters.is_empty() || filters.iter().any(|(_, exts)| open_filter(exts)) {
        return true;
    }
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else { return false };
    filters.iter().flat_map(|(_, exts)| exts).any(|e| bare(e).eq_ignore_ascii_case(ext))
}

pub fn picked(paths: Vec<PathBuf>, filters: &Filters, folder: bool) -> Option<Vec<PathBuf>> {
    let kept: Vec<PathBuf> = if folder { paths } else { paths.into_iter().filter(|p| accepts(p, filters)).collect() };
    (!kept.is_empty()).then_some(kept)
}

pub fn saved(path: PathBuf, filters: &Filters) -> PathBuf {
    if path.extension().is_some() {
        return path;
    }
    let first = filters.first().filter(|(_, exts)| !open_filter(exts)).and_then(|(_, exts)| exts.first());
    match first {
        Some(ext) => {
            let mut name = path.into_os_string();
            name.push(".");
            name.push(bare(ext));
            PathBuf::from(name)
        }
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(list: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
        list.iter().map(|(n, e)| ((*n).to_owned(), e.iter().map(|x| (*x).to_owned()).collect())).collect()
    }

    #[test]
    fn empty_and_wildcard_filters_accept_everything() {
        assert!(accepts(Path::new("a"), &[]));
        assert!(accepts(Path::new("a.bin"), &f(&[("All", &["*"])])));
        assert!(accepts(Path::new("a.bin"), &f(&[("Img", &["png"]), ("Any", &[])])));
    }

    #[test]
    fn extensions_match_case_insensitively_with_or_without_dot() {
        let img = f(&[("Img", &["png", ".JPG", "*.gif"])]);
        assert!(accepts(Path::new("x/a.PNG"), &img));
        assert!(accepts(Path::new("a.jpg"), &img));
        assert!(accepts(Path::new("a.gif"), &img));
        assert!(!accepts(Path::new("a.txt"), &img));
        assert!(!accepts(Path::new("noext"), &img));
    }

    #[test]
    fn picked_drops_rejected_files_and_keeps_folders() {
        let img = f(&[("Img", &["png"])]);
        let got = picked(vec!["a.png".into(), "b.txt".into()], &img, false);
        assert_eq!(got, Some(vec![PathBuf::from("a.png")]));
        assert_eq!(picked(vec!["b.txt".into()], &img, false), None);
        assert_eq!(picked(vec!["dir".into()], &img, true), Some(vec![PathBuf::from("dir")]));
        assert_eq!(picked(Vec::new(), &[], false), None);
    }

    #[test]
    fn saved_appends_the_first_extension_only_when_missing() {
        let md = f(&[("Markdown", &[".md", "txt"])]);
        assert_eq!(saved("out".into(), &md), PathBuf::from("out.md"));
        assert_eq!(saved("out.txt".into(), &md), PathBuf::from("out.txt"));
        assert_eq!(saved("out".into(), &[]), PathBuf::from("out"));
        assert_eq!(saved("out".into(), &f(&[("All", &["*"])])), PathBuf::from("out"));
    }
}
