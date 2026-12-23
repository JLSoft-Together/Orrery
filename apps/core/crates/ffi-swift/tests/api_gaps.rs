use std::collections::HashMap;
use std::future::Future;
use std::path::PathBuf;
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

fn prepared(tag: &str) -> (Arc<CoreHandle>, PathBuf) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ffi-gaps-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let env = HashMap::from([("CCM_DATA_DIR".to_owned(), dir.to_string_lossy().into_owned())]);
    let core = block_on(core_prepare_env(HostConfigDto { version: "9.9.9".into(), args: vec![] }, env, false, KeychainDto::Memory)).unwrap();
    (core, dir)
}

#[test]
fn unknown_channel_stays_unavailable_and_bad_args_are_invalid() {
    let (core, dir) = prepared("err");
    match core.ipc_dispatch("main".into(), "ccm:nope".into(), "[]".into()) {
        Err(OrreryError::Unavailable { reason }) => assert!(reason.starts_with("not ported: ")),
        other => panic!("{other:?}"),
    }
    match core.ipc_dispatch("main".into(), "ccm:nope".into(), "{".into()) {
        Err(OrreryError::Api { code, detail }) => {
            assert_eq!(code, "invalid");
            assert!(detail.is_some());
        }
        other => panic!("{other:?}"),
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_cancelled_token_stops_the_request_before_it_runs() {
    let (core, dir) = prepared("cancel");
    let token = CancelToken::new();
    token.cancel();
    assert_eq!(
        core.ipc_dispatch_cancel("main".into(), "ccm:locale".into(), "[\"en\"]".into(), Some(token)),
        Err(OrreryError::Api { code: "cancelled".into(), detail: None })
    );
    assert!(!dir.join("shell-appearance.json").exists());
    let live = CancelToken::new();
    assert!(core.ipc_dispatch_cancel("main".into(), "ccm:locale".into(), "[\"en\"]".into(), Some(live)).is_ok());
    assert!(core.ipc_dispatch_cancel("main".into(), "ccm:locale".into(), "[\"vi\"]".into(), None).is_ok());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn look_bounds_are_written_through_the_core_and_not_overwritten() {
    let (core, dir) = prepared("bounds");
    assert!(core.look_bounds().is_none());
    let b = BoundsDto { x: 5, y: 6, width: 800, height: 600, maximized: true };
    core.set_look_bounds(b.clone());
    core.ipc_dispatch("main".into(), "ccm:locale".into(), "[\"en\"]".into()).unwrap();
    assert_eq!(core.look_bounds(), Some(b.clone()));
    assert_eq!(appearance_bounds(dir.to_string_lossy().into_owned()), Some(b));
    let _ = std::fs::remove_dir_all(dir);
}
