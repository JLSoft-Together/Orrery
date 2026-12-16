use super::editor_state::EditorState;

pub fn key_edit(st: &mut EditorState, key: &str, secondary: bool, ext: bool, page: isize) -> Option<bool> {
    if secondary {
        return match key {
            "a" => {
                st.select_all();
                Some(false)
            }
            "z" => Some(if ext { st.redo() } else { st.undo() }),
            "y" => Some(st.redo()),
            "home" => {
                st.doc_start(ext);
                Some(false)
            }
            "end" => {
                st.doc_end(ext);
                Some(false)
            }
            _ => None,
        };
    }
    match key {
        "enter" => {
            st.newline();
            Some(true)
        }
        "backspace" => Some(st.backspace()),
        "delete" => Some(st.delete_forward()),
        "tab" if !ext => {
            st.indent();
            Some(true)
        }
        "left" => move_with(st, |s| s.left(ext)),
        "right" => move_with(st, |s| s.right(ext)),
        "up" => move_with(st, |s| s.up(ext)),
        "down" => move_with(st, |s| s.down(ext)),
        "home" => move_with(st, |s| s.home(ext)),
        "end" => move_with(st, |s| s.end(ext)),
        "pageup" => move_with(st, |s| s.vertical(-page, ext)),
        "pagedown" => move_with(st, |s| s.vertical(page, ext)),
        _ => None,
    }
}

fn move_with(st: &mut EditorState, f: impl FnOnce(&mut EditorState)) -> Option<bool> {
    f(st);
    Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::kit::editor_buf::Pos;

    #[test]
    fn keys_map_to_edits_moves_and_passthrough() {
        let mut s = EditorState::new("ab\ncd");
        assert_eq!(key_edit(&mut s, "down", false, false, 5), Some(false));
        assert_eq!(s.sel().head, Pos::new(1, 0));
        assert_eq!(key_edit(&mut s, "end", false, true, 5), Some(false));
        assert!(!s.sel().is_empty());
        assert_eq!(key_edit(&mut s, "backspace", false, false, 5), Some(true));
        assert_eq!(s.buf().text(), "ab\n");
        assert_eq!(key_edit(&mut s, "z", true, false, 5), Some(true));
        assert_eq!(s.buf().text(), "ab\ncd");
        assert_eq!(key_edit(&mut s, "a", true, false, 5), Some(false));
        assert_eq!(key_edit(&mut s, "q", true, false, 5), None);
        assert_eq!(key_edit(&mut s, "f5", false, false, 5), None);
        assert_eq!(key_edit(&mut s, "tab", false, true, 5), None);
        assert_eq!(key_edit(&mut s, "pagedown", false, false, 5), Some(false));
        assert_eq!(s.sel().head, s.buf().end());
    }
}
