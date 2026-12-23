use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use ffi_swift::*;

fn block_on<T>(fut: impl Future<Output = T>) -> T {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

fn temp(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ffi-keychain-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn prepared(dir: &Path, keychain: KeychainDto) -> Arc<CoreHandle> {
    let env = HashMap::from([
        ("CCM_DATA_DIR".to_owned(), dir.to_string_lossy().into_owned()),
        ("CCM_PORT".to_owned(), "0".to_owned()),
        ("CCM_CODEX".to_owned(), "0".to_owned()),
        ("CCM_VERIFY_PROCESSES".to_owned(), "0".to_owned()),
        ("CLAUDE_CONFIG_DIR".to_owned(), dir.join("claude").to_string_lossy().into_owned()),
        ("CCM_KEYRING_SERVICE".to_owned(), "Orrery".to_owned()),
    ]);
    block_on(core_prepare_env(HostConfigDto { version: "9.9.9".into(), args: vec![] }, env, false, keychain)).unwrap()
}

fn call(core: &CoreHandle, channel: &str, args: &str) -> serde_json::Value {
    serde_json::from_str(&core.ipc_dispatch("main".into(), channel.into(), args.into()).unwrap()).unwrap()
}

#[test]
fn a_secret_saved_through_the_ffi_is_read_back_by_the_next_core() {
    let dir = temp("round");
    let first = prepared(&dir, KeychainDto::Memory);
    first.boot_with(true, false).unwrap();
    assert_eq!(call(&first, "ccm:phone-state", "[]")["keychain"], true);
    let saved = call(&first, "ccm:phone-set", r#"[{"channel":"ntfy","ntfyServer":"https://ntfy.example","ntfyTopic":"orrery-secret-topic"}]"#);
    assert_eq!(saved["ok"], true, "{saved}");
    first.shutdown();
    let file = std::fs::read_to_string(dir.join("phone.json")).unwrap();
    assert!(file.contains("o1:") && !file.contains("orrery-secret-topic"));
    let next = prepared(&dir, KeychainDto::Memory);
    next.boot_with(true, false).unwrap();
    let state = call(&next, "ccm:phone-state", "[]");
    assert_eq!((&state["configured"], &state["host"]), (&serde_json::json!(true), &serde_json::json!("ntfy.example")));
    next.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_core_that_is_not_the_real_app_never_names_the_real_service_or_the_electron_profile() {
    let dir = temp("isolated");
    let core = prepared(&dir, KeychainDto::Isolated);
    assert_eq!(host_core::legacy::keyring_service(), "Orrery Dev");
    if std::env::var_os("CCM_ELECTRON_USER_DATA").is_none() {
        assert!(host_core::legacy::electron_user_data().is_none());
    }
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}
