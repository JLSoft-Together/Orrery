mod build;
mod env;
mod parse;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use build::{build_request, is_http_file, pretty_json, request_at, resolve, status_tone, BuiltRequest, Drawn, Dynamic, Resolved, Shown};
pub use env::{env_names, env_vars, is_secret_name, parse_env_file};
pub use parse::parse_http_file;

pub const MASK: &str = "•••";

pub type Vars = BTreeMap<String, String>;
pub type HttpEnvs = BTreeMap<String, Vars>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpFileRequest {
    pub name: Option<String>,
    pub line: usize,
    pub start_line: usize,
    pub end_line: usize,
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HttpFile {
    pub requests: Vec<HttpFileRequest>,
    pub vars: Vars,
}
