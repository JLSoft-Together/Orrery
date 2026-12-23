use super::prefs::Prefs;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Flag(bool),
    Choice(&'static [&'static str], &'static str),
    Count(&'static [u64], u64),
    Time(&'static str),
}

#[derive(Clone, Copy, Debug)]
pub struct Def {
    pub id: &'static str,
    pub key: &'static str,
    pub kind: Kind,
}

const fn flag(id: &'static str, key: &'static str, on: bool) -> Def {
    Def { id, key, kind: Kind::Flag(on) }
}

const fn count(id: &'static str, key: &'static str, list: &'static [u64], default: u64) -> Def {
    Def { id, key, kind: Kind::Count(list, default) }
}

pub const PANE_LIMITS: [u64; 6] = [4, 6, 8, 10, 12, 16];
pub const PANE_LIMIT: u64 = 12;
pub const RESTORE_MODES: [&str; 3] = ["ask", "auto", "off"];
pub const AUTO_SAVE_MODES: [&str; 4] = ["off", "afterDelay", "onFocusChange", "onWindowChange"];
pub const AUTO_SAVE_DELAYS: [u64; 4] = [500, 1000, 2000, 5000];
pub const SHELL_DONE_SECONDS: [u64; 5] = [5, 10, 30, 60, 300];
pub const FILE_ICON_STYLES: [&str; 2] = ["atom", "simple"];
pub const IDLE_MINUTES: [u64; 6] = [0, 15, 30, 60, 120, 240];
pub const STUCK_MINUTES: [u64; 5] = [0, 5, 10, 15, 30];
pub const CONTEXT_WARN: [u64; 6] = [0, 100_000, 200_000, 500_000, 1_000_000, 2_000_000];
pub const COST_WARN: [u64; 6] = [0, 1, 5, 10, 25, 50];
pub const BUDGET: [u64; 6] = [0, 5, 10, 25, 50, 100];
pub const IN_APP_KINDS: [&str; 6] = ["waiting", "done", "stuck", "loop", "context", "limit"];

pub const DEFS: &[Def] = &[
    flag("keyHints", "ccm.keyHints", true),
    flag("tips", "ccm.tips.enabled", true),
    Def { id: "restore", key: "ccm.workspace.restoreMode", kind: Kind::Choice(&RESTORE_MODES, "ask") },
    Def { id: "autoSave", key: "ccm.autoSave", kind: Kind::Choice(&AUTO_SAVE_MODES, "off") },
    count("autoSaveDelay", "ccm.autoSaveDelay", &AUTO_SAVE_DELAYS, 1000),
    flag("minimap", "ccm.minimap", true),
    count("maxPanes", "ccm.workspace.maxPanes", &PANE_LIMITS, PANE_LIMIT),
    flag("dim", "ccm.workspace.dim", false),
    flag("shell", "ccm.shellIntegration", true),
    flag("shellDone", "ccm.shellDone", true),
    count("shellDoneSeconds", "ccm.shellDoneSeconds", &SHELL_DONE_SECONDS, 10),
    flag("compactAuto", "ccm.compactAuto", true),
    flag("clickMenu", "ccm.clickMenu", true),
    flag("menuToast", "ccm.menuToast", true),
    flag("agentShim", "ccm.agentShim", true),
    Def { id: "fileIcons", key: "ccm.fileIcons", kind: Kind::Choice(&FILE_ICON_STYLES, "atom") },
    flag("dust", "ccm.dust", false),
    flag("foldMerged", "ccm.rail.foldMerged", true),
    flag("devPreviewAutoOpen", "ccm.devPreview.autoOpen", true),
    flag("freqCommands", "ccm.freqCmds.show", true),
    flag("secretGuard", "ccm.secretGuard", true),
    flag("clash", "ccm.notify.clash", true),
    flag("notifyEnable", "ccm.notify", true),
    flag("toast", "ccm.toast", true),
    flag("notifyWaiting", "ccm.notify.waiting", true),
    flag("notifyDone", "ccm.notify.done", true),
    flag("notifyStuck", "ccm.notify.stuck", true),
    flag("notifyLoop", "ccm.notify.loop", true),
    flag("notifyContext", "ccm.notify.context", true),
    flag("notifyLimit", "ccm.notify.limit", true),
    flag("toastWaiting", "ccm.toast.kind.waiting", true),
    flag("toastDone", "ccm.toast.kind.done", true),
    flag("toastStuck", "ccm.toast.kind.stuck", true),
    flag("toastLoop", "ccm.toast.kind.loop", true),
    flag("toastContext", "ccm.toast.kind.context", true),
    flag("toastLimit", "ccm.toast.kind.limit", true),
    flag("toastJob", "ccm.toast.kind.job", true),
    flag("toastIdle", "ccm.toast.kind.idle", true),
    flag("toastSensitive", "ccm.toast.kind.sensitive", true),
    flag("toastDisk", "ccm.toast.kind.disk", true),
    flag("sound", "ccm.sound", false),
    flag("quiet", "ccm.quiet.enabled", false),
    Def { id: "quietFrom", key: "ccm.quiet.from", kind: Kind::Time("22:00") },
    Def { id: "quietTo", key: "ccm.quiet.to", kind: Kind::Time("07:00") },
    count("idle", "ccm.idleMinutes", &IDLE_MINUTES, 60),
    flag("break", "ccm.breakReminder", true),
    count("stuck", "ccm.stuckMin", &STUCK_MINUTES, 10),
    count("contextWarn", "ccm.contextWarn", &CONTEXT_WARN, 500_000),
    count("costWarn", "ccm.costWarn", &COST_WARN, 5),
    count("budget", "ccm.budget", &BUDGET, 0),
    flag("bugReportNudge", "ccm.bugReport.nudge", true),
];

pub fn def(id: &str) -> Option<&'static Def> {
    DEFS.iter().find(|d| d.id == id)
}

