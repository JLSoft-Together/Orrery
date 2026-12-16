use super::view::Section;
use core_vm::search::next::{NextScope, cycle_next_scope, parse_next_prefix, scope_of_mode};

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

    pub fn name(self) -> &'static str {
        match self {
            Scope::All => "all",
            Scope::Sessions => "sessions",
            Scope::Commands => "commands",
            Scope::Projects => "projects",
            Scope::Prompts => "prompts",
            Scope::Files => "files",
        }
    }

    fn to_core(self) -> NextScope {
        match self {
            Scope::All => NextScope::All,
            Scope::Sessions => NextScope::Sessions,
            Scope::Commands => NextScope::Commands,
            Scope::Projects => NextScope::Projects,
            Scope::Prompts => NextScope::Prompts,
            Scope::Files => NextScope::Files,
        }
    }

    fn from_core(s: NextScope) -> Scope {
        match s {
            NextScope::All => Scope::All,
            NextScope::Sessions => Scope::Sessions,
            NextScope::Commands => Scope::Commands,
            NextScope::Projects => Scope::Projects,
            NextScope::Prompts => Scope::Prompts,
            NextScope::Files => Scope::Files,
        }
    }

    pub fn cycle(self, delta: isize) -> Scope {
        Scope::from_core(cycle_next_scope(self.to_core(), delta as i32))
    }
}

pub fn split_prefix(q: &str) -> (Option<Scope>, String) {
    let p = parse_next_prefix(q);
    (p.mode.map(|m| Scope::from_core(scope_of_mode(m))), p.text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_pick_a_scope_and_strip_the_sign() {
        assert_eq!(split_prefix(">new"), (Some(Scope::Commands), "new".to_owned()));
        assert_eq!(split_prefix("@rail"), (Some(Scope::Sessions), "rail".to_owned()));
        assert_eq!(split_prefix(":orrery"), (Some(Scope::Projects), "orrery".to_owned()));
        assert_eq!(split_prefix(";"), (Some(Scope::Prompts), String::new()));
        assert_eq!(split_prefix("#main.rs"), (Some(Scope::Files), "main.rs".to_owned()));
        assert_eq!(split_prefix("plain"), (None, "plain".to_owned()));
    }

    #[test]
    fn cycle_wraps_over_the_five_tabs() {
        assert_eq!(Scope::All.cycle(-1), Scope::Projects);
        assert_eq!(Scope::Sessions.cycle(1), Scope::Files);
        assert_eq!(Scope::Projects.cycle(1), Scope::All);
        assert!(Scope::Sessions.admits(Section::Sessions) && !Scope::Sessions.admits(Section::Commands));
    }
}
