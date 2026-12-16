use super::{metrics, query, registry};
use e2e_proto::{ErrorBody, NodeCond, WaitCond};
use gpui::{App, AsyncApp};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(16);

pub fn node_met(c: &NodeCond, infos: &[e2e_proto::NodeInfo]) -> Result<bool, ErrorBody> {
    let f = query::Filter { id: Some(&c.id), role: None, text: None, within: None, all: true };
    let hits = query::flat_matches(infos, &f)?;
    if let Some(n) = c.count {
        return Ok(hits.len() as u64 == n);
    }
    if c.hidden == Some(true) {
        return Ok(hits.iter().all(|h| !h.visible));
    }
    if hits.is_empty() {
        return Ok(false);
    }
    let mut ok = true;
    if let Some(v) = c.visible {
        ok &= hits.iter().any(|h| h.visible == v);
    }
    if let Some(e) = c.enabled {
        ok &= hits.iter().any(|h| h.enabled == e);
    }
    if let Some(t) = &c.text {
        ok &= hits.iter().any(|h| h.label.contains(t.as_str()) || h.value.contains(t.as_str()));
    }
    Ok(ok)
}

fn probe(cond: &WaitCond, cx: &mut App) -> Result<bool, ErrorBody> {
    match cond {
        WaitCond::Node(c) => {
            let infos = registry::with(cx, |r| r.infos());
            node_met(c, &infos)
        }
        WaitCond::Metric { metric, op, value } => {
            let v = metrics::metric_value(metric, cx).ok_or_else(|| ErrorBody::bad_args(format!("unknown metric {metric}")))?;
            metrics::compare(op, v, *value).ok_or_else(|| ErrorBody::bad_args(format!("bad op {op}")))
        }
        WaitCond::Idle { .. } => Ok(false),
    }
}

pub async fn wait_for(cond: WaitCond, timeout_ms: u64, cx: &mut AsyncApp) -> Result<Value, ErrorBody> {
    let start = Instant::now();
    let deadline = start + Duration::from_millis(timeout_ms);
    let mut seen = cx.update(|app| registry::with(app, |r| r.frame()));
    let mut quiet_since = Instant::now();
    loop {
        let now = Instant::now();
        let done = match &cond {
            WaitCond::Idle { idle } => {
                let frame = cx.update(|app| registry::with(app, |r| r.frame()));
                if frame != seen {
                    seen = frame;
                    quiet_since = now;
                }
                now.duration_since(quiet_since) >= Duration::from_millis(*idle)
            }
            other => cx.update(|app| probe(other, app))?,
        };
        if done {
            return Ok(json!({"elapsedMs": now.duration_since(start).as_millis() as u64}));
        }
        if now >= deadline {
            return Err(ErrorBody::timeout("waitFor condition not met", timeout_ms));
        }
        cx.background_executor().timer(POLL).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use e2e_proto::{Bounds, NodeInfo};

    fn n(id: &str, enabled: bool, visible: bool, label: &str) -> NodeInfo {
        NodeInfo { id: id.into(), role: "button".into(), label: label.into(), value: String::new(), bounds: Bounds { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }, enabled, focused: false, visible, children: vec![] }
    }

    fn cond(id: &str) -> NodeCond {
        NodeCond { id: id.into(), visible: None, hidden: None, enabled: None, text: None, count: None }
    }

    #[test]
    fn node_conditions() {
        let infos = vec![n("a.1", true, true, "Open"), n("a.2", false, false, "Closed")];
        assert!(node_met(&cond("a.*"), &infos).unwrap());
        assert!(!node_met(&cond("b.*"), &infos).unwrap());
        assert!(node_met(&NodeCond { count: Some(2), ..cond("a.*") }, &infos).unwrap());
        assert!(node_met(&NodeCond { hidden: Some(true), ..cond("b.*") }, &infos).unwrap());
        assert!(!node_met(&NodeCond { hidden: Some(true), ..cond("a.*") }, &infos).unwrap());
        assert!(node_met(&NodeCond { enabled: Some(false), ..cond("a.2") }, &infos).unwrap());
        assert!(node_met(&NodeCond { text: Some("Open".into()), ..cond("a.*") }, &infos).unwrap());
        assert!(!node_met(&NodeCond { text: Some("zzz".into()), ..cond("a.*") }, &infos).unwrap());
    }
}
