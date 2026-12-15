use super::view::Section;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    All,
    Sessions,
    Commands,
    Projects,
    Prompts,
    Files,
}

impl Scope {
    pub const TABS: [Scope; 5] = [Scope::All, Scope::Sessions, Scope::Files, Scope::Commands, Scope::Projects];

    pub fn key(self) -> &'static str {
        match self {
            Scope::All => "palette.scope.all",
            Scope::Sessions => "palette.sessions",
            Scope::Commands => "palette.commands",
            Scope::Projects => "palette.projects",
            Scope::Prompts => "palette.scope.prompts",
            Scope::Files => "palette.scope.files",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Scope::All => "palette-scope-all",
            Scope::Sessions => "palette-scope-sessions",
            Scope::Commands => "palette-scope-commands",
            Scope::Projects => "palette-scope-projects",
            Scope::Prompts => "palette-scope-prompts",
            Scope::Files => "palette-scope-files",
        }
    }

    pub fn admits(self, s: Section) -> bool {
        match self {
            Scope::All => true,
            Scope::Sessions => s == Section::Sessions,
            Scope::Commands => s == Section::Commands,
            Scope::Projects => s == Section::Projects,
            Scope::Prompts | Scope::Files => false,
        }
    }

    pub fn cycle(self, delta: isize) -> Scope {
        let i = Scope::TABS.iter().position(|s| *s == self).unwrap_or(0) as isize;
        Scope::TABS[(i + delta).rem_euclid(Scope::TABS.len() as isize) as usize]
    }
}

pub fn split_prefix(q: &str) -> (Option<Scope>, &str) {
    let mut chars = q.chars();
    let scope = match chars.next() {
        Some('>') => Scope::Commands,
        Some('@') => Scope::Sessions,
        Some(':') => Scope::Projects,
        Some(';') => Scope::Prompts,
        Some('#') => Scope::Files,
        _ => return (None, q),
    };
    (Some(scope), chars.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_pick_a_scope_and_strip_the_sign() {
        assert_eq!(split_prefix(">new"), (Some(Scope::Commands), "new"));
        assert_eq!(split_prefix("@rail"), (Some(Scope::Sessions), "rail"));
        assert_eq!(split_prefix(":orrery"), (Some(Scope::Projects), "orrery"));
        assert_eq!(split_prefix(";"), (Some(Scope::Prompts), ""));
        assert_eq!(split_prefix("#main.rs"), (Some(Scope::Files), "main.rs"));
        assert_eq!(split_prefix("plain"), (None, "plain"));
    }

    #[test]
    fn cycle_wraps_over_the_five_tabs() {
        assert_eq!(Scope::All.cycle(-1), Scope::Projects);
        assert_eq!(Scope::Sessions.cycle(1), Scope::Files);
        assert_eq!(Scope::Projects.cycle(1), Scope::All);
        assert!(Scope::Sessions.admits(Section::Sessions) && !Scope::Sessions.admits(Section::Commands));
    }
}
