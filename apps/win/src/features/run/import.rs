use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::Reply;
use crate::vm::run_dto::{RunConfig, parse_run_configs};
use crate::vm::run_import::{Candidate, classify, summary};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::time::Duration;

pub struct ImportSheet {
    pub root: String,
    pub items: Vec<Candidate>,
    have: Vec<RunConfig>,
    scanning: bool,
}

impl ImportSheet {
    pub fn new(root: String) -> ImportSheet {
        ImportSheet { root, items: Vec::new(), have: Vec::new(), scanning: false }
    }

    fn pickable(&self, sel: &[String]) -> Vec<String> {
        self.items.iter().filter(|c| !c.imported && sel.contains(&c.config.id)).map(|c| c.config.id.clone()).collect()
    }
}

impl SheetModel for ImportSheet {
    fn id(&self) -> &'static str {
        "runimport"
    }
    fn icon(&self) -> Icon {
        Icon::Download
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.imp.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn timeout(&self) -> Option<Duration> {
        Some(Duration::from_secs(30))
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(if self.scanning { ("ccm:run-config-import", vec![json!(self.root), json!("scan")]) } else { ("ccm:run-configs", vec![json!(self.root)]) })
    }
    fn parse(&mut self, v: &Value) -> bool {
        if self.scanning {
            self.items = classify(parse_run_configs(v), &self.have);
            self.scanning = false;
            return false;
        }
        self.have = parse_run_configs(v);
        self.scanning = true;
        true
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.imp.hint"))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.items
            .iter()
            .map(|c| SheetRow {
                id: c.config.id.clone(),
                title: c.config.name.clone(),
                detail: Some(summary(&c.config)),
                meta: Some(c.config.config_type.clone()),
                status: Some(if c.imported {
                    (Status::Done, t(cx, "run.imp.imported"))
                } else if c.clash {
                    (Status::Waiting, t(cx, "run.imp.clash"))
                } else {
                    (Status::Idle, t(cx, "run.imp.new"))
                }),
                selectable: !c.imported,
                wrap: true,
                ..Default::default()
            })
            .collect()
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        let n = self.pickable(sel).len();
        vec![
            SheetAct::new("rescan", t(cx, "run.imp.rescan"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("import", t_args(cx, "run.imp.import", &[("n", n.to_string())]), ButtonKind::Primary).icon(Icon::Download).enabled(n > 0),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, sel: &[String], _: &str, _: &App) -> Step {
        match act {
            "rescan" => {
                self.scanning = false;
                self.items.clear();
                Step::Reload
            }
            "import" => {
                let ids = self.pickable(sel);
                if ids.is_empty() { Step::Nothing } else { Step::Call { channel: "ccm:run-config-import", args: vec![json!(self.root), json!(ids)] } }
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) => {
                let n = v.as_array().map_or(0, Vec::len);
                self.scanning = false;
                self.items.clear();
                let note = if n == 0 { t(cx, "run.imp.none") } else { t_args(cx, "run.imp.done", &[("n", n.to_string())]) };
                Step::Seq(vec![Step::Reload, Step::Note(note)])
            }
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.imp.emptyTitle"), t(cx, "run.imp.emptyBody"))
    }
}
