use super::*;
use crate::remote::test_util::temp_dir;

fn file(tag: &str, size: usize) -> PathBuf {
    let dir = temp_dir(tag);
    let path = dir.join("app-release.apk");
    let bytes: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn a_ticket_streams_every_chunk_once_to_the_first_phone_only() {
    let size = (CHUNK * 2 + 10) as usize;
    let path = file("apk-relay-once", size);
    let book = Book::default();
    let (t, exp) = book.issue(path.clone(), size as u64, 100).unwrap();
    assert_eq!(exp, 100 + TTL);
    assert!(valid_ticket(&t));
    let mut got = Vec::new();
    for (i, offset) in [0, CHUNK, CHUNK * 2].into_iter().enumerate() {
        let g = book.claim(&t, "phone-a", offset, 110).unwrap();
        assert_eq!(g.last, i == 2);
        assert_eq!(book.claim(&t, "phone-b", 0, 110).err(), if i == 2 { Some("expired") } else { Some("used") });
        got.extend(read_chunk(&g, offset).unwrap());
    }
    assert_eq!(got, std::fs::read(&path).unwrap());
    assert_eq!(book.claim(&t, "phone-a", 0, 111), Err("expired"));
    assert_eq!(book.len(), 0);
}

#[test]
fn bad_offsets_unknown_or_expired_tickets_and_changed_files_are_refused() {
    let path = file("apk-relay-bad", 100);
    let book = Book::default();
    let (t, _) = book.issue(path.clone(), 100, 0).unwrap();
    assert_eq!(book.claim(&t, "p", 7, 1), Err("invalid"));
    assert_eq!(book.claim(&t, "p", CHUNK, 1), Err("invalid"));
    assert_eq!(book.claim("short", "p", 0, 1), Err("invalid"));
    assert_eq!(book.claim("AAAAAAAAAAAAAAAAAAAAAA", "p", 0, 1), Err("expired"));
    assert_eq!(book.claim(&t, "", 0, 1), Err("invalid"));
    let (late, _) = book.issue(path.clone(), 100, 0).unwrap();
    assert_eq!(book.claim(&late, "p", 0, TTL), Err("expired"));
    let (changed, _) = book.issue(path.clone(), 100, 0).unwrap();
    std::fs::write(&path, b"other").unwrap();
    let g = book.claim(&changed, "p", 0, 1).unwrap();
    assert_eq!(read_chunk(&g, 0), Err("gone"));
}

#[test]
fn binding_extends_the_deadline_and_the_book_keeps_at_most_four_slots() {
    let path = file("apk-relay-slots", 10);
    let book = Book::default();
    let (t, _) = book.issue(path.clone(), CHUNK * 3, 0).unwrap();
    assert!(book.claim(&t, "p", 0, TTL - 1).is_ok());
    assert!(book.claim(&t, "p", CHUNK, TTL + 100).is_ok());
    for _ in 0..SLOTS {
        book.issue(path.clone(), 10, TTL + 100).unwrap();
    }
    assert_eq!(book.len(), SLOTS);
    assert!(book.claim(&t, "p", CHUNK * 2, TTL + 101).is_ok());
}

#[test]
fn the_reply_carries_standard_base64_and_the_end_flag() {
    let g = Grant { path: PathBuf::new(), size: 3, len: 3, last: true };
    let v = chunk_reply("7", &g, 0, b"abc");
    assert_eq!(v, json!({ "re": "7", "ok": true, "b64": "YWJj", "offset": 0, "total": 3, "eof": true }));
}
