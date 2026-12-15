use core_store::model::{CacheTtl, TerminalStatus};
use core_store::Agent;
use serde::{Deserialize, Serialize};

use crate::derive::local::parse_opt;
use crate::derive::pricing::price_of;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheState {
    pub expires_at: i64,
    pub expired: bool,
    pub extra_cost: Option<f64>,
    pub tokens: u64,
}

fn ttl_ms(ttl: CacheTtl) -> i64 {
    match ttl {
        CacheTtl::FiveMinutes => 5 * 60_000,
        CacheTtl::OneHour => 3_600_000,
    }
}

pub fn cache_state(agent: Option<&Agent>, terminal_status: TerminalStatus, now_ms: i64) -> Option<CacheState> {
    let agent = agent?;
    if terminal_status != TerminalStatus::Waiting && terminal_status != TerminalStatus::Idle {
        return None;
    }
    let at = parse_opt(agent.cache_at.as_deref())?;
    let ttl = agent.cache_ttl?;
    let tokens = agent.context_tokens.filter(|t| *t > 0)?;
    let expires_at = at + ttl_ms(ttl);
    let price = agent.model.as_deref().filter(|m| !m.is_empty()).and_then(price_of);
    let extra_cost = price.map(|p| {
        let write = if ttl == CacheTtl::OneHour { p.cache_write1h } else { p.cache_write5m };
        tokens as f64 * (write - p.cache_read) / 1_000_000.0
    });
    Some(CacheState { expires_at, expired: now_ms >= expires_at, extra_cost, tokens })
}

pub fn format_usd(value: f64) -> String {
    if value < 0.01 {
        "<$0.01".to_string()
    } else {
        format!("${:.*}", if value < 10.0 { 2 } else { 1 }, value)
    }
}
