#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExplorerTab {
    #[default]
    Files,
    Search,
    Todo,
}

impl ExplorerTab {
    pub const ALL: [ExplorerTab; 3] = [ExplorerTab::Files, ExplorerTab::Search, ExplorerTab::Todo];

    pub fn id(self) -> &'static str {
        match self {
            ExplorerTab::Files => "files",
            ExplorerTab::Search => "search",
            ExplorerTab::Todo => "todo",
        }
    }

    pub fn parse(s: &str) -> Option<ExplorerTab> {
        ExplorerTab::ALL.into_iter().find(|t| t.id() == s)
    }

    pub fn key(self) -> &'static str {
        match self {
            ExplorerTab::Files => "files.tab.files",
            ExplorerTab::Search => "files.tab.search",
            ExplorerTab::Todo => "files.tab.todo",
        }
    }

    pub fn needs_repo(self) -> bool {
        self != ExplorerTab::Files
    }
}

pub fn enabled(tab: ExplorerTab, repo: Option<bool>) -> bool {
    !tab.needs_repo() || repo != Some(false)
}

pub fn settle(tab: ExplorerTab, repo: Option<bool>) -> ExplorerTab {
    if enabled(tab, repo) { tab } else { ExplorerTab::Files }
}

pub fn next_tab(cur: ExplorerTab, repo: Option<bool>, forward: bool) -> ExplorerTab {
    let all = ExplorerTab::ALL;
    let at = all.iter().position(|t| *t == cur).unwrap_or(0);
    (1..=all.len())
        .map(|step| if forward { (at + step) % all.len() } else { (at + all.len() - step % all.len()) % all.len() })
        .map(|i| all[i])
        .find(|t| enabled(*t, repo))
        .unwrap_or(cur)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip_and_unknown_ids_are_rejected() {
        for t in ExplorerTab::ALL {
            assert_eq!(ExplorerTab::parse(t.id()), Some(t));
        }
        assert_eq!(ExplorerTab::parse("checks"), None);
        assert_eq!(ExplorerTab::default(), ExplorerTab::Files);
    }

    #[test]
    fn without_a_repo_search_and_todo_are_disabled_and_settle_to_files() {
        assert!(enabled(ExplorerTab::Files, Some(false)));
        assert!(!enabled(ExplorerTab::Search, Some(false)) && !enabled(ExplorerTab::Todo, Some(false)));
        assert!(enabled(ExplorerTab::Search, None) && enabled(ExplorerTab::Todo, Some(true)));
        assert_eq!(settle(ExplorerTab::Todo, Some(false)), ExplorerTab::Files);
        assert_eq!(settle(ExplorerTab::Todo, Some(true)), ExplorerTab::Todo);
    }

    #[test]
    fn arrows_cycle_and_skip_disabled_tabs() {
        let repo = Some(true);
        assert_eq!(next_tab(ExplorerTab::Files, repo, true), ExplorerTab::Search);
        assert_eq!(next_tab(ExplorerTab::Todo, repo, true), ExplorerTab::Files);
        assert_eq!(next_tab(ExplorerTab::Files, repo, false), ExplorerTab::Todo);
        assert_eq!(next_tab(ExplorerTab::Files, Some(false), true), ExplorerTab::Files);
        assert_eq!(next_tab(ExplorerTab::Search, repo, false), ExplorerTab::Files);
    }
}
