#[derive(Clone, Debug, Default)]
pub struct Args {
    named: Vec<(Box<str>, String)>,
    plural: Option<i64>,
}

impl Args {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(mut self, name: &str, value: impl ToString) -> Self {
        let value = value.to_string();
        match self.named.iter_mut().find(|(k, _)| &**k == name) {
            Some(slot) => slot.1 = value,
            None => self.named.push((name.into(), value)),
        }
        self
    }

    pub fn plural(mut self, n: i64) -> Self {
        self.plural = Some(n);
        self
    }

    pub fn plural_count(&self) -> Option<i64> {
        self.plural
    }

    pub fn get(&self, name: &str) -> Option<String> {
        if let Some((_, v)) = self.named.iter().find(|(k, _)| &**k == name) {
            return Some(v.clone());
        }
        match (name, self.plural) {
            ("n" | "count", Some(p)) => Some(p.to_string()),
            _ => None,
        }
    }
}
