use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    View,
    Chat,
    #[default]
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    Read,
    Chat,
    Full,
}

pub const PTY_INPUT: &str = "pty.input";

pub const NEEDS: [(&str, Need); 85] = [
    ("hello", Need::Read),
    ("resync", Need::Read),
    ("history.get", Need::Read),
    ("tool-spans.get", Need::Read),
    ("toolSpans.get", Need::Read),
    ("terminal.snooze", Need::Chat),
    ("terminal.dismiss", Need::Chat),
    ("terminal.alias", Need::Full),
    ("terminal.note", Need::Full),
    ("confirm.answer", Need::Read),
    ("pty.attach", Need::Read),
    ("pty.detach", Need::Read),
    ("pty.resize", Need::Read),
    (PTY_INPUT, Need::Full),
    ("clip.push", Need::Full),
    ("push.register", Need::Read),
    ("push.unregister", Need::Read),
    ("relay.renew", Need::Read),
    ("access.mine", Need::Read),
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
    ("ws.wake", Need::Chat),
    ("session.adopt", Need::Chat),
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
    ("branch.push-preview", Need::Read),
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

pub fn runs_shell(text: &str) -> bool {
    text.chars().find(|c| !c.is_whitespace() && !c.is_control() && *c != '\u{feff}') == Some('!')
}

pub fn need_of(t: &str) -> Option<Need> {
    NEEDS.iter().find(|(name, _)| *name == t).map(|(_, need)| *need)
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::View => "view",
            Role::Chat => "chat",
            Role::Full => "full",
        }
    }

    pub fn parse(raw: &str) -> Option<Role> {
        match raw {
            "view" => Some(Role::View),
            "chat" => Some(Role::Chat),
            "full" => Some(Role::Full),
            _ => None,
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

    pub fn allows(self, t: &str) -> bool {
        need_of(t).is_some_and(|need| self.grants(need))
    }
}

pub fn is_full(role: &Role) -> bool {
    *role == Role::Full
}
