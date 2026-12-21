use std::sync::OnceLock;

use serde_json::Value;
use ui_base::i18n::{host_t, Args, Locale};

pub struct DeskText {
    pub cancel: &'static str,
    pub backup_confirm: &'static str,
    pub build_confirm: &'static str,
    pub build_confirm_trash: &'static str,
    locale: Locale,
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn build(locale: Locale) -> DeskText {
    let p = |key: &str| leak(host_t(locale, key, &Args::new()));
    DeskText {
        cancel: p("host.desk.cancel"),
        backup_confirm: p("host.desk.backup.confirm"),
        build_confirm: p("host.desk.build.confirm"),
        build_confirm_trash: p("host.desk.build.confirmTrash"),
        locale,
    }
}

pub fn desk_text(locale: &str) -> &'static DeskText {
    static EN: OnceLock<DeskText> = OnceLock::new();
    static VI: OnceLock<DeskText> = OnceLock::new();
    if locale == "en" {
        EN.get_or_init(|| build(Locale::En))
    } else {
        VI.get_or_init(|| build(Locale::Vi))
    }
}

impl DeskText {
    fn tx(&self, key: &str) -> String {
        host_t(self.locale, key, &Args::new())
    }

    fn txa(&self, key: &str, args: &Args) -> String {
        host_t(self.locale, key, args)
    }

    pub fn section(&self, id: &str) -> String {
        const IDS: [&str; 9] = ["appearance", "settings", "workspace", "notes", "names", "devices", "run", "updates", "github"];
        if IDS.contains(&id) {
            self.tx(&format!("host.desk.section.{id}"))
        } else {
            id.to_owned()
        }
    }

    pub fn backup_title(&self, n: usize) -> String {
        self.txa("host.desk.backup.title", &Args::new().plural(n as i64))
    }

    pub fn backup_detail(&self, names: &[String]) -> String {
        self.backup_detail_for(None, names)
    }

    pub fn backup_detail_for(&self, file: Option<&str>, names: &[String]) -> String {
        let list: Vec<String> = names.iter().map(|n| format!("• {n}")).collect();
        let head = file.map(|f| format!("{}\n\n", self.txa("host.desk.backup.file", &Args::new().set("file", f)))).unwrap_or_default();
        format!("{head}{}\n\n{}", list.join("\n"), self.tx("host.desk.backup.detailTail"))
    }

    pub fn build_title(&self, dirs: i64, size: &str) -> String {
        self.txa("host.desk.build.title", &Args::new().plural(dirs).set("size", size))
    }

    pub fn build_detail(&self, lines: &[String], more: i64, reinstall: bool, trash: bool) -> String {
        let more = if more == 0 { String::new() } else { self.txa("host.desk.build.more", &Args::new().set("n", more)) };
        let again = self.tx(if reinstall { "host.desk.build.again.reinstall" } else { "host.desk.build.again.fresh" });
        let gone = self.tx(if trash { "host.desk.build.gone.trash" } else { "host.desk.build.gone.deleted" });
        let safe = self.tx("host.desk.build.safe");
        format!("{}{more}\n\n{again} {gone} {safe}", lines.join("\n"))
    }
}

impl DeskText {
    pub fn free_port_title(&self, pane: &str, port: i64) -> String {
        self.txa("host.desk.freePort.title", &Args::new().set("pane", pane).set("port", port))
    }

    pub fn free_port_detail(&self, lines: &[String]) -> String {
        format!("{}\n\n{}", lines.join("\n"), self.tx("host.desk.freePort.detail"))
    }

    pub fn free_port_confirm(&self) -> String {
        self.tx("host.desk.freePort.confirm")
    }

    pub fn tg_receive_title(&self, pane: &str) -> String {
        self.txa("host.desk.tgReceive.title", &Args::new().set("pane", pane))
    }

    pub fn tg_receive_detail(&self, owner: &str) -> String {
        self.txa("host.desk.tgReceive.detail", &Args::new().set("owner", owner))
    }

    pub fn tg_receive_confirm(&self) -> String {
        self.tx("host.desk.tgReceive.confirm")
    }

