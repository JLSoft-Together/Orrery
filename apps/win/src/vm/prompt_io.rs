use super::prompts::{Draft, Prompt, set_add, set_update};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DupMode {
    Both,
    Overwrite,
    Skip,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportPlan {
    pub drafts: Vec<Draft>,
    pub skipped: usize,
    pub dups: usize,
}

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

pub fn plan(existing: &[Prompt], drafts: Vec<Draft>, skipped: usize) -> ImportPlan {
    let dups = drafts.iter().filter(|d| existing.iter().any(|p| same(&p.title, &d.title))).count();
    ImportPlan { drafts, skipped, dups }
}

pub fn ops(existing: &[Prompt], plan: &ImportPlan, mode: DupMode) -> Vec<Value> {
    let mut fresh = Vec::new();
    let mut out = Vec::new();
    for d in &plan.drafts {
        match existing.iter().find(|p| same(&p.title, &d.title)) {
            Some(p) if mode == DupMode::Overwrite => out.push(set_update(&p.id, d)),
            Some(_) if mode == DupMode::Skip => {}
            _ => fresh.push(d.clone()),
        }
    }
    if fresh.len() == 1 {
        out.push(set_add(&fresh[0]));
    } else if !fresh.is_empty() {
        let items: Vec<Value> = fresh.iter().map(|d| json!({ "title": d.title, "body": d.body, "scope": d.scope })).collect();
        out.push(json!({ "op": "import", "items": items }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(id: &str, title: &str) -> Prompt {
        Prompt { id: id.into(), title: title.into(), body: "b".into(), scope: "all".into(), updated_at: 0 }
    }

    fn d(title: &str) -> Draft {
        Draft { title: title.into(), body: "new".into(), scope: "all".into() }
    }

    #[test]
    fn duplicates_follow_the_chosen_mode() {
        let have = vec![p("1", "Review")];
        let plan = plan(&have, vec![d("review "), d("Ship"), d("Docs")], 1);
        assert_eq!((plan.dups, plan.skipped), (1, 1));
        let both = ops(&have, &plan, DupMode::Both);
        assert_eq!(both.len(), 1);
        assert_eq!(both[0]["items"].as_array().map(Vec::len), Some(3));
        let over = ops(&have, &plan, DupMode::Overwrite);
        assert_eq!(over[0]["item"]["id"], "1");
        assert_eq!(over[1]["items"].as_array().map(Vec::len), Some(2));
        let skip = ops(&have, &plan, DupMode::Skip);
        assert_eq!(skip.len(), 1);
        assert_eq!(skip[0]["items"].as_array().map(Vec::len), Some(2));
        assert_eq!(ops(&have, &ImportPlan { drafts: vec![d("One")], ..Default::default() }, DupMode::Both)[0]["op"], "upsert");
    }
}
