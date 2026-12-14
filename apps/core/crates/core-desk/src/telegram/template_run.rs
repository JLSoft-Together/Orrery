use super::base::{Entry, Target, Tg, EVENT};
use super::html::Row;
use super::templates::{offers, rows, still_waiting};
use super::text::{esc, inbound, template, template_sent};
use super::text_act::act;
use serde_json::{json, Map, Value};

impl Tg {
    pub fn template_rows(&self, e: &Value, entry: &Entry) -> Vec<Row> {
        if !offers(e) {
            return Vec::new();
        }
        let list = self.lock().data.templates.clone();
        let group = format!("tp:{}:{}", entry.terminal_id, entry.since.map(crate::js::number).unwrap_or_default());
        let keys: Vec<(String, String)> = list
            .iter()
            .map(|t| {
                let label = self.deps.masker.clean(&t.label);
                let key = self.add_action(Entry { kind: "tp".into(), extra: Some(t.id.clone()), label: Some(label.clone()), group: Some(group.clone()), ..entry.clone() });
                (key, label)
            })
            .collect();
        rows(&keys)
    }

    fn template_row(&self, terminal: &str) -> Option<Value> {
        let rows = (self.deps.host)("telegram.terminals", json!({ "ids": [terminal] })).ok()?;
        rows.as_array()?.iter().find(|r| r["id"] == terminal).cloned()
    }

    fn type_template(&self, entry: &Entry, text: &str, from: &str) -> Value {
        let link = self.lock().links.iter().find(|l| super::fast::agent_link(l) && l["terminal"] == entry.terminal_id.as_str()).cloned();
        if let Some(l) = link.as_ref().filter(|l| l["busy"] != true) {
            if let Some(pane) = l["pane"].as_str() {
                let data = super::fast::paste_data(text);
                let typed = data.len() <= super::fast::TYPE_MAX && (self.deps.host)("telegram.type", json!({ "pane": pane, "data": data, "submit": true })).ok() == Some(Value::Bool(true));
                if typed {
                    (self.deps.emit)(EVENT, json!({ "typed": { "terminalId": entry.terminal_id, "pane": pane, "name": entry.name, "from": from, "text": text } }));
                    return json!({ "ok": true });
                }
            }
        }
        let mut req = match link.as_ref().and_then(|l| l["pane"].as_str()) {
            Some(pane) => {
                let mut r = Tg::req("answer", &entry.project);
                r["target"] = Target::Pane(pane.to_string()).value();
                r
            }
            None => {
                let mut r = Tg::req("send", &entry.project);
                r["target"] = Target::Terminal(entry.terminal_id.clone()).value();
                r
            }
        };
        req["text"] = json!(text);
        req["from"] = json!(from);
        self.ask(req)
    }

    pub fn on_template(&self, id: &str, key: &str, entry: &Entry, cb: &Value) {
        let vi = self.vi();
        let msg_id = cb["message"]["message_id"].as_i64();
        let tpl = self.lock().data.templates.iter().find(|t| Some(&t.id) == entry.extra.as_ref()).cloned();
        let fresh = match (&tpl, entry.since) {
            (Some(_), Some(since)) => self.template_row(&entry.terminal_id).is_some_and(|r| still_waiting(&r, since)),
            _ => false,
        };
        let Some(tpl) = tpl.filter(|_| fresh) else {
            self.retire(key, entry);
            self.clear_markup(&entry.chat_id, msg_id);
            self.answer(id, Some(template(vi, "invalid")));
            return;
        };
        let from = Tg::name_of(&self.lock(), cb["from"]["id"].as_i64().unwrap_or(0));
        let res = self.type_template(entry, &tpl.text, &from);
        if res["ok"] != true {
            let html = match res["error"].as_str() {
                Some("busy") => act(vi, "keysBusy"),
                Some(e @ ("offline" | "loading" | "noReply" | "gone" | "none")) => inbound(vi, e),
                _ => inbound(vi, "unavailable"),
            };
            self.answer(id, Some(html));
            return;
        }
        self.retire(key, entry);
        self.clear_markup(&entry.chat_id, msg_id);
        self.answer(id, Some(template(vi, "sent")));
        let label = esc(&self.deps.masker.clean(&tpl.label));
        let name = esc(&self.deps.masker.clean(&entry.name));
        self.post(&entry.chat_id, entry.thread_id, &template_sent(vi, &label, &name), Map::new());
    }
}
