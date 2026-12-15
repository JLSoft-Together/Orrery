use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SECRET_KINDS: [&str; 8] = ["github", "aws", "openai", "slack", "cloudflare", "private-key", "env", "assignment"];
pub const SCAN_NOTICE_MS: u64 = 300;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretHit {
    pub path: String,
    pub line: i64,
    pub kind: String,
    pub masked: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

impl std::fmt::Debug for SecretHit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SecretHit({}:{} {})", self.path, self.line, self.kind)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretBlock {
    pub ok: bool,
    pub error: String,
    pub hits: Vec<SecretHit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    #[serde(default, rename = "scanError", skip_serializing_if = "Option::is_none")]
    pub scan_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SecretFile {
    pub path: String,
    pub hits: Vec<SecretHit>,
}

pub fn is_secret_block(res: &Value) -> bool {
    res.is_object() && res.get("ok") == Some(&Value::Bool(false)) && res.get("error").and_then(Value::as_str) == Some("secrets")
}

pub fn kind_key(kind: &str) -> String {
    let known = SECRET_KINDS.contains(&kind);
    format!("secretGuard.kind.{}", if known { kind } else { "other" })
}

pub fn group_hits(hits: &[SecretHit]) -> Vec<SecretFile> {
    let mut files: Vec<SecretFile> = Vec::new();
    for h in hits {
        match files.iter_mut().find(|f| f.path == h.path) {
            Some(f) => f.hits.push(h.clone()),
            None => files.push(SecretFile { path: h.path.clone(), hits: vec![h.clone()] }),
        }
    }
    for f in &mut files {
        f.hits.sort_by_key(|h| h.line);
    }
    files
}

pub fn without_path(block: &SecretBlock, path: &str) -> SecretBlock {
    SecretBlock { hits: block.hits.iter().filter(|h| h.path != path).cloned().collect(), ..block.clone() }
}

pub fn is_empty_block(block: &SecretBlock) -> bool {
    block.scan_error.as_deref().is_none_or(str::is_empty) && block.hits.is_empty()
}

pub fn scan_notice_due(elapsed_ms: u64) -> bool {
    elapsed_ms >= SCAN_NOTICE_MS
}
