use super::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default, Clone)]
struct Os {
    items: Arc<Mutex<HashMap<String, String>>>,
    reads: Arc<AtomicUsize>,
    writes: Arc<AtomicUsize>,
    deletes: Arc<AtomicUsize>,
    fail_read: Arc<AtomicBool>,
    fail_write: Arc<AtomicBool>,
    elapsed: Arc<Mutex<Duration>>,
}

impl KeyStore for Os {
    fn read(&self, name: &str) -> Read {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if self.fail_read.load(Ordering::SeqCst) {
            return Read::Failed;
        }
        match lock(&self.items).get(name) {
            Some(v) => Read::Found(Zeroizing::new(v.clone())),
            None => Read::Missing,
        }
    }

    fn write(&self, name: &str, value: &str) -> bool {
        self.writes.fetch_add(1, Ordering::SeqCst);
        if self.fail_write.load(Ordering::SeqCst) {
            return false;
        }
        lock(&self.items).insert(name.into(), value.into());
        true
    }

    fn delete(&self, name: &str) -> bool {
        self.deletes.fetch_add(1, Ordering::SeqCst);
        lock(&self.items).remove(name);
        true
    }
}

impl Os {
    fn bundle(&self) -> BTreeMap<String, String> {
        lock(&self.items).get(BUNDLE).and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default()
    }
}

fn n(c: &Arc<AtomicUsize>) -> usize {
    c.load(Ordering::SeqCst)
}

fn store(os: &Os) -> Arc<SecretStore> {
    let base = Instant::now();
    let elapsed = os.elapsed.clone();
    Arc::new(SecretStore::with_clock(Box::new(os.clone()), Box::new(move || base + *lock(&elapsed))))
}

fn advance(os: &Os, by: Duration) {
    *lock(&os.elapsed) += by;
}

fn found(r: Read) -> Option<String> {
    match r {
        Read::Found(v) => Some(v.as_str().to_owned()),
        _ => None,
    }
}

#[test]
fn many_gets_and_sets_read_the_os_store_once() {
    let os = Os::default();
    let s = store(&os);
    assert!(matches!(s.fetch(vault::MASTER), Read::Missing));
    let reads = n(&os.reads);
    assert_eq!(reads, 1 + BUNDLED.len());
    for i in 0..5 {
        assert!(s.put(keys::NOISE_SECRET, Some(&format!("n{i}"))));
        assert_eq!(found(s.fetch(keys::NOISE_SECRET)).as_deref(), Some(format!("n{i}").as_str()));
        assert!(matches!(s.fetch(keys::CF_TOKEN_SECRET), Read::Missing));
    }
    assert_eq!(n(&os.reads) - reads, 5);
    assert_eq!(n(&os.writes), 5);
    assert!(s.put(keys::NOISE_SECRET, Some("n4")));
    assert_eq!(n(&os.writes), 5);
    let items = lock(&os.items).keys().cloned().collect::<Vec<_>>();
    assert_eq!(items, vec![BUNDLE.to_owned()]);
}

#[test]
fn a_restart_reads_the_bundle_once_and_nothing_else() {
    let os = Os::default();
    assert!(store(&os).put(vault::MASTER, Some("m")));
    let before = n(&os.reads);
    let s = store(&os);
    assert_eq!(found(s.fetch(vault::MASTER)).as_deref(), Some("m"));
    assert!(matches!(s.fetch(keys::SIGN_SECRET), Read::Missing));
    assert_eq!(n(&os.reads) - before, 1);
}

#[test]
fn old_items_move_into_one_bundle_and_are_deleted() {
    let os = Os::default();
    for (i, name) in BUNDLED.iter().enumerate() {
        lock(&os.items).insert((*name).into(), format!("v{i}"));
    }
    let s = store(&os);
    assert_eq!(found(s.fetch(keys::VAPID_SECRET)).as_deref(), Some("v5"));
    let bundle = os.bundle();
    assert_eq!(bundle.len(), BUNDLED.len());
    for (i, name) in BUNDLED.iter().enumerate() {
        assert_eq!(bundle.get(*name), Some(&format!("v{i}")));
    }
    assert_eq!(lock(&os.items).len(), 1);
    assert_eq!(n(&os.deletes), BUNDLED.len());
    assert_eq!(n(&os.writes), 1);
}

fn keeping(os: &Os) -> Arc<SecretStore> {
    Arc::new(SecretStore::new(Box::new(os.clone())).keeping_old_items())
}

