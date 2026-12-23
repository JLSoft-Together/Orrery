use crate::vm::layouts::{SavedLayout, clean_name};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameError {
    Empty,
    Duplicate,
    Missing,
}

impl RenameError {
    pub fn key(self) -> &'static str {
        match self {
            RenameError::Empty => "layouts.err.empty",
            RenameError::Duplicate => "layouts.err.duplicate",
            RenameError::Missing => "layouts.err.missing",
        }
    }
}

pub fn rename(list: &mut [SavedLayout], from: &str, to: &str) -> Result<String, RenameError> {
    let name = clean_name(to).ok_or(RenameError::Empty)?;
    if name == from {
        return Ok(name);
    }
    if list.iter().any(|l| l.name != from && l.name.to_lowercase() == name.to_lowercase()) {
        return Err(RenameError::Duplicate);
    }
    let l = list.iter_mut().find(|l| l.name == from).ok_or(RenameError::Missing)?;
    l.name.clone_from(&name);
    Ok(name)
}

pub fn remove_at(list: &mut Vec<SavedLayout>, ix: usize) -> Option<String> {
    (ix < list.len()).then(|| list.remove(ix).name)
}

pub fn toggle_start(current: Option<&str>, name: &str) -> Option<String> {
    (current != Some(name)).then(|| name.to_owned())
}

pub fn after_rename(start: Option<&str>, from: &str, to: &str) -> Option<String> {
    start.map(|s| if s == from { to.to_owned() } else { s.to_owned() })
}

pub fn after_remove(start: Option<&str>, name: &str) -> Option<String> {
    start.filter(|s| *s != name).map(str::to_owned)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Nav {
    pub selected: usize,
    pub armed: Option<usize>,
}

impl Nav {
    pub fn move_by(&mut self, n: usize, delta: isize) {
        self.armed = None;
        if n == 0 {
            self.selected = 0;
            return;
        }
        self.selected = (self.selected.min(n - 1).cast_signed() + delta).clamp(0, n.cast_signed() - 1).cast_unsigned();
    }

    pub fn clamp(&mut self, n: usize) {
        self.selected = self.selected.min(n.saturating_sub(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::layouts::{SavedGroup, SavedTab};

    fn layout(name: &str) -> SavedLayout {
        SavedLayout { name: name.into(), groups: vec![SavedGroup { tabs: vec![SavedTab::Shell { cwd: None, name: None }], active: 0, ..Default::default() }], focused: 0 }
    }

    #[test]
    fn duplicate_names_are_rejected_on_rename_and_original_survives() {
        let mut list = vec![layout("Review"), layout("Review 2")];
        assert_eq!(rename(&mut list, "Review", "Review 2"), Err(RenameError::Duplicate));
        assert_eq!(rename(&mut list, "Review", "REVIEW 2"), Err(RenameError::Duplicate));
        assert_eq!(rename(&mut list, "Review", "review"), Ok("review".into()));
        assert_eq!(rename(&mut list, "review", "Review"), Ok("Review".into()));
        assert_eq!(list[0].name, "Review");
        assert_eq!(rename(&mut list, "Review", "  "), Err(RenameError::Empty));
        assert_eq!(rename(&mut list, "Nope", "Fresh"), Err(RenameError::Missing));
        assert_eq!(rename(&mut list, "Review", " Fresh\u{7} "), Ok("Fresh".into()));
        assert_eq!(rename(&mut list, "Fresh", "Fresh"), Ok("Fresh".into()));
        assert_eq!(list[0].name, "Fresh");
    }

    #[test]
    fn start_layout_follows_rename_and_remove() {
        assert_eq!(toggle_start(None, "a"), Some("a".into()));
        assert_eq!(toggle_start(Some("a"), "a"), None);
        assert_eq!(toggle_start(Some("a"), "b"), Some("b".into()));
        assert_eq!(after_rename(Some("a"), "a", "z"), Some("z".into()));
        assert_eq!(after_rename(Some("b"), "a", "z"), Some("b".into()));
        assert_eq!(after_remove(Some("a"), "a"), None);
        assert_eq!(after_remove(Some("b"), "a"), Some("b".into()));
        let mut list = vec![layout("a")];
        assert_eq!(remove_at(&mut list, 0), Some("a".into()));
        assert_eq!(remove_at(&mut list, 0), None);
    }

    #[test]
    fn nav_clamps_and_disarms() {
        let mut n = Nav { selected: 0, armed: Some(0) };
        n.move_by(3, 5);
        assert_eq!((n.selected, n.armed), (2, None));
        n.move_by(3, -9);
        assert_eq!(n.selected, 0);
        n.selected = 7;
        n.clamp(2);
        assert_eq!(n.selected, 1);
        n.move_by(0, 1);
        assert_eq!(n.selected, 0);
    }
}
