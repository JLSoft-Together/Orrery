use super::*;
use std::sync::atomic::AtomicUsize;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("core-prefs-store-{name}-{}-{}", std::process::id(), now_ms()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn set(key: &str, value: &str) -> PrefOp {
    PrefOp::Set { key: key.into(), value: value.into() }
}

#[test]
fn panic_while_prefs_locked_still_exits() {
    let dir = tmp("panic");
    let prefs = Prefs::open(&dir).unwrap();
    prefs.apply(&[set("ccm.a", "1")]).unwrap();
    let held = lock(&prefs.state);
    let start = Instant::now();
    let got = prefs.flush_on_panic(Duration::from_millis(200));
    let took = start.elapsed();
    drop(held);
    assert_eq!(got, Err(PrefsError::Busy));
    assert!(took >= Duration::from_millis(190) && took < Duration::from_secs(2), "{took:?}");
    assert!(prefs.is_dirty());
    prefs.flush_on_panic(Duration::from_millis(200)).unwrap();
    assert!(dir.join(crate::file::FILE).exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_poisoned_lock_still_flushes() {
    let dir = tmp("poison");
    let prefs = Arc::new(Prefs::open(&dir).unwrap());
    prefs.apply(&[set("ccm.a", "1")]).unwrap();
    let p = prefs.clone();
    let _ = std::thread::spawn(move || {
        let _g = p.state.lock().unwrap();
        panic!("poison");
    })
    .join();
    prefs.flush_on_panic(Duration::from_millis(200)).unwrap();
    assert_eq!(Prefs::open(&dir).unwrap().get("ccm.a").as_deref(), Some("1"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn two_writer_threads_lose_nothing() {
    let dir = tmp("threads");
    let prefs = Arc::new(Prefs::open(&dir).unwrap());
    let handles: Vec<_> = (0..2)
        .map(|t| {
            let p = prefs.clone();
            std::thread::spawn(move || {
                for i in 0..200 {
                    p.apply(&[set(&format!("ccm.t{t}.k{i}"), &format!("{t}-{i}"))]).unwrap();
                    if i % 17 == 0 {
                        p.flush().unwrap();
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    prefs.flush().unwrap();
    let back = Prefs::open(&dir).unwrap();
    let snap = back.snapshot();
    assert_eq!(snap.values.len(), 400);
    assert_eq!(snap.rev, 400);
    let mut revs: Vec<u64> = snap.revs.values().copied().collect();
    revs.sort_unstable();
    revs.dedup();
    assert_eq!(revs.len(), 400);
    assert!(!dir.join(crate::file::TMP).exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn subscribers_hear_changed_keys_outside_the_lock() {
    let dir = tmp("subs");
    let prefs = Arc::new(Prefs::open(&dir).unwrap());
    let seen = Arc::new(AtomicUsize::new(0));
    let (p, s) = (prefs.clone(), seen.clone());
    let id = prefs.subscribe(Box::new(move |keys| {
        assert!(p.get(&keys[0]).is_some());
        s.fetch_add(keys.len(), Ordering::SeqCst);
    }));
    prefs.apply(&[set("ccm.a", "1"), set("ccm.b", "2"), set("ccm.a", "1")]).unwrap();
    prefs.apply(&[set("ccm.a", "1")]).unwrap();
    assert_eq!(seen.load(Ordering::SeqCst), 2);
    prefs.unsubscribe(id);
    prefs.apply(&[set("ccm.c", "3")]).unwrap();
    assert_eq!(seen.load(Ordering::SeqCst), 2);
    let _ = std::fs::remove_dir_all(dir);
}
