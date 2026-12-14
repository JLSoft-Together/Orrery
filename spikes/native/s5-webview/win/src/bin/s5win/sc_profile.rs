use std::path::{Path, PathBuf};

use s5core::origins::{find_keys, find_origins, has_key, port_of, stable_snapshot};
use s5core::profile::{absolute, copied_db_kept, leveldb_dir, same_dir, user_data_dir};

use crate::ctx::Ctx;
use crate::log::{self, Ev};
use crate::web::{self, Opts};

const STUB: &str = "<!doctype html><title>s5 profile</title><body>stub</body>";

fn copy_dir(src: &Path, dst: &Path) -> usize {
    let mut n = 0;
    let _ = std::fs::create_dir_all(dst);
    if let Ok(rd) = std::fs::read_dir(src) {
        for e in rd.flatten() {
            let (p, q) = (e.path(), dst.join(e.file_name()));
            if p.is_dir() {
                n += copy_dir(&p, &q);
            } else if e.file_name() != "LOCK" && std::fs::copy(&p, &q).is_ok() {
                n += 1;
            }
        }
    }
    n
}

fn list_files(dir: &Path) -> Vec<(String, u64)> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let size = e.metadata().map(|m| m.len()).unwrap_or(0);
            v.push((e.file_name().to_string_lossy().to_string(), size));
        }
    }
    v.sort();
    v
}

fn names(dir: &Path) -> Vec<String> {
    list_files(dir).into_iter().map(|(n, _)| n).collect()
}

fn child_webview_cmdlines(pid: u32) -> Vec<String> {
    let q = format!("Get-CimInstance Win32_Process -Filter \"ParentProcessId={pid} and Name='msedgewebview2.exe'\" | ForEach-Object {{ $_.CommandLine }}");
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &q])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect())
        .unwrap_or_default()
}

fn snapshot(src: &Path, dst: &Path) -> (usize, usize) {
    let ls_src = src.join("Default").join("Local Storage");
    let (mut n, mut tries) = (0, 0);
    for t in 0..8 {
        tries = t + 1;
        let _ = std::fs::remove_dir_all(dst.join("Default"));
        let before = list_files(&ls_src.join("leveldb"));
        n = copy_dir(&ls_src, &dst.join("Default").join("Local Storage"));
        if stable_snapshot(&before, &list_files(&ls_src.join("leveldb"))) {
            break;
        }
    }
    let _ = std::fs::create_dir_all(dst);
    let _ = std::fs::copy(src.join("Local State"), dst.join("Local State"));
    (n, tries)
}

pub async fn sc12(c: &Ctx) {
    let sc = "S5.12";
    let src = c.args.profile_src.clone().unwrap_or_else(|| {
        PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("ccm").join("shell-webview").join("EBWebView")
    });
    let rel_root = c.args.out.join("profile-copy");
    let dst_root = absolute(&rel_root);
    let _ = std::fs::remove_dir_all(&dst_root);
    let dst = dst_root.join("EBWebView");
    let (n, tries) = snapshot(&src, &dst);
    let ldb = leveldb_dir(&dst_root);
    let copied = names(&ldb);
    c.row(sc, "ban sao profile shell-webview (chi Local Storage + Local State)", n as f64, "file", &format!("{}, chup nhat quan sau {tries} lan, file: {copied:?}", src.display()));
    let mut all = Vec::new();
    for f in &copied {
        if let Ok(b) = std::fs::read(ldb.join(f)) {
            all.extend_from_slice(&b);
        }
    }
    let origins = find_origins(&all);
    let keys = find_keys(&all, "ccm.");
    c.row(sc, "origin trong localStorage cua ban sao", origins.len() as f64, "origin", &format!("{origins:?}"));
    c.row(sc, "khoa ccm.* thay trong byte LevelDB cua ban sao", keys.len() as f64, "khoa", &format!("{keys:?}, co ccm.theme: {}", has_key(&all, "ccm.theme")));
    c.text_row(sc, "duong dan UDF dua cho wry", &dst_root.display().to_string(), &format!("tuong doi truoc day: {} (cwd {})", rel_root.display(), std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default()));
    let mut ctx2 = web::new_context(Some(dst_root.clone()));
    let mut o = Opts::local("dyn.html");
    o.url = "about:blank".into();
    o.visible = false;
    if let Err(e) = c.make_slot(9, o, Some(&mut ctx2)) {
        c.text_row(sc, "tao webview voi profile ban sao", "loi", &e);
        return;
    }
    let idx = c.slot_index(9).unwrap_or(0);
    let cmd = child_webview_cmdlines(c.pid);
    let udfs: Vec<String> = cmd.iter().filter_map(|l| user_data_dir(l)).collect();
    let want = dst.display().to_string();
    let hit = udfs.iter().any(|u| same_dir(u, &want));
    c.row(sc, "--user-data-dir thuc cua msedgewebview2 (con cua spike)", hit as u8 as f64, "1 = trung ban sao", &format!("{udfs:?}, can {want}"));
    let stub = {
        let slots = c.sh.slots.borrow();
        web::install_origin_stub(&slots[idx], "*://*/s5-profile-probe", STUB)
    };
    c.row(sc, "chan request (WebResourceRequested) de khong cham mang that", stub.is_ok() as u8 as f64, "1 = ok", &format!("{stub:?}"));
    let mut found: Option<(String, String, f64)> = None;
    for origin in origins.iter().filter(|o| o.starts_with("http://127.0.0.1")) {
        let cur = log::mark();
        let _ = c.sh.slots.borrow()[idx].wv.load_url(&format!("{origin}/s5-profile-probe"));
        let loaded = c.wait(8000.0, || log::find_where(cur, |r| r.slot == 9 && matches!(&r.ev, Ev::Loaded(u) if u.starts_with(origin.as_str())))).await.is_some();
        c.sleep(400).await;
        let v = c.eval_json(idx, "JSON.stringify({o:location.origin,theme:localStorage.getItem('ccm.nextTheme'),n:localStorage.length,k:Object.keys(localStorage).filter(k=>k.startsWith('ccm.')).length})", 4000.0).await;
        let port = port_of(origin).unwrap_or(0);
        c.row(sc, &format!("doc localStorage cua origin {origin} (cong {port})"), loaded as u8 as f64, "1 = trang tai", &format!("{v:?}"));
        if let Some(t) = v.as_ref().and_then(|x| x["theme"].as_str().map(|s| s.to_string())) {
            found = Some((origin.clone(), t, v.as_ref().and_then(|x| x["k"].as_f64()).unwrap_or(0.0)));
            break;
        }
    }
    let after = names(&ldb);
    c.row(sc, "file .ldb cua ban sao con nguyen sau khi WebView2 mo", copied_db_kept(&after, &copied) as u8 as f64, "1 = con", &format!("sau: {after:?}"));
    let note = match &found {
        Some((o, t, k)) => format!("ccm.nextTheme = {t:?} tai origin {o}, {k} khoa ccm.*, UDF = {} (wry WebContext::new(Some(UDF)) -> UDF\\EBWebView\\Default\\Local Storage\\leveldb)", dst_root.display()),
        None => format!("khong origin nao tra ccm.nextTheme; khoa ccm.* trong byte: {}", keys.len()),
    };
    c.verdict_text(sc, if found.is_some() { "dat" } else { "khong dat" }, &note);
    c.drop_slot(9);
}
