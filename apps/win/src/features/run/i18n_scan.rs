use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{bool_of, list_of, num_of, str_of};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

pub const PROMPT_KEYS_MAX: usize = 40;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Locale {
    pub locale: String,
    pub file: String,
    pub keys: u32,
    pub missing: Vec<String>,
    pub missing_n: u32,
    pub extra_n: u32,
    pub same_n: u32,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocaleSet {
    pub kind: String,
    pub dir: String,
    pub base: String,
    pub base_keys: u32,
    pub base_error: Option<String>,
    pub locales: Vec<Locale>,
}

fn n(v: &Value, k: &str) -> u32 {
    num_of(v, k).unwrap_or(0.0) as u32
}

pub fn parse_sets(v: &Value) -> Vec<LocaleSet> {
    list_of(v, "sets")
        .iter()
        .map(|s| LocaleSet {
            kind: str_of(s, "kind").unwrap_or("json").to_owned(),
            dir: str_of(s, "dir").unwrap_or("").to_owned(),
            base: str_of(&s["base"], "locale").unwrap_or("").to_owned(),
            base_keys: n(&s["base"], "keys"),
            base_error: str_of(&s["base"], "error").map(str::to_owned),
            locales: list_of(s, "locales")
                .iter()
                .map(|l| Locale {
                    locale: str_of(l, "locale").unwrap_or("").to_owned(),
                    file: list_of(l, "files").first().and_then(Value::as_str).unwrap_or("").to_owned(),
                    keys: n(l, "keys"),
                    missing: list_of(l, "missing").iter().filter_map(|k| str_of(k, "key")).map(str::to_owned).collect(),
                    missing_n: n(&l["counts"], "missing"),
                    extra_n: n(&l["counts"], "extra"),
                    same_n: n(&l["counts"], "same"),
                    error: str_of(l, "error").map(str::to_owned),
                })
                .collect(),
        })
        .collect()
}

pub fn locale_status(l: &Locale) -> Status {
    if l.error.is_some() {
        Status::Error
    } else if l.missing_n > 0 {
        Status::Waiting
    } else if l.extra_n > 0 || l.same_n > 0 {
        Status::Idle
    } else {
        Status::Done
    }
}

pub fn missing_list(l: &Locale) -> String {
    let shown: Vec<&str> = l.missing.iter().take(PROMPT_KEYS_MAX).map(String::as_str).collect();
    let more = (l.missing_n as usize).saturating_sub(shown.len());
    if more > 0 { format!("{} (+{more})", shown.join(", ")) } else { shown.join(", ") }
}

#[derive(Default)]
pub struct I18nSheet {
    pub root: String,
    pub sets: Vec<LocaleSet>,
    pub truncated: bool,
    pub error: Option<String>,
}

impl I18nSheet {
    pub fn new(root: String) -> I18nSheet {
        I18nSheet { root, ..Default::default() }
    }

    fn locale(&self, row: Option<&str>) -> Option<(&LocaleSet, &Locale)> {
        let mut it = row?.strip_prefix("l:")?.split(':');
        let (i, j): (usize, usize) = (it.next()?.parse().ok()?, it.next()?.parse().ok()?);
        let s = self.sets.get(i)?;
        Some((s, s.locales.get(j)?))
    }
}

impl SheetModel for I18nSheet {
    fn id(&self) -> &'static str {
        "i18nscan"
    }
    fn icon(&self) -> Icon {
        Icon::Globe
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.i18n.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:i18n-scan", vec![json!(self.root)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if !bool_of(v, "ok") {
            self.error = Some(str_of(v, "error").unwrap_or("failed").to_owned());
            self.sets.clear();
            return false;
        }
        self.error = None;
        self.truncated = bool_of(v, "truncated");
        self.sets = parse_sets(v);
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some(e) => t_args(cx, "run.i18n.failed", &[("error", e.clone())]),
            None if self.truncated => t(cx, "run.i18n.truncated"),
            None => t(cx, "run.i18n.hint"),
        })
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let locales: Vec<&Locale> = self.sets.iter().flat_map(|s| &s.locales).collect();
        vec![
            (t(cx, "run.i18n.sets"), SharedString::from(self.sets.len().to_string())),
            (t(cx, "run.i18n.locales"), SharedString::from(locales.len().to_string())),
            (t(cx, "run.i18n.gaps"), SharedString::from(locales.iter().filter(|l| l.missing_n > 0).count().to_string())),
            (t(cx, "run.i18n.missingTotal"), SharedString::from(locales.iter().map(|l| l.missing_n).sum::<u32>().to_string())),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows = Vec::new();
        for (i, s) in self.sets.iter().enumerate() {
            let group = Some(t_args(cx, "run.i18n.group", &[("kind", s.kind.clone()), ("dir", s.dir.clone()), ("base", s.base.clone()), ("keys", s.base_keys.to_string())]).to_string());
            for (j, l) in s.locales.iter().enumerate() {
                let meta = t_args(cx, "run.i18n.counts", &[("missing", l.missing_n.to_string()), ("extra", l.extra_n.to_string()), ("same", l.same_n.to_string())]).to_string();
                let st = locale_status(l);
                let label = match st {
                    Status::Error => t(cx, "run.i18n.unreadable"),
                    Status::Waiting => t(cx, "run.i18n.gap"),
                    Status::Idle => t(cx, "run.i18n.review"),
                    _ => t(cx, "run.i18n.complete"),
                };
                rows.push(SheetRow {
                    id: format!("l:{i}:{j}"),
                    title: l.locale.clone(),
                    detail: Some(l.file.clone()),
                    meta: Some(meta),
                    status: Some((st, label)),
                    group: group.clone(),
                    actions: vec![
                        SheetAct::new("agent", t(cx, "run.i18n.agent"), ButtonKind::Secondary).icon(Icon::Send).enabled(l.missing_n > 0),
                        SheetAct::new("open", t(cx, "run.i18n.open"), ButtonKind::Ghost).icon(Icon::File).enabled(!l.file.is_empty()),
                    ],
                    ..Default::default()
                });
            }
        }
        rows
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("reload", t(cx, "run.i18n.rescan"), ButtonKind::Ghost).icon(Icon::Refresh)]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        match act {
            "reload" => Step::Reload,
            "agent" => self.locale(row).map_or(Step::Nothing, |(s, l)| {
                Step::Fill(t_args(cx, "run.i18n.prompt", &[("locale", l.locale.clone()), ("base", s.base.clone()), ("dir", s.dir.clone()), ("keys", missing_list(l))]).to_string())
            }),
            "open" => self.locale(row).map_or(Step::Nothing, |(_, l)| Step::Open(format!("{}/{}", self.root.trim_end_matches(['/', '\\']), l.file))),
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.i18n.emptyTitle"), t(cx, "run.i18n.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan() -> Value {
        json!({ "ok": true, "truncated": false, "sets": [{ "kind": "android", "dir": "app/src/main/res", "base": { "locale": "default", "keys": 12, "files": ["a"] }, "locales": [
            { "locale": "vi", "files": ["app/src/main/res/values-vi/strings.xml"], "keys": 10, "counts": { "missing": 2, "extra": 0, "same": 1 }, "missing": [{ "key": "a" }, { "key": "b" }] },
            { "locale": "fr", "files": ["f"], "keys": 12, "counts": { "missing": 0, "extra": 0, "same": 0 } },
            { "locale": "de", "files": ["d"], "keys": 0, "counts": { "missing": 0, "extra": 0, "same": 0 }, "error": "invalid" }
        ] }] })
    }

    #[test]
    fn parses_sets_status_and_prompt_keys() {
        let mut s = I18nSheet::new("/p".into());
        assert!(!s.parse(&scan()));
        let ls = &s.sets[0].locales;
        assert_eq!((s.sets[0].base.as_str(), s.sets[0].base_keys), ("default", 12));
        assert_eq!((locale_status(&ls[0]), locale_status(&ls[1]), locale_status(&ls[2])), (Status::Waiting, Status::Done, Status::Error));
        assert_eq!(missing_list(&ls[0]), "a, b");
        assert_eq!(s.locale(Some("l:0:1")).map(|(_, l)| l.locale.as_str()), Some("fr"));
        assert!(s.locale(Some("l:9:0")).is_none() && s.locale(None).is_none());
        assert!(!s.parse(&json!({ "ok": false, "error": "failed" })));
        assert!(s.sets.is_empty() && s.error.is_some());
    }

    #[test]
    fn long_missing_lists_are_capped_with_a_remainder() {
        let l = Locale { missing: (0..60).map(|i| format!("k{i}")).collect(), missing_n: 75, ..Default::default() };
        let text = missing_list(&l);
        assert!(text.ends_with("(+35)") && text.contains("k39") && !text.contains("k40"));
    }
}
