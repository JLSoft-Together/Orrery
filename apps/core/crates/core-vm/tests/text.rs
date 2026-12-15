use core_vm::text::{find_tokens, fold, mask_secrets, strip_marks};

#[test]
fn fold_matches_browser_for_hangul_and_compat_chars() {
    assert_eq!(fold("한"), "\u{1112}\u{1161}\u{11AB}");
    assert_eq!(fold("가"), "\u{1100}\u{1161}");
    assert_eq!(fold("\u{212B}"), "a");
    assert_eq!(fold("ΣΑΣ"), "σας");
    assert_eq!(strip_marks("Đ\u{0301}"), "Đ");
}

#[test]
fn fold_is_stable_on_its_output() {
    for s in ["Đổi Ngôn Ngữ", "Tiếng Việt", "Ærøskøbing"] {
        let once = fold(s);
        assert_eq!(fold(&once), once);
    }
}

#[test]
fn secret_mask_finds_token_kinds() {
    let hits = find_tokens("a=ghp_abcdefghijklmnop1234 b AKIAABCDEFGHIJKLMNOP xoxb-1234567890 sk-x");
    let kinds: Vec<_> = hits.iter().map(|h| (h.kind, h.prefix)).collect();
    assert_eq!(kinds, vec![("github", "ghp_"), ("aws", "AKIA"), ("slack", "xoxb-")]);
    assert_eq!(mask_secrets("x sk-abcdefgh1", "", "linux"), "x [masked]");
}
