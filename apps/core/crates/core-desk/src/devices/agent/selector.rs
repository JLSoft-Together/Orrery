use core_adb::ui::{rank, screen_of, tap_point};
use core_adb::UiNode;
use serde_json::Value;

const FIELD_MAX: usize = 500;
const INDEX_MAX: u64 = 100;
const FIELDS: [&str; 7] = ["path", "text", "textContains", "id", "desc", "descContains", "cls"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selector {
    values: [Option<String>; 7],
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Miss {
    NotFound,
    OffScreen,
}

impl Selector {
    pub fn parse(v: &Value) -> Option<Selector> {
        let o = v.as_object()?;
        let mut out = Selector::default();
        for (slot, key) in out.values.iter_mut().zip(FIELDS) {
            match o.get(key) {
                None | Some(Value::Null) => {}
                Some(Value::String(s)) if !s.is_empty() && s.chars().count() <= FIELD_MAX => *slot = Some(s.clone()),
                Some(_) => return None,
            }
        }
        out.index = match o.get("index") {
            None | Some(Value::Null) => 0,
            Some(n) => n.as_u64().filter(|n| *n <= INDEX_MAX)? as usize,
        };
        out.values.iter().any(Option::is_some).then_some(out)
    }

    fn matches(&self, n: &UiNode) -> bool {
        let [path, text, text_in, id, desc, desc_in, cls] = &self.values;
        let same = |want: &Option<String>, got: &str| want.as_deref().is_none_or(|w| w == got);
        let holds = |want: &Option<String>, got: &str| want.as_deref().is_none_or(|w| got.to_lowercase().contains(&w.to_lowercase()));
        let tail = |full: &str, sep: char, want: &Option<String>| want.as_deref().is_none_or(|w| w == full || full.rsplit(sep).next() == Some(w));
        same(path, &n.path) && same(text, &n.text) && holds(text_in, &n.text) && tail(&n.resource_id, '/', id) && same(desc, &n.desc) && holds(desc_in, &n.desc) && tail(&n.class, '.', cls)
    }

    pub fn point(&self, nodes: &[UiNode]) -> Result<(i32, i32), Miss> {
        let hits: Vec<&UiNode> = nodes.iter().filter(|n| self.matches(n)).collect();
        if hits.is_empty() {
            return Err(Miss::NotFound);
        }
        let screen = screen_of(nodes);
        let ranked = rank(nodes, hits);
        if ranked.is_empty() {
            return Err(Miss::OffScreen);
        }
        let node = ranked.get(self.index).ok_or(Miss::NotFound)?;
        tap_point(nodes, node, screen).ok_or(Miss::OffScreen)
    }
}
