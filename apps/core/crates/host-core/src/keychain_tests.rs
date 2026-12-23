use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde_json::{json, Value};

use super::*;
use crate::sync::lock;
use crate::testing::temp_core;
use crate::vault::SecretsError;

#[derive(Default, Clone)]
struct FakeSecrets {
    items: Arc<Mutex<HashMap<String, String>>>,
    denied: Arc<AtomicBool>,
}

impl Secrets for FakeSecrets {
    fn get(&self, name: &str) -> Result<Option<String>, SecretsError> {
        if self.denied.load(Ordering::SeqCst) {
            return Err(SecretsError);
        }
        Ok(lock(&self.items).get(name).cloned())
    }

    fn set(&self, name: &str, value: &str) -> bool {
        if self.denied.load(Ordering::SeqCst) {
            return false;
        }
        lock(&self.items).insert(name.into(), value.into());
        true
    }
}

fn call(core: &HostCore, method: &str, params: Value) -> Result<Value, String> {
    crate::hosts::call(core, None, method, &params).expect("known method")
}

fn wired(tag: &str, secrets: &FakeSecrets) -> (Arc<HostCore>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    install(&core, Box::new(secrets.clone()), Box::new(|| None));
    (core, dir)
}

#[test]
fn a_token_sealed_by_one_start_is_read_back_by_the_next() {
    let secrets = FakeSecrets::default();
    let (bare, dir0) = temp_core("kc-bare");
    assert_eq!(call(&bare, "keychain.available", json!({})), Err("no keychain".into()));
    let (core, dir) = wired("kc-round", &secrets);
    assert_eq!(call(&core, "keychain.available", json!({})), Ok(json!(true)));
    let sealed = call(&core, "keychain.seal", json!({ "plain": "ghp_secret" })).unwrap();
    assert!(!sealed.to_string().contains("ghp_secret"));
    let (next, dir2) = wired("kc-round2", &secrets);
    assert_eq!(call(&next, "keychain.unseal", json!({ "sealed": sealed })), Ok(json!("ghp_secret")));
    for d in [dir0, dir, dir2] {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[test]
fn a_refused_keychain_is_an_error_and_nothing_stored_is_lost() {
    let secrets = FakeSecrets::default();
    let (core, dir) = wired("kc-denied", &secrets);
    let sealed = call(&core, "keychain.seal", json!({ "plain": "t" })).unwrap();
    let kept = lock(&secrets.items).clone();
    let (next, dir2) = wired("kc-denied2", &secrets);
    secrets.denied.store(true, Ordering::SeqCst);
    assert_eq!(call(&next, "keychain.available", json!({})), Ok(json!(false)));
    assert_eq!(call(&next, "keychain.seal", json!({ "plain": "x" })), Err("seal failed".into()));
    assert_eq!(call(&next, "keychain.unseal", json!({ "sealed": sealed })), Err("unseal failed".into()));
    assert_eq!(*lock(&secrets.items), kept);
    secrets.denied.store(false, Ordering::SeqCst);
    assert_eq!(call(&next, "keychain.unseal", json!({ "sealed": sealed })), Ok(json!("t")));
    for d in [dir, dir2] {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[test]
fn an_isolated_service_is_never_the_real_one() {
    for asked in [None, Some(""), Some("  "), Some("Orrery"), Some(" Orrery "), Some("orrery")] {
        assert_eq!(isolated_service(asked), DEV_SERVICE, "{asked:?}");
    }
    assert_eq!(isolated_service(Some("Orrery E2E")), "Orrery E2E");
    assert_ne!(DEV_SERVICE, KEYRING_SERVICE);
}
