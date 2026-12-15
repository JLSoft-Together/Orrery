use super::*;
use aes::cipher::BlockEncryptMut;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default, Clone)]
struct Mem(Arc<Mutex<HashMap<String, String>>>, Arc<AtomicBool>, Arc<AtomicBool>, Arc<std::sync::atomic::AtomicUsize>);

impl Secrets for Mem {
    fn get(&self, name: &str) -> Result<Option<String>, SecretsError> {
        if self.2.load(Ordering::SeqCst) {
            return Err(SecretsError);
        }
        Ok(lock(&self.0).get(name).cloned())
    }
    fn set(&self, name: &str, value: &str) -> bool {
        self.3.fetch_add(1, Ordering::SeqCst);
        if self.1.load(Ordering::SeqCst) {
            return false;
        }
        lock(&self.0).insert(name.into(), value.into());
        true
    }
}

fn vault(mem: &Mem, legacy: Option<LegacyKey>) -> Vault {
    Vault::new(Box::new(mem.clone()), Box::new(move || legacy))
}

fn electron_win(key: [u8; 32], plain: &str) -> String {
    let nonce = [7u8; 12];
    let ct = Aes256Gcm::new(&key.into()).encrypt(Nonce::from_slice(&nonce), plain.as_bytes()).unwrap();
    let mut out = b"v10".to_vec();
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    B64.encode(out)
}

fn electron_mac(password: &str, plain: &str) -> String {
    let key = mac_key(password);
    let ct = cbc::Encryptor::<aes::Aes128>::new(&key.into(), &[b' '; 16].into()).encrypt_padded_vec_mut::<Pkcs7>(plain.as_bytes());
    let mut out = b"v10".to_vec();
    out.extend_from_slice(&ct);
    B64.encode(out)
}

#[test]
fn seal_and_unseal_round_trip_through_one_master_key() {
    let mem = Mem::default();
    let v = vault(&mem, None);
    assert!(v.available());
    let a = v.seal("ghp_secret").unwrap();
    let b = v.seal("ghp_secret").unwrap();
    assert!(a.starts_with(PREFIX));
    assert_ne!(a, b);
    assert!(!a.contains("ghp_secret"));
    assert_eq!(v.unseal(&a).unwrap(), "ghp_secret");
    let again = vault(&mem, None);
    assert_eq!(again.unseal(&b).unwrap(), "ghp_secret");
    assert_eq!(lock(&mem.0).len(), 1);
}

#[test]
fn a_broken_or_foreign_value_is_an_error_not_a_panic() {
    let mem = Mem::default();
    let v = vault(&mem, None);
    let sealed = v.seal("x").unwrap();
    let mut cut = sealed.clone();
    cut.truncate(sealed.len() - 4);
    assert_eq!(v.unseal(&cut), Err(UnsealError::Broken));
    assert_eq!(v.unseal("o1:!!"), Err(UnsealError::Broken));
    assert_eq!(v.unseal("o1:"), Err(UnsealError::Broken));
    assert_eq!(vault(&Mem::default(), None).unseal(&sealed), Err(UnsealError::Broken));
    assert_eq!(v.unseal("not base64 ***"), Err(UnsealError::Broken));
    assert_eq!(v.unseal(&electron_win([1; 32], "t")), Err(UnsealError::Legacy));
}

#[test]
fn electron_windows_ciphertext_is_read_and_its_key_kept_in_the_keyring() {
    let key = [9u8; 32];
    let mem = Mem::default();
    let v = vault(&mem, Some(LegacyKey::Gcm(key)));
    assert_eq!(v.unseal(&electron_win(key, "ghp_old")).unwrap(), "ghp_old");
    assert_eq!(lock(&mem.0).get(LEGACY).cloned(), Some(LegacyKey::Gcm(key).encode()));
    let later = vault(&mem, None);
    assert_eq!(later.unseal(&electron_win(key, "tg")).unwrap(), "tg");
    assert_eq!(later.unseal(&electron_win([2; 32], "tg")), Err(UnsealError::Legacy));
}

#[test]
fn electron_mac_ciphertext_uses_the_keychain_password() {
    let key = mac_key("pa55word==");
    let v = vault(&Mem::default(), Some(LegacyKey::Cbc(key)));
    assert_eq!(v.unseal(&electron_mac("pa55word==", "ghp_mac")).unwrap(), "ghp_mac");
    assert_eq!(v.unseal(&electron_mac("other", "ghp_mac")), Err(UnsealError::Legacy));
}

#[test]
fn a_keyring_that_refuses_writes_means_no_sealing() {
    let mem = Mem::default();
    mem.1.store(true, Ordering::SeqCst);
    let v = vault(&mem, None);
    assert!(!v.available());
    assert!(v.seal("x").is_none());
}

