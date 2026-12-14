use std::path::{Path, PathBuf};

pub const LOCAL_STORAGE: [&str; 4] = ["EBWebView", "Default", "Local Storage", "leveldb"];

pub fn leveldb_dir(udf: &Path) -> PathBuf {
    LOCAL_STORAGE.iter().fold(udf.to_path_buf(), |p, s| p.join(s))
}

pub fn user_data_dir(cmdline: &str) -> Option<String> {
    let key = "--user-data-dir=";
    let i = cmdline.find(key)? + key.len();
    let rest = &cmdline[i..];
    let v = if let Some(q) = rest.strip_prefix('"') {
        q.split('"').next()?
    } else {
        rest.split(' ').next()?
    };
    Some(v.trim_end_matches(['\\', '/']).to_string())
}

pub fn same_dir(a: &str, b: &str) -> bool {
    let n = |s: &str| s.replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
    n(a) == n(b)
}

pub fn copied_db_kept(after: &[String], copied: &[String]) -> bool {
    copied.iter().filter(|f| f.ends_with(".ldb")).all(|f| after.contains(f)) && copied.iter().any(|f| f.ends_with(".ldb"))
}

pub fn absolute(p: &Path) -> PathBuf {
    std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leveldb_dir_matches_tauri_layout() {
        let p = leveldb_dir(Path::new("C:\\x\\shell-webview"));
        assert_eq!(p, PathBuf::from("C:\\x\\shell-webview\\EBWebView\\Default\\Local Storage\\leveldb"));
    }

    #[test]
    fn user_data_dir_quoted_and_plain() {
        let q = r#""C:\msedgewebview2.exe" --embedded-browser-webview=1 --user-data-dir="F:\a b\out\EBWebView" --noerrdialogs"#;
        assert_eq!(user_data_dir(q).as_deref(), Some("F:\\a b\\out\\EBWebView"));
        let p = "msedgewebview2.exe --user-data-dir=F:\\x\\EBWebView\\ --type=renderer";
        assert_eq!(user_data_dir(p).as_deref(), Some("F:\\x\\EBWebView"));
        assert_eq!(user_data_dir("msedgewebview2.exe --type=gpu"), None);
    }

    #[test]
    fn same_dir_ignores_case_and_slashes() {
        assert!(same_dir("F:/Out/EBWebView/", "f:\\out\\ebwebview"));
        assert!(!same_dir("F:\\out\\a", "F:\\out\\b"));
    }

    #[test]
    fn copied_db_kept_needs_every_ldb() {
        let copied = vec!["000984.ldb".to_string(), "000986.ldb".to_string(), "CURRENT".to_string()];
        assert!(copied_db_kept(&["000984.ldb".into(), "000986.ldb".into(), "000990.log".into()], &copied));
        assert!(!copied_db_kept(&["000003.log".into(), "CURRENT".into()], &copied));
        assert!(!copied_db_kept(&["CURRENT".into()], &["CURRENT".to_string()]));
    }

    #[test]
    fn absolute_resolves_relative() {
        assert!(absolute(Path::new("out/run")).is_absolute());
    }
}
