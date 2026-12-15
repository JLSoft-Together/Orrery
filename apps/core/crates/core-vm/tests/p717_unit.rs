use core_vm::diff_comments::model::CommentSide;
use core_vm::diff_comments::notes_prompt::{notes_prompt, prefill_plan, DiffNote, NotesLabels, NotesStore, PrefillPlan, NOTES_MAX, NOTES_PROMPT_MAX};
use core_vm::prompts::insert::{InsertRefusal, InsertTarget};

fn note(id: &str, path: &str, side: CommentSide, line: i64, code: &str, text: &str, at: f64) -> DiffNote {
    DiffNote { id: id.into(), path: path.into(), side, line, hunk: None, code: code.into(), text: text.into(), at }
}

fn more(n: usize) -> String {
    format!("+{n} more")
}

fn labels<'a>(more: &'a dyn Fn(usize) -> String) -> NotesLabels<'a> {
    NotesLabels { head: "Notes on the diff:", removed: "(removed)", more, home: "/home/me", platform: "linux" }
}

fn units(s: &str) -> usize {
    s.encode_utf16().count()
}

#[test]
fn one_file_lists_path_line_code_and_note() {
    let n = DiffNote { hunk: Some("@@ -10,2 +10,3 @@".into()), ..note("a", "src/api.ts", CommentSide::New, 12, "const retry = 3", "Make this 500ms", 1.0) };
    let m: &dyn Fn(usize) -> String = &more;
    let p = notes_prompt(&[n], &labels(m));
    assert_eq!(p.text, "Notes on the diff:\n\n1. src/api.ts:12 @@ -10,2 +10,3 @@\n   ```\n   const retry = 3\n   ```\n   Make this 500ms");
    assert_eq!(p.omitted, 0);
}

#[test]
fn many_files_sort_by_path_then_new_before_old_then_line_and_skip_blank_notes() {
    let list = vec![
        note("1", "b.ts", CommentSide::New, 5, "", "b five", 1.0),
        note("2", "a.ts", CommentSide::Old, 2, "old line", "removed one", 2.0),
        note("3", "a.ts", CommentSide::New, 9, "", "a nine", 3.0),
        note("4", "a.ts", CommentSide::New, 3, "", "a three", 4.0),
        note("5", "a.ts", CommentSide::New, 1, "", "   \n ", 5.0),
    ];
    let m: &dyn Fn(usize) -> String = &more;
    let text = notes_prompt(&list, &labels(m)).text;
    let heads: Vec<&str> = text.lines().filter(|l| l.chars().next().is_some_and(|c| c.is_ascii_digit())).collect();
    assert_eq!(heads, ["1. a.ts:3", "2. a.ts:9", "3. a.ts:2 (removed)", "4. b.ts:5"]);
    assert!(notes_prompt(&[note("x", "a", CommentSide::New, 1, "", " ", 0.0)], &labels(m)).text.is_empty());
}

#[test]
fn prompt_masks_secret() {
    let n = note("a", "/home/me/app/.env.ts", CommentSide::New, 1, "const key = 'sk-abcdefghijklmnop1234567890'", "password: hunter22secret is wrong", 1.0);
    let m: &dyn Fn(usize) -> String = &more;
    let p = notes_prompt(&[n], &labels(m));
    assert!(!p.text.contains("sk-abcdefghijklmnop1234567890"), "{}", p.text);
    assert!(!p.text.contains("hunter22secret"), "{}", p.text);
    assert!(!p.text.contains("/home/me"), "{}", p.text);
}

#[test]
fn prompt_stops_at_max_with_a_more_line_and_never_exceeds_it() {
    let body = "note text ".repeat(70);
    let list: Vec<DiffNote> = (0..30).map(|i| note(&format!("n{i}"), "f.ts", CommentSide::New, i + 1, "", &body, i as f64)).collect();
    let m: &dyn Fn(usize) -> String = &more;
    let p = notes_prompt(&list, &labels(m));
    assert!(units(&p.text) <= NOTES_PROMPT_MAX);
    assert!(p.omitted > 0 && p.omitted < 30);
    assert!(p.text.ends_with(&more(p.omitted)));
    let heads = p.text.lines().filter(|l| l.starts_with(|c: char| c.is_ascii_digit()) && l.contains(". f.ts:")).count();
    assert_eq!(heads, 30 - p.omitted);
}

