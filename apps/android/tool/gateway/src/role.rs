#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    View,
    Chat,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    Read,
    Chat,
    Full,
}

const NEEDS: &[(&str, Need)] = &[
    ("hello", Need::Read),
    ("resync", Need::Read),
    ("history.get", Need::Read),
    ("tool-spans.get", Need::Read),
    ("terminal.snooze", Need::Chat),
    ("terminal.dismiss", Need::Chat),
    ("terminal.alias", Need::Full),
    ("terminal.note", Need::Full),
    ("confirm.answer", Need::Read),
    ("pty.attach", Need::Read),
    ("pty.detach", Need::Read),
    ("pty.resize", Need::Read),
    ("clip.push", Need::Full),
    ("push.register", Need::Read),
    ("push.unregister", Need::Read),
    ("apk.chunk", Need::Read),
    ("machine.state", Need::Read),
    ("pipeline.get", Need::Read),
    ("chat.page", Need::Read),
    ("chat.watch", Need::Read),
    ("chat.unwatch", Need::Read),
    ("ws.get", Need::Read),
    ("ws.send", Need::Chat),
    ("ws.keys", Need::Chat),
    ("ws.menu", Need::Chat),
    ("ws.snooze", Need::Chat),
    ("ws.reply", Need::Chat),
    ("ws.open", Need::Full),
    ("ws.close", Need::Full),
    ("ws.rename", Need::Full),
    ("ws.move", Need::Full),
    ("ws.reopen", Need::Full),
    ("ws.compact", Need::Full),
    ("ws.handoff", Need::Full),
    ("ws.merge", Need::Full),
    ("fs.list", Need::Read),
    ("fs.files", Need::Read),
    ("fs.read", Need::Read),
    ("fs.watch", Need::Read),
    ("fs.unwatch", Need::Read),
    ("fs.write", Need::Full),
    ("fs.put", Need::Full),
    ("git.status", Need::Read),
    ("git.diff", Need::Read),
    ("git.file", Need::Read),
    ("git.watch", Need::Read),
    ("git.unwatch", Need::Read),
    ("git.stage", Need::Full),
    ("git.unstage", Need::Full),
    ("git.commit", Need::Full),
    ("git.discard", Need::Full),
    ("log.refs", Need::Read),
    ("log.page", Need::Read),
    ("log.commit", Need::Read),
    ("log.diff", Need::Read),
    ("branch.create", Need::Full),
    ("branch.delete", Need::Full),
    ("branch.update", Need::Full),
    ("branch.fetch", Need::Full),
    ("branch.push", Need::Full),
    ("run.configs", Need::Read),
    ("run.sessions", Need::Read),
    ("run.devices", Need::Read),
    ("run.log", Need::Read),
    ("run.watch", Need::Read),
    ("run.unwatch", Need::Read),
    ("run.start", Need::Full),
    ("run.stop", Need::Full),
    ("run.reload", Need::Full),
    ("checklist.get", Need::Read),
    ("checklist.toggle", Need::Full),
    ("checklist.run", Need::Full),
    ("prompts.list", Need::Read),
    ("prompts.save", Need::Full),
    ("prompts.delete", Need::Full),
    ("qa.devices", Need::Read),
    ("qa.shot", Need::Full),
    ("qa.act", Need::Full),
];

pub fn need_of(t: &str) -> Option<Need> {
    NEEDS.iter().find(|(name, _)| *name == t).map(|(_, need)| *need)
}

pub fn runs_shell(text: &str) -> bool {
    text.chars().find(|c| !c.is_whitespace() && !c.is_control() && *c != '\u{feff}') == Some('!')
}

impl Role {
    pub fn parse(raw: &str) -> Option<Role> {
        match raw {
            "view" => Some(Role::View),
            "chat" => Some(Role::Chat),
            "full" => Some(Role::Full),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Role::View => "view",
            Role::Chat => "chat",
            Role::Full => "full",
        }
    }

    pub fn grants(self, need: Need) -> bool {
        let top = match self {
            Role::View => Need::Read,
            Role::Chat => Need::Chat,
            Role::Full => Need::Full,
        };
        need <= top
    }

    pub fn allows(self, t: &str, text: Option<&str>) -> bool {
        if let Some(need) = need_of(t) {
            if !self.grants(need) {
                return false;
            }
        }
        if self != Role::Full && matches!(t, "ws.send" | "ws.reply") && text.is_some_and(runs_shell) {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_reads_only() {
        assert!(Role::View.allows("fs.read", None));
        assert!(!Role::View.allows("ws.send", Some("hi")));
        assert!(!Role::View.allows("git.commit", None));
    }

    #[test]
    fn chat_sends_but_not_shell() {
        assert!(Role::Chat.allows("ws.send", Some("hello")));
        assert!(!Role::Chat.allows("ws.send", Some("  !ls")));
        assert!(!Role::Chat.allows("fs.write", None));
        assert!(Role::Full.allows("ws.send", Some("!ls")));
    }

    #[test]
    fn unknown_commands_pass_the_gate() {
        assert!(Role::View.allows("nonsense", None));
    }
}
