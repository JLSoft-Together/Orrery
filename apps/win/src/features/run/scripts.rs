use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{list_of, str_of};
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Script {
    pub name: String,
    pub run: String,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptGroup {
    pub source: String,
    pub file: Option<String>,
    pub items: Vec<Script>,
}

pub fn is_single_line(run: &str) -> bool {
    !run.contains(['\n', '\r'])
}

pub fn parse_groups(v: &Value) -> Vec<ScriptGroup> {
    list_of(v, "groups")
        .iter()
        .map(|g| ScriptGroup {
            source: str_of(g, "source").unwrap_or("").to_owned(),
            file: str_of(g, "file").map(str::to_owned),
            items: list_of(g, "items")
                .iter()
                .filter_map(|i| Some(Script { name: str_of(i, "name")?.to_owned(), run: str_of(i, "run")?.to_owned(), detail: str_of(i, "detail").map(str::to_owned) }))
                .collect(),
        })
        .collect()
}

pub struct ScriptsSheet {
    pub root: String,
    pub groups: Vec<ScriptGroup>,
}

impl ScriptsSheet {
    pub fn new(root: String) -> ScriptsSheet {
        ScriptsSheet { root, groups: Vec::new() }
    }

    fn script(&self, row: Option<&str>) -> Option<(&ScriptGroup, &Script)> {
        let mut it = row?.strip_prefix("s:")?.split(':');
        let (i, j): (usize, usize) = (it.next()?.parse().ok()?, it.next()?.parse().ok()?);
        let g = self.groups.get(i)?;
        Some((g, g.items.get(j)?))
    }
}

impl SheetModel for ScriptsSheet {
    fn id(&self) -> &'static str {
        "runscripts"
    }
    fn icon(&self) -> Icon {
        Icon::Terminal
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.scripts.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:scripts", vec![json!(self.root)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.groups = parse_groups(v);
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.scripts.hint"))
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        vec![
            (t(cx, "run.scripts.sources"), SharedString::from(self.groups.len().to_string())),
            (t(cx, "run.scripts.total"), SharedString::from(self.groups.iter().map(|g| g.items.len()).sum::<usize>().to_string())),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows = Vec::new();
        for (i, g) in self.groups.iter().enumerate() {
            let group = Some(g.source.clone());
            for (j, s) in g.items.iter().enumerate() {
                rows.push(SheetRow {
                    id: format!("s:{i}:{j}"),
                    title: s.name.clone(),
                    detail: Some(s.run.clone()),
                    meta: s.detail.clone(),
                    group: group.clone(),
                    actions: vec![
                        SheetAct::new("paste", t(cx, "run.scripts.paste"), ButtonKind::Secondary).icon(Icon::Send).enabled(is_single_line(&s.run)),
                        SheetAct::new("open", t(cx, "run.scripts.open"), ButtonKind::Ghost).icon(Icon::File).enabled(g.file.is_some()),
                    ],
                    ..Default::default()
                });
            }
        }
        rows
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("reload", t(cx, "run.scripts.rescan"), ButtonKind::Ghost).icon(Icon::Refresh)]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        match act {
            "reload" => Step::Reload,
            "paste" => self.script(row).map_or(Step::Nothing, |(_, s)| if is_single_line(&s.run) { Step::Fill(s.run.clone()) } else { Step::Note(t(cx, "run.scripts.multiline")) }),
            "open" => self.script(row).and_then(|(g, _)| g.file.as_ref()).map_or(Step::Nothing, |f| {
                if f.starts_with('/') || f.contains(":\\") || f.contains(":/") { Step::Open(f.clone()) } else { Step::Open(format!("{}/{}", self.root.trim_end_matches(['/', '\\']), f)) }
            }),
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.scripts.emptyTitle"), t_args(cx, "run.scripts.emptyBody", &[("root", self.root.clone())]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_line_commands_are_never_pasted() {
        assert!(is_single_line("npm run build") && !is_single_line("a\nb") && !is_single_line("a\r\nb"));
    }

    #[test]
    fn parses_groups_and_pastes_the_command_without_running_it() {
        let mut s = ScriptsSheet::new("/p".into());
        assert!(!s.parse(&json!({ "dir": "/p", "groups": [{ "source": "package.json", "file": "package.json", "items": [{ "name": "build", "run": "npm run build" }, { "bad": 1 }] }, { "source": "make", "file": null, "items": [] }] })));
        assert_eq!((s.groups.len(), s.groups[0].items.len()), (2, 1));
        let cx_free = s.script(Some("s:0:0")).map(|(_, x)| x.run.clone());
        assert_eq!(cx_free.as_deref(), Some("npm run build"));
        assert!(s.script(Some("s:0:5")).is_none() && s.script(None).is_none());
        assert!(!s.parse(&Value::Null));
        assert!(s.groups.is_empty());
    }
}
