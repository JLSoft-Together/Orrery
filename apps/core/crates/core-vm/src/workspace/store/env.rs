use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::layout::Size;
use super::super::model::Pane;

pub trait WsIds: Send {
    fn key(&mut self, prefix: char, now: f64) -> String;
    fn uuid(&mut self) -> String;
}

#[derive(Clone, Debug, Default)]
pub struct SeqIds {
    pub stamp: Option<String>,
    pub seq: u64,
    pub uuids: u64,
}

pub fn base36(mut n: u64) -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    loop {
        out.push(D[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

impl WsIds for SeqIds {
    fn key(&mut self, prefix: char, now: f64) -> String {
        let stamp = self.stamp.clone().unwrap_or_else(|| base36(now.max(0.0) as u64));
        let n = self.seq;
        self.seq += 1;
        format!("{prefix}{stamp}{}", base36(n))
    }

    fn uuid(&mut self) -> String {
        let n = self.uuids;
        self.uuids += 1;
        format!("00000000-0000-4000-8000-{n:012x}")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeepSeekGate {
    pub enabled: bool,
    pub ready: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WsTerminal {
    pub id: String,
    pub status: String,
    pub ended_at: Option<String>,
    pub claude_session_id: Option<String>,
    pub codex_session_id: Option<String>,
    pub deepseek_session_id: Option<String>,
}

impl WsTerminal {
    pub fn holds(&self, id: &str) -> bool {
        [&self.claude_session_id, &self.codex_session_id, &self.deepseek_session_id].iter().any(|s| s.as_deref() == Some(id))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PendingLaunch {
    pub agent: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PendingAccount {
    pub agent: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

pub type Namer = Box<dyn Fn(&Pane) -> String + Send>;

pub struct WsEnv {
    pub ids: Box<dyn WsIds>,
    pub now: f64,
    pub canvas: Size,
    pub deepseek: DeepSeekGate,
    pub default_account: BTreeMap<String, String>,
}

impl Default for WsEnv {
    fn default() -> Self {
        WsEnv { ids: Box::new(SeqIds::default()), now: 0.0, canvas: Size { w: 0.0, h: 0.0 }, deepseek: DeepSeekGate::default(), default_account: BTreeMap::new() }
    }
}

