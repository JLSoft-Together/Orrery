use super::Re;

#[test]
fn basics() {
    let r = Re::new(r"^<{7}(?: (.*))?$", "");
    assert_eq!(r.exec("<<<<<<< HEAD").unwrap()[1].as_deref(), Some("HEAD"));
    assert_eq!(r.exec("<<<<<<<").unwrap()[1], None);
    assert!(!r.is_match("<<<<<<<< x"));
    let w = Re::new(r"^([\w-]+)\s*=\s*(\w+)$", "");
    let c = w.exec("repo = read").unwrap();
    assert_eq!((c[1].as_deref(), c[2].as_deref()), (Some("repo"), Some("read")));
    assert!(Re::new(r"\.(?:png|jpe?g)$", "i").is_match("A.JPG"));
    assert!(!Re::new(r"\.(?:png|jpe?g)$", "i").is_match("a.png.txt"));
    assert!(Re::new(r"^(a+)+$", "").is_match("aaaa"));
    assert!(Re::new(r"x*?y", "").is_match("xxy"));
    assert!(Re::new(r"^\s*$", "").is_match(" \u{feff}\t"));
    assert!(Re::new(r"\bfoo\b", "").is_match("a foo b"));
    assert!(!Re::new(r"\bfoo\b", "").is_match("afoo"));
    assert!(Re::new(r"^(?:a|ab)c$", "").is_match("abc"));
    assert!(Re::new(r"^[^'\x22]+$", "").is_match("abc"));
    assert!(!Re::new(r"^a.b$", "").is_match("a\rb"));
}