    pub fn kill_lines(&self, items: &[Value]) -> Vec<String> {
        let word = self.tx("host.desk.kill.session");
        items
            .iter()
            .map(|i| {
                let ram = match i["ramBytes"].as_f64() {
                    None => "?".to_owned(),
                    Some(b) if b >= 1024f64.powi(3) => format!("{:.1} GB", b / 1024f64.powi(3)),
                    Some(b) => format!("{} MB", (b / 1024f64.powi(2)).round()),
                };
                let cmd = match i["cmd"].as_str().filter(|c| !c.is_empty()) {
                    Some(c) if c.chars().count() > 140 => format!("\n   {}…", c.chars().take(140).collect::<String>()),
                    Some(c) => format!("\n   {c}"),
                    None => String::new(),
                };
                let session = if i["session"] == Value::Bool(true) { format!(" ({word})") } else { String::new() };
                format!("• {}{session} - {ram}, pid {}{cmd}", i["name"].as_str().unwrap_or(""), i["pid"])
            })
            .collect()
    }
}

impl DeskText {
    pub fn agent_pick_title(&self, purpose: &str) -> String {
        self.tx(if purpose == "target" { "host.desk.pick.target" } else { "host.desk.pick.transcripts" })
    }

    fn agent_group(&self, id: &str) -> String {
        const IDS: [&str; 6] = ["debugLogs", "shellSnapshots", "appCache", "codexLogs", "codexCache", "codexTemp"];
        if IDS.contains(&id) {
            self.tx(&format!("host.desk.group.{id}"))
        } else {
            id.to_owned()
        }
    }

