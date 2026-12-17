use crate::ui::icons::Icon;
use crate::ui::theme::Theme;
use gpui::Hsla;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    Waiting,
    Error,
    Working,
    Idle,
    Done,
    Stale,
    Unknown,
}

impl Status {
    pub fn of_terminal(raw: &str) -> Status {
        match raw {
            "working" => Status::Working,
            "waiting" => Status::Waiting,
            "idle" => Status::Idle,
            "stale" => Status::Stale,
            "error" => Status::Error,
            _ => Status::Unknown,
        }
    }

    pub fn of_agent(raw: &str) -> Status {
        match raw {
            "working" => Status::Working,
            "waiting" => Status::Waiting,
            "idle" => Status::Idle,
            "completed" => Status::Done,
            "error" => Status::Error,
            "cancelled" => Status::Stale,
            _ => Status::Unknown,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Status::Working => "status.working",
            Status::Waiting => "status.waiting",
            Status::Idle => "status.idle",
            Status::Done => "status.done",
            Status::Error => "status.error",
            Status::Stale => "status.stale",
            Status::Unknown => "status.unknown",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Status::Working => Icon::Working,
            Status::Waiting => Icon::Waiting,
            Status::Idle => Icon::Idle,
            Status::Done => Icon::Check,
            Status::Error => Icon::Error,
            Status::Stale => Icon::Stale,
            Status::Unknown => Icon::Unknown,
        }
    }

    pub fn color(self, t: &Theme) -> Hsla {
        match self {
            Status::Working => t.working,
            Status::Waiting => t.waiting,
            Status::Done => t.done,
            Status::Error => t.error,
            Status::Idle | Status::Stale | Status::Unknown => t.ink_faint,
        }
    }

    pub fn needs_owner(self) -> bool {
        self == Status::Waiting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_values_map_to_unknown() {
        assert_eq!(Status::of_terminal("busy-new"), Status::Unknown);
        assert_eq!(Status::of_agent("paused"), Status::Unknown);
        assert_eq!(Status::of_agent("completed"), Status::Done);
    }

    #[test]
    fn every_status_has_distinct_icon() {
        let all = [Status::Working, Status::Waiting, Status::Idle, Status::Done, Status::Error, Status::Stale, Status::Unknown];
        let mut icons: Vec<&str> = all.iter().map(|s| s.icon().name()).collect();
        icons.sort();
        icons.dedup();
        assert_eq!(icons.len(), all.len());
    }
}
