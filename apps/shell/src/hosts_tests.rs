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
fn the_local_snapshot_reads_only_ccm_keys() {
    assert!(LOCAL_SNAPSHOT_JS.contains("k.startsWith('ccm.')"));
}

#[test]
fn the_silent_installer_flags_are_the_ones_the_hooks_read() {
    assert_eq!(host_core::update::nsis_args(), ["/S", "--updated", "--force-run"]);
    let hooks = include_str!("../nsis/hooks.nsh");
    assert!(hooks.contains("--force-run"));
    assert!(hooks.contains("ExecWait '\"$R5\" /S"));
    assert!(hooks.contains("${If} $R2 == \"0\""));
}

#[test]
fn a_telegram_ask_carries_an_expiry_the_shim_checks() {
    let shim = include_str!("shim.js");
    assert!(shim.contains(r#"Date.now()>r.expires)return reply({ok:false,error:"noReply"})"#));
}

#[test]
fn a_reloaded_page_answers_a_telegram_ask_it_already_ran_instead_of_running_it_again() {
    let shim = include_str!("shim.js");
    assert!(shim.contains(r#"const RAN_KEY="ccm.orreryRan""#));
    assert!(shim.contains(r#"if(prev)return reply("r"in prev?prev.r:{ok:false,error:"dup"})"#));
    assert!(shim.contains(".then(done,()=>done({ok:false,error:\"failed\"}))"));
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