#[test]
fn the_app_store_leaves_the_items_an_older_orrery_still_reads() {
    let os = Os::default();
    for (i, name) in BUNDLED.iter().enumerate() {
        lock(&os.items).insert((*name).into(), format!("v{i}"));
    }
    let s = keeping(&os);
    assert_eq!(found(s.fetch(vault::MASTER)).as_deref(), Some("v0"));
    assert_eq!(os.bundle().len(), BUNDLED.len());
    assert!(s.put(keys::RELAY_SECRET, Some("new")));
    for (i, name) in BUNDLED.iter().enumerate() {
        assert_eq!(lock(&os.items).get(*name), Some(&format!("v{i}")), "{name}");
    }
    assert_eq!(n(&os.deletes), 0);
    assert_eq!(found(keeping(&os).fetch(keys::RELAY_SECRET)).as_deref(), Some("new"));
}

#[test]
fn kept_items_survive_a_bundle_write_that_failed_first() {
    let os = Os::default();
    lock(&os.items).insert(vault::MASTER.into(), "m".into());
    os.fail_write.store(true, Ordering::SeqCst);
    let s = keeping(&os);
    assert_eq!(found(s.fetch(vault::MASTER)).as_deref(), Some("m"));
    os.fail_write.store(false, Ordering::SeqCst);
    assert!(s.put(keys::SIGN_SECRET, Some("s")));
    assert_eq!(lock(&os.items).get(vault::MASTER).cloned().as_deref(), Some("m"));
}

#[test]
fn a_secret_the_user_removes_is_also_removed_from_the_old_item() {
    let os = Os::default();
    lock(&os.items).insert(keys::CF_TOKEN_SECRET.into(), "tok".into());
    let s = keeping(&os);
    assert!(s.put(keys::CF_TOKEN_SECRET, None));
    assert!(!os.bundle().contains_key(keys::CF_TOKEN_SECRET));
    assert!(!lock(&os.items).contains_key(keys::CF_TOKEN_SECRET));
}

#[test]
fn a_failed_read_during_migration_writes_and_deletes_nothing() {
    let os = Os::default();
    lock(&os.items).insert(vault::MASTER.into(), "m".into());
    os.fail_read.store(true, Ordering::SeqCst);
    let s = store(&os);
    assert!(matches!(s.fetch(vault::MASTER), Read::Failed));
    assert!(!s.put(vault::MASTER, Some("fresh")));
    assert!(!s.put(keys::NOISE_SECRET, None));
    assert_eq!((n(&os.writes), n(&os.deletes)), (0, 0));
    assert_eq!(lock(&os.items).get(vault::MASTER).cloned().as_deref(), Some("m"));
    os.fail_read.store(false, Ordering::SeqCst);
    advance(&os, RETRY_AFTER);
    assert_eq!(found(s.fetch(vault::MASTER)).as_deref(), Some("m"));
    assert_eq!(os.bundle().get(vault::MASTER).map(String::as_str), Some("m"));
}

#[test]
fn a_failed_bundle_read_never_overwrites_it() {
    let os = Os::default();
    assert!(store(&os).put(keys::RELAY_SECRET, Some("r")));
    let writes = n(&os.writes);
    os.fail_read.store(true, Ordering::SeqCst);
    let s = store(&os);
    assert!(matches!(s.fetch(keys::RELAY_SECRET), Read::Failed));
    assert!(!s.put(keys::RELAY_SECRET, Some("new")));
    assert_eq!(n(&os.writes), writes);
    assert_eq!(os.bundle().get(keys::RELAY_SECRET).map(String::as_str), Some("r"));
}

#[test]
fn a_corrupt_bundle_is_a_failure_not_a_fresh_start() {
    let os = Os::default();
    lock(&os.items).insert(BUNDLE.into(), "not json".into());
    let s = store(&os);
    assert!(matches!(s.fetch(vault::MASTER), Read::Failed));
    assert!(!s.put(vault::MASTER, Some("x")));
    assert_eq!(lock(&os.items).get(BUNDLE).cloned().as_deref(), Some("not json"));
}

#[test]
fn old_items_stay_until_a_bundle_write_succeeds() {
    let os = Os::default();
    lock(&os.items).insert(keys::SIGN_SECRET.into(), "s".into());
    os.fail_write.store(true, Ordering::SeqCst);
    let s = store(&os);
    assert_eq!(found(s.fetch(keys::SIGN_SECRET)).as_deref(), Some("s"));
    assert!(!s.put(vault::MASTER, Some("m")));
    assert_eq!(n(&os.deletes), 0);
    assert!(lock(&os.items).contains_key(keys::SIGN_SECRET));
    os.fail_write.store(false, Ordering::SeqCst);
    assert!(s.put(vault::MASTER, Some("m")));
    assert!(!lock(&os.items).contains_key(keys::SIGN_SECRET));
    let bundle = os.bundle();
    assert_eq!((bundle.get(keys::SIGN_SECRET).map(String::as_str), bundle.get(vault::MASTER).map(String::as_str)), (Some("s"), Some("m")));
}