pub fn key_of(id: &str) -> &'static str {
    def(id).map(|d| d.key).unwrap_or("")
}

pub fn is_hm(v: &str) -> bool {
    let Some((h, m)) = v.split_once(':') else { return false };
    v.len() == 5 && h.len() == 2 && m.len() == 2 && h.parse::<u8>().is_ok_and(|h| h < 24) && m.parse::<u8>().is_ok_and(|m| m < 60)
}

pub fn shift_time(v: &str, delta_min: i32) -> String {
    let (h, m) = v.split_once(':').and_then(|(h, m)| Some((h.parse::<i32>().ok()?, m.parse::<i32>().ok()?))).unwrap_or((0, 0));
    let t = (h * 60 + m + delta_min).rem_euclid(24 * 60);
    format!("{:02}:{:02}", t / 60, t % 60)
}

fn valid(kind: Kind, raw: &str) -> bool {
    match kind {
        Kind::Flag(_) => raw == "0" || raw == "1",
        Kind::Choice(list, _) => list.contains(&raw),
        Kind::Count(list, _) => raw.parse::<u64>().is_ok_and(|n| list.contains(&n)),
        Kind::Time(_) => is_hm(raw),
    }
}

pub fn sanitize_bag(bag: &mut std::collections::BTreeMap<String, String>) {
    bag.retain(|k, v| DEFS.iter().any(|d| d.key == k && valid(d.kind, v)));
}

impl Prefs {
    pub fn flag(&self, id: &str) -> bool {
        match id {
            "secretGuard" => return self.secret_guard,
            "clash" => return self.clash_toast,
            "notifyEnable" => return self.notifications,
            _ => {}
        }
        let Some(Def { key, kind: Kind::Flag(default), .. }) = def(id) else { return false };
        match self.ccm.get(*key).map(String::as_str) {
            Some("1") => true,
            Some("0") => false,
            _ => *default,
        }
    }

    pub fn set_flag(&mut self, id: &str, on: bool) {
        match id {
            "secretGuard" => self.secret_guard = on,
            "clash" => self.clash_toast = on,
            "notifyEnable" => self.notifications = on,
            _ => {
                if let Some(Def { key, kind: Kind::Flag(_), .. }) = def(id) {
                    self.ccm.insert((*key).to_owned(), if on { "1" } else { "0" }.to_owned());
                }
            }
        }
    }

