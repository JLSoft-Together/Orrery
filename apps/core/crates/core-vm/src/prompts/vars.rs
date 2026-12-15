use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PromptVar {
    Branch,
    Project,
    Cwd,
}

pub const PROMPT_VARS: [PromptVar; 3] = [PromptVar::Branch, PromptVar::Project, PromptVar::Cwd];

impl PromptVar {
    fn token(self) -> &'static str {
        match self {
            PromptVar::Branch => "{branch}",
            PromptVar::Project => "{project}",
            PromptVar::Cwd => "{cwd}",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct VarContext {
    pub branch: Option<String>,
    pub project: Option<String>,
    pub cwd: Option<String>,
}

impl VarContext {
    fn get(&self, v: PromptVar) -> Option<&str> {
        match v {
            PromptVar::Branch => self.branch.as_deref(),
            PromptVar::Project => self.project.as_deref(),
            PromptVar::Cwd => self.cwd.as_deref(),
        }
        .filter(|s| !s.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Expanded {
    pub text: String,
    pub missing: Vec<PromptVar>,
}

fn var_at(rest: &str) -> Option<PromptVar> {
    PROMPT_VARS.into_iter().find(|v| rest.starts_with(v.token()))
}

pub fn used_vars(body: &str) -> Vec<PromptVar> {
    let mut out = Vec::new();
    for (i, _) in body.match_indices('{') {
        if let Some(v) = var_at(&body[i..]) {
            if !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}

pub fn expand_vars(body: &str, ctx: &VarContext) -> Expanded {
    let mut text = String::with_capacity(body.len());
    let mut missing = Vec::new();
    let mut i = 0;
    while i < body.len() {
        let rest = &body[i..];
        if let Some(v) = var_at(rest) {
            match ctx.get(v) {
                Some(value) => text.push_str(value),
                None => {
                    text.push_str(v.token());
                    if !missing.contains(&v) {
                        missing.push(v);
                    }
                }
            }
            i += v.token().len();
        } else {
            let c = rest.chars().next().unwrap_or('\0');
            text.push(c);
            i += c.len_utf8();
        }
    }
    Expanded { text, missing }
}