#[test]
fn deleting_removes_the_name_from_the_bundle() {
    let os = Os::default();
    let s = store(&os);
    assert!(KeyStore::write(&s, keys::CF_TOKEN_SECRET, "tok"));
    assert!(KeyStore::delete(&s, keys::CF_TOKEN_SECRET));
    assert!(matches!(KeyStore::read(&s, keys::CF_TOKEN_SECRET), Read::Missing));
    assert!(!os.bundle().contains_key(keys::CF_TOKEN_SECRET));
}

#[test]
fn names_outside_the_bundle_go_straight_to_the_os_store() {
    let os = Os::default();
    lock(&os.items).insert("orrery-fcm-sa".into(), "{}".into());
    let s = store(&os);
    assert_eq!(found(s.fetch("orrery-fcm-sa")).as_deref(), Some("{}"));
    assert!(s.put("orrery-fcm-sa", None));
    assert!(!lock(&os.items).contains_key("orrery-fcm-sa"));
    assert!(!lock(&os.items).contains_key(BUNDLE));
}

#[test]
fn the_vault_and_remote_views_share_one_cache() {
    let os = Os::default();
    let s = store(&os);
    let vault_view: &dyn Secrets = &s;
    let remote_view: &dyn KeyStore = &s;
    assert!(vault_view.set(vault::MASTER, "m"));
    assert!(remote_view.write(keys::NOISE_SECRET, "n"));
    assert_eq!(vault_view.get(keys::NOISE_SECRET), Ok(Some("n".into())));
    assert_eq!(found(remote_view.read(vault::MASTER)).as_deref(), Some("m"));
    assert_eq!(n(&os.reads), 1 + BUNDLED.len() + 2);
}

#[test]
fn after_a_failed_read_the_os_store_is_left_alone_for_a_minute() {
    let os = Os::default();
    lock(&os.items).insert(vault::MASTER.into(), "m".into());
    os.fail_read.store(true, Ordering::SeqCst);
    let s = store(&os);
    assert!(matches!(s.fetch(vault::MASTER), Read::Failed));
    let reads = n(&os.reads);
    os.fail_read.store(false, Ordering::SeqCst);
    for _ in 0..10 {
        assert!(matches!(s.fetch(vault::MASTER), Read::Failed));
        assert!(!s.put(keys::NOISE_SECRET, Some("n")));
    }
    advance(&os, RETRY_AFTER - Duration::from_secs(1));
    assert!(matches!(s.fetch(vault::MASTER), Read::Failed));
    assert_eq!(n(&os.reads), reads);
    assert_eq!((n(&os.writes), n(&os.deletes)), (0, 0));
    advance(&os, Duration::from_secs(1));
    assert_eq!(found(s.fetch(vault::MASTER)).as_deref(), Some("m"));
    assert!(n(&os.reads) > reads);
}

#[test]
fn a_full_bundle_fits_the_windows_credential_limit() {
    let b64 = |len: usize| {
        use base64::Engine;
        let mut raw = vec![0u8; len];
        getrandom::fill(&mut raw).unwrap();
        base64::engine::general_purpose::STANDARD.encode(raw)
    };
    let vapid = ring::signature::EcdsaKeyPair::generate_pkcs8(&ring::signature::ECDSA_P256_SHA256_FIXED_SIGNING, &ring::rand::SystemRandom::new()).unwrap();
    let vapid = {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD.encode(vapid.as_ref())
    };
    let values = [
        (vault::MASTER, b64(32)),
        (vault::LEGACY, vault::LegacyKey::Gcm([7; 32]).encode()),
        (keys::NOISE_SECRET, b64(32)),
        (keys::RELAY_SECRET, b64(32)),
        (keys::SIGN_SECRET, b64(32)),
        (keys::VAPID_SECRET, vapid),
        (keys::FCM_MASTER_SECRET, b64(32)),
        (keys::CF_TOKEN_SECRET, "x".repeat(53)),
    ];
    let map: Map = values.into_iter().map(|(k, v)| (k.to_owned(), Zeroizing::new(v))).collect();
    assert_eq!(map.len(), BUNDLED.len());
    let text = encode(&map).unwrap();
    assert!(text.len() * 2 < 2560, "{}", text.len());
}