#[test]
fn legacy_keys_encode_both_ways_and_reject_junk() {
    for k in [LegacyKey::Gcm([3; 32]), LegacyKey::Cbc([4; 16])] {
        assert_eq!(LegacyKey::decode(&k.encode()), Some(k));
    }
    assert_eq!(LegacyKey::decode("gcm:AAAA"), None);
    assert_eq!(LegacyKey::decode("xyz:AAAA"), None);
    assert_eq!(LegacyKey::decode("nothing"), None);
    assert!(legacy_decrypt(LegacyKey::Gcm([0; 32]), b"v10short").is_none());
    assert!(legacy_decrypt(LegacyKey::Cbc([0; 16]), b"v11whatever0000000").is_none());
}

#[test]
fn a_failing_keychain_read_never_replaces_the_master_key() {
    let mem = Mem::default();
    let sealed = vault(&mem, None).seal("ghp_keep").unwrap();
    let stored = lock(&mem.0).get(MASTER).cloned();
    let sets = mem.3.load(Ordering::SeqCst);
    mem.2.store(true, Ordering::SeqCst);
    let v = vault(&mem, None);
    assert!(!v.available());
    assert!(v.seal("x").is_none());
    assert_eq!(v.unseal(&sealed), Err(UnsealError::Broken));
    assert_eq!(mem.3.load(Ordering::SeqCst), sets);
    assert_eq!(lock(&mem.0).get(MASTER).cloned(), stored);
    mem.2.store(false, Ordering::SeqCst);
    assert!(v.available());
    assert_eq!(v.unseal(&sealed).unwrap(), "ghp_keep");
    assert_eq!(mem.3.load(Ordering::SeqCst), sets);
    assert_eq!(lock(&mem.0).get(MASTER).cloned(), stored);
}

#[test]
fn a_missing_entry_still_creates_the_master_key() {
    let mem = Mem::default();
    let v = vault(&mem, None);
    assert!(v.available());
    assert_eq!(mem.3.load(Ordering::SeqCst), 1);
    assert!(lock(&mem.0).get(MASTER).and_then(|s| key32(s)).is_some());
}

#[test]
fn a_failing_legacy_read_does_not_overwrite_the_stored_legacy_key() {
    let key = [9u8; 32];
    let mem = Mem::default();
    lock(&mem.0).insert(LEGACY.into(), LegacyKey::Gcm(key).encode());
    mem.2.store(true, Ordering::SeqCst);
    let v = vault(&mem, Some(LegacyKey::Gcm([5; 32])));
    assert_eq!(v.unseal(&electron_win(key, "tg")), Err(UnsealError::Legacy));
    assert_eq!(mem.3.load(Ordering::SeqCst), 0);
    assert_eq!(lock(&mem.0).get(LEGACY).cloned(), Some(LegacyKey::Gcm(key).encode()));
    mem.2.store(false, Ordering::SeqCst);
    assert_eq!(v.unseal(&electron_win(key, "tg")).unwrap(), "tg");
    assert_eq!(mem.3.load(Ordering::SeqCst), 0);
}

#[test]
fn warnings_fire_once() {
    let v = vault(&Mem::default(), None);
    assert!(v.first_warning());
    assert!(!v.first_warning());
}

#[test]
fn the_electron_keychain_is_retried_until_found_and_never_read_after_its_key_is_kept() {
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = |calls: &Arc<std::sync::atomic::AtomicUsize>, key: Option<LegacyKey>| -> LegacySource {
        let calls = calls.clone();
        Box::new(move || {
            calls.fetch_add(1, Ordering::SeqCst);
            key
        })
    };
    let missing = Vault::new(Box::new(Mem::default()), counted(&calls, None));
    assert_eq!(missing.unseal(&electron_win([1; 32], "a")), Err(UnsealError::Legacy));
    assert_eq!(missing.unseal(&electron_win([1; 32], "b")), Err(UnsealError::Legacy));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let key = [9u8; 32];
    let mem = Mem::default();
    let first = Vault::new(Box::new(mem.clone()), counted(&calls, Some(LegacyKey::Gcm(key))));
    assert_eq!(first.unseal(&electron_win(key, "x")).unwrap(), "x");
    assert_eq!(first.unseal(&electron_win(key, "x2")).unwrap(), "x2");
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    let later = Vault::new(Box::new(mem), counted(&calls, Some(LegacyKey::Gcm(key))));
    assert_eq!(later.unseal(&electron_win(key, "y")).unwrap(), "y");
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}