    pub fn agent_data_spec(&self, p: &Value) -> Option<(String, String, Vec<String>)> {
        let s = |k: &str| p[k].as_str().unwrap_or("").to_owned();
        let n = |k: &str| p[k].as_f64().filter(|v| v.is_finite()).unwrap_or(0.0);
        let cancel = self.cancel.to_owned();
        Some(match p["kind"].as_str()? {
            "clean" => {
                let agent = core_desk::agent_data::rules::Agent::parse(&p["agent"])?;
                let ids: Vec<&str> = p["groups"].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default();
                let lines: Vec<String> = ids
                    .iter()
                    .map(|id| {
                        let names = core_desk::agent_data::rules::group_rule(agent, id).map_or_else(|| (*id).to_owned(), |r| r.names.join(", "));
                        format!("• {} - {names}", self.agent_group(id))
                    })
                    .collect();
                let (files, size, days) = (n("files"), s("size"), n("days"));
                let title = self.txa("host.desk.clean.title", &Args::new().plural(files as i64).set("size", &size));
                let age = if days > 0.0 { self.txa("host.desk.clean.ageDays", &Args::new().set("days", days)) } else { self.tx("host.desk.clean.ageAll") };
                let detail = self.txa("host.desk.clean.detail", &Args::new().set("lines", lines.join("\n")).set("age", age));
                (title, detail, vec![self.tx("host.desk.clean.confirm"), cancel])
            }
            "strip" => {
                let args = Args::new().set("files", n("files")).set("images", n("images")).set("size", s("size")).set("backup", s("backup"));
                (self.txa("host.desk.strip.title", &args), self.txa("host.desk.strip.detail", &args), vec![self.tx("host.desk.strip.confirm"), cancel])
            }
            "move" => {
                let args = Args::new().set("from", s("from")).set("to", s("to")).set("size", s("size")).set("original", s("original"));
                (self.txa("host.desk.move.title", &args), self.txa("host.desk.move.detail", &args), vec![self.tx("host.desk.move.confirm"), cancel])
            }
            "undo" => {
                let (folder, target, files) = (s("folder"), s("target"), n("newFiles"));
                let args = Args::new().set("folder", &folder).set("target", &target).set("files", files);
                let detail_key = match (p["originalDeleted"] == Value::Bool(true), files > 0.0) {
                    (true, _) => "host.desk.undo.detail.deleted",
                    (false, true) => "host.desk.undo.detail.newFiles",
                    (false, false) => "host.desk.undo.detail.plain",
                };
                let only = self.tx("host.desk.undo.confirm");
                let back = self.txa("host.desk.undo.copyBack", &Args::new().plural(files as i64));
                let buttons = if p["copyBack"] == Value::Bool(true) { vec![back, only, cancel] } else { vec![only, cancel] };
                (self.txa("host.desk.undo.title", &args), self.txa(detail_key, &args), buttons)
            }
            "delete" => {
                let args = Args::new().set("folder", s("folder")).set("size", s("size"));
                (self.txa("host.desk.delete.title", &args), self.txa("host.desk.delete.detail", &args), vec![self.tx("host.desk.delete.confirm"), cancel])
            }
            "discard" => {
                let args = Args::new().set("folder", s("folder"));
                (self.txa("host.desk.discard.title", &args), self.tx("host.desk.discard.detail"), vec![self.tx("host.desk.discard.confirm"), cancel])
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod agent_data_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn agent_data_texts_match_the_electron_strings() {
        let en = desk_text("en");
        let (t, d, b) = en.agent_data_spec(&json!({"kind": "clean", "agent": "claude", "groups": ["debugLogs"], "files": 1, "size": "2 KB", "days": 30})).unwrap();
        assert_eq!(t, "Delete 1 cache file (2 KB)?");
        assert!(d.starts_with("• Debug logs - debug, logs, telemetry"));
        assert!(d.contains("Only files not changed for 30 days."));
        assert_eq!(b, vec!["Delete".to_owned(), "Cancel".to_owned()]);
        let (_, _, b) = en.agent_data_spec(&json!({"kind": "undo", "folder": "/a", "target": "/b", "newFiles": 2, "copyBack": true})).unwrap();
        assert_eq!(b, vec!["Undo and copy back 2 files".to_owned(), "Undo".to_owned(), "Cancel".to_owned()]);
        assert!(en.agent_data_spec(&json!({"kind": "zzz"})).is_none());
        assert!(en.agent_data_spec(&json!({"kind": "clean", "agent": "x"})).is_none());
        assert_eq!(desk_text("vi").agent_data_spec(&json!({"kind": "discard", "folder": "/x"})).unwrap().0, "Xoá bản chép dở /x?");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_texts_match_the_electron_strings() {
        let en = desk_text("en");
        assert_eq!(en.backup_title(1), "Import 1 section and restart Orrery?");
        assert_eq!(en.backup_title(3), "Import 3 sections and restart Orrery?");
        assert_eq!(en.section("github"), "GitHub account names (tokens are added again)");
        assert_eq!(en.section("zzz"), "zzz");
        let detail = en.backup_detail(&["A".into(), "B".into()]);
        assert!(detail.starts_with("• A\n• B\n\nThese values replace"));
        assert_eq!(desk_text("vi").backup_title(1), "Nhập 1 mục và khởi động lại Orrery?");
        let named = en.backup_detail_for(Some("a.json"), &["A".into()]);
        assert!(named.starts_with("File: a.json\n\n• A\n\n"));
        assert!(desk_text("vi").backup_detail_for(Some("a.json"), &["A".into()]).starts_with("Tệp: a.json\n\n"));
        assert_eq!(en.backup_detail_for(None, &["A".into()]), en.backup_detail(&["A".into()]));
    }

    #[test]
    fn build_clean_texts_match_the_electron_strings() {
        let en = desk_text("en");
        assert_eq!(en.build_title(1, "2 MB"), "Delete 1 build folder (2 MB)?");
        assert_eq!(en.build_title(2, "2 MB"), "Delete 2 build folders (2 MB)?");
        assert_eq!(
            en.build_detail(&["a".into()], 2, false, true),
            "a\n…and 2 more\n\nThe next build rebuilds them and takes longer. They go to the Recycle Bin / Trash. Source files are never touched."
        );
        assert!(desk_text("vi").build_detail(&[], 0, true, false).starts_with("\n\nPhải cài lại gói"));
    }
}


#[cfg(test)]
mod mcp_tests {
    use super::*;

    #[test]
    fn mcp_texts_match_the_electron_strings() {
        let en = desk_text("en");
        assert_eq!(en.free_port_title("app", 5173), "An agent in “app” wants to free port 5173");
        assert!(en.free_port_detail(&["• x".into()]).starts_with("• x\n\nThe agent asked through Orrery's free_port tool."));
        assert_eq!(desk_text("vi").tg_receive_title("app"), "Agent ở “app” muốn bật nhận lệnh Telegram");
        let lines = en.kill_lines(&[serde_json::json!({"name": "vite", "ramBytes": 2147483648u64, "cmd": "node", "session": true, "pid": 7}), serde_json::json!({"name": "x", "ramBytes": null, "cmd": "", "session": false, "pid": 8})]);
        assert_eq!(lines, vec!["• vite (agent session) - 2.0 GB, pid 7\n   node".to_owned(), "• x - ?, pid 8".to_owned()]);
    }
}
