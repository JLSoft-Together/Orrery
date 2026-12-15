use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("orrery-hosts-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("sub")).unwrap();
    PathBuf::from(real_or_null(&dir.to_string_lossy()).unwrap())
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn path_of(url: &str) -> String {
    url.split_once("://").unwrap().1.split_once('/').map(|(_, rest)| format!("/{rest}")).unwrap()
}

#[test]
fn trash_needs_an_absolute_path() {
    assert!(!trash(&json!({ "path": "relative/dir" })));
    assert!(!trash(&json!({})));
}

#[test]
fn remote_methods_answer_off_until_the_remote_is_installed() {
    let (core, dir) = crate::testing::temp_core("remote-off");
    assert_eq!(call(&core, None, "remote.offerFile", &json!({})).unwrap().unwrap(), json!({ "ok": false, "error": "off" }));
    assert_eq!(call(&core, None, "remote.link", &json!({ "terminalId": "t1" })).unwrap().unwrap(), json!({ "url": null }));
    assert_eq!(call(&core, None, "run.origin", &json!({})).unwrap().unwrap(), Value::Null);
    assert!(call(&core, None, "preview.roots", &json!({})).unwrap().is_err());
    assert!(call(&core, None, "nope", &json!({})).is_none());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn layout_urls_are_minted_only_for_images_and_served_by_the_preview_server() {
    let dir = scratch("layout");
    fs::write(dir.join("sub/a b.png"), b"PNGDATA").unwrap();
    fs::write(dir.join("sub/notes.txt"), b"x").unwrap();
    let url = layout_url(&json!({"file": s(&dir.join("sub/a b.png")), "roots": [s(&dir)]}))["url"].as_str().unwrap().to_owned();
    assert!(url.starts_with("http://127.0.0.1:") && url.ends_with("/sub/a%20b.png"), "{url}");
    assert_eq!(layout_url(&json!({"file": s(&dir.join("sub/notes.txt"))})), Value::Null);
    assert_eq!(layout_url(&json!({"file": s(&dir.join("sub"))})), Value::Null);
    assert_eq!(layout_url(&json!({"file": "sub/a b.png"})), Value::Null);
    let port: u16 = url.split(':').nth(2).unwrap().split('/').next().unwrap().parse().unwrap();
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.write_all(format!("GET {} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n", path_of(&url)).as_bytes()).unwrap();
    let mut out = String::new();
    c.read_to_string(&mut out).unwrap();
    assert!(out.starts_with("HTTP/1.1 200 OK\r\n") && out.contains("Content-Type: image/png\r\n") && out.ends_with("\r\n\r\nPNGDATA"), "{out}");
    let _ = fs::remove_dir_all(&dir);
}
