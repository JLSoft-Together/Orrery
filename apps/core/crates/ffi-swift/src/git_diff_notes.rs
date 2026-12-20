use core_vm::diff_comments::model::CommentSide;
use core_vm::diff_comments::notes_prompt::{notes_prompt, DiffNote, NotesLabels, NOTES_MAX, NOTES_PROMPT_MAX};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DiffNoteDto {
    pub id: String,
    pub path: String,
    pub removed: bool,
    pub line: i64,
    pub code: String,
    pub text: String,
    pub at: f64,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct NotesPromptDto {
    pub text: String,
    pub omitted: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NotesLimitsDto {
    pub max_notes: u32,
    pub max_chars: u32,
}

fn note_of(d: DiffNoteDto) -> DiffNote {
    DiffNote {
        id: d.id,
        path: d.path,
        side: if d.removed { CommentSide::Old } else { CommentSide::New },
        line: d.line,
        hunk: None,
        code: d.code,
        text: d.text,
        at: d.at,
    }
}

#[uniffi::export]
pub fn git_diff_notes_limits() -> NotesLimitsDto {
    NotesLimitsDto { max_notes: NOTES_MAX as u32, max_chars: NOTES_PROMPT_MAX as u32 }
}

#[uniffi::export]
pub fn git_diff_notes_prompt(notes: Vec<DiffNoteDto>, head: String, removed: String, more: String, home: String, platform: String) -> NotesPromptDto {
    let list: Vec<DiffNote> = notes.into_iter().map(note_of).collect();
    let more_fn = move |n: usize| more.replace("{n}", &n.to_string());
    let labels = NotesLabels { head: &head, removed: &removed, more: &more_fn, home: &home, platform: &platform };
    let p = notes_prompt(&list, &labels);
    NotesPromptDto { text: p.text, omitted: p.omitted as u32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: &str, removed: bool, line: i64, text: &str) -> DiffNoteDto {
        DiffNoteDto { id: id.into(), path: "src/a.rs".into(), removed, line, code: "let x = 1;".into(), text: text.into(), at: line as f64 }
    }

    #[test]
    fn prompt_has_file_line_and_removed_label() {
        let p = git_diff_notes_prompt(vec![note("a", false, 3, "rename"), note("b", true, 9, "why removed")], "Notes:".into(), "(removed)".into(), "+{n} more".into(), "/h".into(), "mac".into());
        assert!(p.text.starts_with("Notes:"));
        assert!(p.text.contains("src/a.rs:3"));
        assert!(p.text.contains("(removed)"));
        assert!(p.text.contains("rename"));
        assert_eq!(p.omitted, 0);
    }

    #[test]
    fn prompt_masks_secret_and_caps() {
        let secret = "key sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789";
        let p = git_diff_notes_prompt(vec![note("a", false, 1, secret)], "N".into(), "r".into(), "{n}".into(), "/h".into(), "mac".into());
        assert!(!p.text.contains("abcdefghijklmnopqrstuvwxyz0123456789"));
        let big: Vec<DiffNoteDto> = (0..40).map(|i| note(&i.to_string(), false, i, &"lorem ipsum ".repeat(35))).collect();
        let p = git_diff_notes_prompt(big, "N".into(), "r".into(), "+{n} more".into(), "/h".into(), "mac".into());
        assert!(p.text.encode_utf16().count() <= 8000);
        assert!(p.omitted > 0 && p.text.contains("more"));
    }

    #[test]
    fn empty_and_blank_notes_give_empty_text() {
        let p = git_diff_notes_prompt(vec![note("a", false, 1, "  ")], "N".into(), "r".into(), "{n}".into(), "/h".into(), "mac".into());
        assert!(p.text.is_empty());
    }
}
