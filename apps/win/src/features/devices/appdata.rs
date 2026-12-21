use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::disk_fmt::format_size;
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq)]
pub struct DataFile {
    pub name: String,
    pub size: Option<f64>,
    pub wal: bool,
    pub prefs: bool,
}

pub fn parse_files(v: &Value) -> Vec<DataFile> {
    let one = |key: &str, prefs: bool| {
        list_of(v, key).iter().filter_map(move |f| Some(DataFile { name: str_of(f, "name")?.to_owned(), size: num_of(f, "size"), wal: bool_of(f, "wal"), prefs })).collect::<Vec<_>>()
    };
    let mut all = one("databases", false);
    all.extend(one("prefs", true));
    all
}

pub fn valid_pkg(p: &str) -> bool {
    let p = p.trim();
    p.contains('.') && p.len() <= 255 && p.split('.').all(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !s.starts_with(|c: char| c.is_ascii_digit()))
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "not-debuggable" => "devices.appdata.err.notDebuggable",
        "unknown-package" => "devices.appdata.err.unknownPackage",
        "cancelled" => "devices.appdata.err.cancelled",
        "empty" => "devices.appdata.err.empty",
        "too-large" => "devices.appdata.err.tooLarge",
        "bad-archive" => "devices.appdata.err.badArchive",
        "timeout" => "devices.appdata.err.timeout",
        "denied" | "invalid" => "devices.appdata.err.denied",
        _ => "devices.appdata.err.other",
    }
}

pub struct AppDataSheet {
    pub serial: String,
    pub name: String,
    pub pkg: Option<String>,
    pub files: Vec<DataFile>,
    pub skipped: u32,
    pub error: Option<String>,
}

impl AppDataSheet {
    pub fn new(serial: String, name: String) -> AppDataSheet {
        AppDataSheet { serial, name, pkg: None, files: Vec::new(), skipped: 0, error: None }
    }
}

impl SheetModel for AppDataSheet {
    fn id(&self) -> &'static str {
        "appdata"
    }
    fn icon(&self) -> Icon {
        Icon::FileData
    }
    fn title(&self, cx: &App) -> SharedString {
        t_args(cx, "devices.appdata.title", &[("name", self.name.clone())])
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        self.pkg.as_ref().map(|p| ("ccm:appdata-list", vec![json!(self.serial), json!(p)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if bool_of(v, "ok") {
            self.files = parse_files(v);
            self.skipped = num_of(v, "skipped").unwrap_or(0.0) as u32;
            self.error = None;
        } else {
            self.files.clear();
            self.error = Some(str_of(v, "error").unwrap_or("other").to_owned());
        }
        false
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "devices.appdata.field"))
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match (&self.pkg, &self.error) {
            (None, _) => t(cx, "devices.appdata.hint"),
            (_, Some(e)) => t_args(cx, error_key(e), &[("code", e.clone())]),
            (Some(p), None) => t_args(cx, "devices.appdata.where", &[("pkg", p.clone()), ("count", self.files.len().to_string()), ("skipped", self.skipped.to_string())]),
        })
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.files
            .iter()
            .map(|f| SheetRow {
                id: format!("{}:{}", if f.prefs { "p" } else { "d" }, f.name),
                title: f.name.clone(),
                meta: f.size.map(|s| format_size(Some(s))),
                badge: f.wal.then(|| t(cx, "devices.appdata.wal")),
                group: Some(t(cx, if f.prefs { "devices.appdata.prefs" } else { "devices.appdata.dbs" }).to_string()),
                ..Default::default()
            })
            .collect()
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let ready = self.pkg.is_some();
        vec![
            SheetAct::new("list", t(cx, "devices.appdata.list"), ButtonKind::Secondary).enabled(valid_pkg(field)),
            SheetAct::new("import", t(cx, "devices.appdata.import"), ButtonKind::Danger).icon(Icon::Upload).enabled(ready),
            SheetAct::new("export", t(cx, "devices.appdata.export"), ButtonKind::Primary).icon(Icon::Download).enabled(ready),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], field: &str, _: &App) -> Step {
        match act {
            "list" | "enter" => {
                if !valid_pkg(field) {
                    return Step::Nothing;
                }
                self.pkg = Some(field.trim().to_owned());
                Step::Reload
            }
            "export" => self.pkg.clone().map_or(Step::Nothing, |p| Step::Call { channel: "ccm:appdata-export", args: vec![json!(self.serial), json!(p)] }),
            "import" => self.pkg.clone().map_or(Step::Nothing, |p| Step::Call { channel: "ccm:appdata-import", args: vec![json!(self.serial), json!(p), json!(self.name)] }),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        if !bool_of(v, "ok") {
            let code = str_of(v, "error").unwrap_or("other").to_owned();
            return Step::Note(t_args(cx, error_key(&code), &[("code", code.clone())]));
        }
        match act {
            "export" => Step::Note(t_args(
                cx,
                "devices.appdata.exported",
                &[("files", num_of(v, "files").unwrap_or(0.0).to_string()), ("size", format_size(num_of(v, "bytes"))), ("dir", str_of(v, "inDir").unwrap_or("").to_owned())],
            )),
            "import" => Step::Seq(vec![
                Step::Note(t_args(cx, "devices.appdata.imported", &[("files", num_of(v, "files").unwrap_or(0.0).to_string()), ("size", format_size(num_of(v, "bytes")))])),
                Step::Reload,
            ]),
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "devices.appdata.emptyTitle"), t(cx, "devices.appdata.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_databases_then_prefs_and_validates_the_package() {
        let f = parse_files(&json!({ "databases": [{ "name": "a.db", "size": 10, "wal": true }], "prefs": [{ "name": "p.xml", "size": 2 }] }));
        assert_eq!(f.len(), 2);
        assert!(f[0].wal && !f[0].prefs && f[1].prefs);
        assert!(valid_pkg("com.example.app"));
        assert!(!valid_pkg("example") && !valid_pkg("com..x") && !valid_pkg("com.1x") && !valid_pkg("a b.c"));
        assert_eq!(error_key("not-debuggable"), "devices.appdata.err.notDebuggable");
    }

    #[test]
    fn writes_need_a_loaded_package() {
        let mut s = AppDataSheet::new("s1".into(), "Pixel".into());
        assert!(s.load().is_none());
        s.pkg = Some("com.ex".into());
        let (ch, args) = s.load().unwrap();
        assert_eq!((ch, args), ("ccm:appdata-list", vec![json!("s1"), json!("com.ex")]));
    }
}
