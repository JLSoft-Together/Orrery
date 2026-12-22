use super::*;
use std::path::{Path, PathBuf};

struct World {
    base: PathBuf,
    store: DraftStore,
    roots: Vec<String>,
}

impl World {
    fn new(tag: &str) -> World {
        let base = std::env::temp_dir().join(format!("orrery-draft-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("repo")).expect("repo");
        std::fs::create_dir_all(base.join("out")).expect("out");
        let store = DraftStore::new(base.join("data"));
        let roots = vec![base.join("repo").to_string_lossy().into_owned()];
        World { base, store, roots }
    }

    fn file(&self, name: &str, text: &str) -> String {
        let p = self.base.join(name);
        std::fs::write(&p, text).expect("file");
        p.to_string_lossy().into_owned()
    }

    fn req(&self, path: &str, owner: &str, text: &str, seq: u64) -> Value {
        let base = std::fs::metadata(path).map(|m| mtime_ms(&m)).unwrap_or(0.0);
        json!({"path": path, "root": self.roots[0], "owner": owner, "text": text, "baseMtime": base, "seq": seq})
    }

    fn write(&self, path: &str, owner: &str, text: &str, seq: u64) -> Value {
        self.store.write(&self.req(path, owner, text, seq), &self.roots)
    }

    fn ask(&self, path: Option<&str>, live: &[&str], seen: &[&str]) -> Value {
        let mut req = json!({"live": live, "seen": seen});
        if let Some(p) = path {
            req["path"] = json!(p);
        }
        self.store.list(&req, &self.roots)
    }

    fn rows(&self, path: Option<&str>) -> Vec<Value> {
        self.ask(path, &[], &[])["drafts"].as_array().cloned().unwrap_or_default()
    }

    fn drop_of(&self, path: &str, owner: &str, seq: u64) -> Value {
        self.store.delete(&json!({"path": path, "owner": owner, "seq": seq}))
    }

    fn stored(&self, path: &str, owner: &str) -> PathBuf {
        self.store.file_of(&real_of(path).expect("real"), owner)
    }

    fn age(&self, file: &Path, ms: f64) {
        let at = std::time::SystemTime::now() - std::time::Duration::from_millis(ms as u64);
        std::fs::File::options().write(true).open(file).expect("open").set_modified(at).expect("mtime");
    }

    fn has(&self, path: &str, owner: &str) -> bool {
        self.stored(path, owner).exists()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

const A: &str = "0000000000000001";
const B: &str = "0000000000000002";

#[test]
fn a_draft_survives_a_new_store_and_reports_a_changed_file() {
    let w = World::new("crash");
    let file = w.file("repo/a.rs", "disk\n");
    assert_eq!(w.write(&file, A, "typed\n", 1)["ok"], json!(true));
    let again = DraftStore::new(w.base.join("data"));
    let rows = again.list(&json!({"path": file}), &w.roots)["drafts"].as_array().cloned().expect("rows");
    assert_eq!((rows.len(), rows[0]["changed"].clone()), (1, json!(false)));
    assert_eq!(again.read(&json!({"path": file, "owner": A}), &w.roots)["text"], json!("typed\n"));
    std::fs::write(&file, "theirs\n").expect("change");
    assert_eq!(w.rows(Some(&file))[0]["changed"], json!(true));
    std::fs::remove_file(&file).expect("remove");
    assert_eq!(w.rows(Some(&file))[0]["missing"], json!(true));
    assert_eq!(w.rows(None).len(), 1);
}

#[test]
fn a_later_write_keeps_the_hash_of_the_version_the_edit_started_from() {
    let w = World::new("base");
    let file = w.file("repo/a.rs", "disk\n");
    let first = w.req(&file, A, "one", 1);
    w.store.write(&first, &w.roots);
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(&file, "theirs\n").expect("change");
    let mut next = first.clone();
    next["text"] = json!("two");
    next["seq"] = json!(2);
    w.store.write(&next, &w.roots);
    assert_eq!(w.rows(Some(&file))[0]["changed"], json!(true));
    std::fs::write(&file, "disk\n").expect("back");
    assert_eq!(w.rows(Some(&file))[0]["changed"], json!(false));
}

#[test]
fn a_draft_equal_to_the_disk_text_is_dropped() {
    let w = World::new("same");
    let file = w.file("repo/a.rs", "disk\n");
    w.write(&file, A, "typed\n", 1);
    std::fs::write(&file, "typed\r\n").expect("saved");
    assert!(w.rows(Some(&file)).is_empty());
    assert!(w.rows(None).is_empty());
}

#[test]
fn paths_outside_the_roots_and_bad_owners_are_refused() {
    let w = World::new("outside");
    let file = w.file("out/a.rs", "x");
    assert_eq!(w.write(&file, A, "y", 1), fail("denied"));
    assert_eq!(w.write("relative.rs", A, "y", 1), fail("denied"));
    let file = w.file("repo/a.rs", "x");
    assert_eq!(w.write(&file, "../../../../etc", "y", 1), fail("denied"));
    let escape = format!("{}/../out/a.rs", w.roots[0]);
    assert_eq!(w.write(&escape, A, "y", 1), fail("denied"));
    assert_eq!(w.store.list(&json!({"path": escape}), &w.roots), fail("denied"));
    w.write(&file, A, "y", 1);
    assert_eq!(w.store.read(&json!({"path": file, "owner": A}), &[]), fail("denied"));
    assert!(!w.base.join("out/a.rs.json").exists());
}

#[cfg(unix)]
#[test]
fn a_link_leaving_the_root_is_refused_and_files_are_private() {
    use std::os::unix::fs::PermissionsExt;
    let w = World::new("mode");
    let outside = w.file("out/a.rs", "x");
    let link = w.base.join("repo/link.rs");
    std::os::unix::fs::symlink(&outside, &link).expect("link");
    assert_eq!(w.write(&link.to_string_lossy(), A, "y", 1), fail("denied"));
    let file = w.file("repo/a.rs", "x");
    w.write(&file, A, "y", 1);
    let stored = w.store.file_of(&real_of(&file).expect("real"), A);
    assert_eq!(std::fs::metadata(&stored).expect("meta").permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::metadata(stored.parent().expect("dir")).expect("meta").permissions().mode() & 0o777, 0o700);
}

#[test]
fn secret_files_and_big_text_get_no_draft() {
    let w = World::new("secret");
    for name in ["repo/.env", "repo/.env.local", "repo/release.jks", "repo/key.properties"] {
        let file = w.file(name, "a");
        assert_eq!(w.write(&file, A, "TOKEN=1", 1), fail("secret"), "{name}");
    }
    let file = w.file("repo/a.rs", "x");
    assert_eq!(w.write(&file, A, &"a".repeat(DRAFT_MAX_BYTES + 1), 1), fail("too-large"));
    assert!(w.rows(None).is_empty());
    assert_eq!(w.write(&file, A, &"a".repeat(DRAFT_MAX_BYTES), 1)["ok"], json!(true));
}

fn owner(i: usize) -> String {
    format!("{i:016x}")
}

#[test]
fn an_old_draft_goes_only_after_it_was_shown_and_its_owner_is_gone() {
    let w = World::new("age");
    let file = w.file("repo/a.rs", "x");
    w.write(&file, A, "old", 1);
    w.age(&w.stored(&file, A), DRAFT_MAX_AGE_MS + 1000.0);
    assert_eq!(w.rows(None).len(), 1, "never shown");
    assert_eq!(w.ask(None, &[], &[A])["drafts"].as_array().map(Vec::len), Some(1), "just shown");
    let marker = w.stored(&file, A).with_extension("seen");
    w.age(&marker, DRAFT_SEEN_GRACE_MS + 1000.0);
    assert_eq!(w.ask(None, &[A], &[])["drafts"].as_array().map(Vec::len), Some(1), "live owner");
    assert!(w.rows(None).is_empty());
    assert!(!marker.exists());
}

#[test]
fn a_new_write_forgets_that_the_older_text_was_shown() {
    let w = World::new("reshow");
    let file = w.file("repo/a.rs", "x");
    w.write(&file, A, "one", 1);
    w.ask(None, &[], &[A]);
    let marker = w.stored(&file, A).with_extension("seen");
    assert!(marker.exists());
    w.write(&file, A, "two", 2);
    assert!(!marker.exists());
}

#[test]
fn surplus_drafts_go_oldest_first_but_never_a_live_one() {
    let w = World::new("limit");
    let file = w.file("repo/a.rs", "x");
    for i in 0..DRAFT_KEEP {
        w.write(&file, &owner(i), "t", 1);
        w.age(&w.stored(&file, &owner(i)), ((DRAFT_KEEP - i) * 60_000) as f64);
    }
    let mut req = w.req(&file, &owner(100), "t", 1);
    req["live"] = json!([owner(0)]);
    assert_eq!(w.store.write(&req, &w.roots)["ok"], json!(true));
    assert!(w.has(&file, &owner(0)) && w.has(&file, &owner(100)));
    assert!(!w.has(&file, &owner(1)));
    assert!(w.has(&file, &owner(2)));
    assert_eq!(w.rows(None).len(), DRAFT_KEEP);
}

#[test]
fn a_write_made_while_exiting_does_not_prune() {
    let w = World::new("exit");
    let file = w.file("repo/a.rs", "x");
    for i in 0..DRAFT_KEEP {
        w.write(&file, &owner(i), "t", 1);
    }
    let mut req = w.req(&file, &owner(100), "t", 1);
    req["exit"] = json!(true);
    w.store.write(&req, &w.roots);
    assert_eq!(std::fs::read_dir(w.base.join("data/drafts")).expect("dir").count(), DRAFT_KEEP + 1);
}

#[test]
fn two_views_of_one_file_keep_their_own_draft_and_stale_requests_are_refused() {
    let w = World::new("two");
    let file = w.file("repo/a.rs", "x");
    w.write(&file, A, "from a", 5);
    w.write(&file, B, "from b", 6);
    assert_eq!(w.rows(Some(&file)).len(), 2);
    assert_eq!(w.write(&file, A, "older", 4), fail("stale"));
    assert_eq!(w.drop_of(&file, A, 4), fail("stale"));
    assert_eq!(w.store.read(&json!({"path": file, "owner": A}), &w.roots)["text"], json!("from a"));
    assert_eq!(w.drop_of(&file, A, 5)["ok"], json!(true));
    assert_eq!(w.rows(Some(&file)).len(), 1);
    assert_eq!(w.drop_of(&file, A, 7)["ok"], json!(true));
}

#[test]
fn a_live_draft_equal_to_the_disk_text_stays_on_disk() {
    let w = World::new("livesame");
    let file = w.file("repo/a.rs", "disk\n");
    w.write(&file, A, "disk\n", 1);
    assert_eq!(w.ask(Some(&file), &[A], &[])["drafts"].as_array().map(Vec::len), Some(0));
    assert!(w.has(&file, A));
}

#[cfg(unix)]
#[test]
fn a_link_to_a_secret_file_gets_no_draft_under_either_name() {
    let w = World::new("secretlink");
    let env = w.file("repo/.env", "A=1");
    let link = w.base.join("repo/notes.txt");
    std::os::unix::fs::symlink(&env, &link).expect("link");
    assert_eq!(w.write(&link.to_string_lossy(), A, "A=2", 1), fail("secret"));
    let plain = w.file("repo/plain.txt", "x");
    let named = w.base.join("repo/id_rsa");
    std::os::unix::fs::symlink(&plain, &named).expect("link");
    assert_eq!(w.write(&named.to_string_lossy(), A, "key", 1), fail("secret"));
    std::fs::create_dir_all(w.base.join("repo/.ssh")).expect("ssh");
    let inner = w.file("repo/.ssh/config", "x");
    assert_eq!(w.write(&inner, A, "y", 1), fail("secret"));
}