#[test]
fn snippet_keeps_four_lines_of_200_columns_and_handles_crlf() {
    let code = (1..=6).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\r\n");
    let long = "ab cd ".repeat(50);
    let m: &dyn Fn(usize) -> String = &more;
    let text = notes_prompt(&[note("a", "f", CommentSide::New, 1, &code, "ok", 1.0), note("b", "g", CommentSide::New, 1, &long, "ok", 2.0)], &labels(m)).text;
    assert!(text.contains("line4") && !text.contains("line5"));
    assert!(!text.contains('\r'));
    assert!(text.contains(&format!("{}…", "ab cd ".repeat(50).chars().take(200).collect::<String>())));
}

#[test]
fn notes_are_kept_per_checkpoint_and_capped() {
    let mut store = NotesStore::default();
    store.put("cp1", note("a", "f", CommentSide::New, 1, "", "one", 1.0));
    store.put("cp1", note("a", "f", CommentSide::New, 1, "", "one edited", 2.0));
    store.put("cp2", note("b", "f", CommentSide::New, 2, "", "two", 3.0));
    assert_eq!(store.notes("cp1").len(), 1);
    assert_eq!(store.notes("cp1")[0].text, "one edited");
    assert_eq!(store.notes("cp2").len(), 1);
    assert!(store.notes("none").is_empty());
    assert!(store.remove("cp2", "b"));
    assert!(!store.remove("cp2", "b"));
    assert!(!store.by_checkpoint.contains_key("cp2"));
    for i in 0..NOTES_MAX + 5 {
        store.put("cp3", note(&format!("n{i}"), "f", CommentSide::New, 1, "", "t", 0.0));
    }
    assert_eq!(store.notes("cp3").len(), NOTES_MAX);
    assert_eq!(store.notes("cp3")[0].id, "n5");
    store.clear("cp3");
    assert!(store.notes("cp3").is_empty());
}

#[test]
fn prompt_never_submits() {
    let m: &dyn Fn(usize) -> String = &more;
    let p = notes_prompt(&[note("a", "f", CommentSide::New, 1, "", "check", 1.0)], &labels(m));
    let agent = InsertTarget { agent: true, live: true, status: Some("idle".into()), ..Default::default() };
    match prefill_plan("pane-1", Some(&agent), &p) {
        PrefillPlan::Fill(f) => {
            assert!(!f.submit);
            assert_eq!((f.pane_key.as_str(), f.text.as_str()), ("pane-1", p.text.as_str()));
        }
        other => panic!("expected fill, got {other:?}"),
    }
    let json = serde_json::to_value(prefill_plan("pane-1", Some(&agent), &p)).expect("json");
    assert_eq!(json["submit"], false);
    let waiting = InsertTarget { status: Some("waiting".into()), ..agent.clone() };
    assert_eq!(prefill_plan("p", Some(&waiting), &p), PrefillPlan::Refused { reason: InsertRefusal::Waiting });
    let busy = InsertTarget { prefill: Some("typed".into()), ..agent.clone() };
    assert_eq!(prefill_plan("p", Some(&busy), &p), PrefillPlan::Refused { reason: InsertRefusal::Busy });
    assert_eq!(prefill_plan("p", None, &p), PrefillPlan::Refused { reason: InsertRefusal::NoPane });
    let shell = InsertTarget { agent: false, live: true, ..Default::default() };
    assert_eq!(prefill_plan("p", Some(&shell), &p), PrefillPlan::Refused { reason: InsertRefusal::NotAgent });
    let empty = notes_prompt(&[], &labels(m));
    assert_eq!(prefill_plan("p", Some(&agent), &empty), PrefillPlan::Empty);
}