    pub fn choice(&self, id: &str) -> &'static str {
        let Some(Def { key, kind: Kind::Choice(list, default), .. }) = def(id) else { return "" };
        self.ccm.get(*key).and_then(|v| list.iter().find(|c| **c == v.as_str())).copied().unwrap_or(default)
    }

    pub fn set_choice(&mut self, id: &str, value: &str) {
        if let Some(Def { key, kind: Kind::Choice(list, _), .. }) = def(id)
            && list.contains(&value)
        {
            self.ccm.insert((*key).to_owned(), value.to_owned());
        }
    }

    pub fn count(&self, id: &str) -> u64 {
        if id == "contextWarn" {
            return self.context_warn;
        }
        let Some(Def { key, kind: Kind::Count(list, default), .. }) = def(id) else { return 0 };
        self.ccm.get(*key).and_then(|v| v.parse::<u64>().ok()).filter(|n| list.contains(n)).unwrap_or(*default)
    }

    pub fn set_count(&mut self, id: &str, value: u64) {
        if id == "contextWarn" {
            self.context_warn = super::ctx_meter::clamp_warn(value);
            return;
        }
        if let Some(Def { key, kind: Kind::Count(list, _), .. }) = def(id)
            && list.contains(&value)
        {
            self.ccm.insert((*key).to_owned(), value.to_string());
        }
    }

    pub fn time(&self, id: &str) -> String {
        let Some(Def { key, kind: Kind::Time(default), .. }) = def(id) else { return String::new() };
        self.ccm.get(*key).filter(|v| is_hm(v)).cloned().unwrap_or_else(|| (*default).to_owned())
    }

    pub fn set_time(&mut self, id: &str, value: &str) {
        if let (Some(Def { key, kind: Kind::Time(_), .. }), true) = (def(id), is_hm(value)) {
            self.ccm.insert((*key).to_owned(), value.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_keys_are_unique() {
        for (i, a) in DEFS.iter().enumerate() {
            for b in &DEFS[i + 1..] {
                assert_ne!(a.id, b.id);
                assert_ne!(a.key, b.key);
            }
            assert!(a.key.starts_with("ccm."));
        }
    }

    #[test]
    fn every_def_round_trips_through_the_prefs_file() {
        let dir = std::env::temp_dir().join(format!("orrery-win-pref-defs-{}", std::process::id()));
        let mut p = Prefs::default();
        for d in DEFS {
            match d.kind {
                Kind::Flag(default) => {
                    assert_eq!(p.flag(d.id), default, "{}", d.id);
                    p.set_flag(d.id, !default);
                }
                Kind::Choice(list, default) => {
                    assert_eq!(p.choice(d.id), default, "{}", d.id);
                    p.set_choice(d.id, list.iter().find(|c| **c != default).copied().unwrap_or(default));
                }
                Kind::Count(list, default) => {
                    assert_eq!(p.count(d.id), default, "{}", d.id);
                    p.set_count(d.id, list.iter().find(|c| **c != default).copied().unwrap_or(default));
                }
                Kind::Time(default) => {
                    assert_eq!(p.time(d.id), default, "{}", d.id);
                    p.set_time(d.id, "05:30");
                }
            }
        }
        super::super::prefs::save_to(&dir, &p).expect("save");
        let back = super::super::prefs::load_from(&dir);
        for d in DEFS {
            match d.kind {
                Kind::Flag(default) => assert_eq!(back.flag(d.id), !default, "{}", d.id),
                Kind::Choice(list, default) => assert_eq!(back.choice(d.id), list.iter().find(|c| **c != default).copied().unwrap_or(default), "{}", d.id),
                Kind::Count(list, default) => {
                    let want = list.iter().find(|c| **c != default).copied().unwrap_or(default);
                    assert_eq!(back.count(d.id), if d.id == "contextWarn" { super::super::ctx_meter::clamp_warn(want) } else { want }, "{}", d.id)
                }
                Kind::Time(_) => assert_eq!(back.time(d.id), "05:30", "{}", d.id),
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_values_fall_back_and_are_dropped() {
        let mut p = Prefs::default();
        p.ccm.insert("ccm.minimap".into(), "x".into());
        p.ccm.insert("ccm.unknown".into(), "1".into());
        p.ccm.insert("ccm.autoSave".into(), "nope".into());
        p.ccm.insert("ccm.quiet.from".into(), "25:00".into());
        let p = p.sanitized();
        assert!(p.ccm.is_empty());
        assert!(p.flag("minimap"));
        assert_eq!(p.choice("autoSave"), "off");
        assert_eq!(p.time("quietFrom"), "22:00");
    }

    #[test]
    fn typed_fields_back_four_ids() {
        let mut p = Prefs::default();
        p.set_flag("secretGuard", false);
        p.set_flag("clash", false);
        p.set_flag("notifyEnable", false);
        p.set_count("contextWarn", 200_000);
        assert!(!p.secret_guard && !p.clash_toast && !p.notifications);
        assert_eq!(p.context_warn, 200_000);
        assert!(p.ccm.is_empty());
    }

    #[test]
    fn time_shift_wraps() {
        assert_eq!(shift_time("23:30", 60), "00:30");
        assert_eq!(shift_time("00:00", -30), "23:30");
        assert!(is_hm("07:05") && !is_hm("7:05") && !is_hm("24:00"));
    }
}
