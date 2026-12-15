use serde::Serialize;

use crate::derive::rail::{is_busy_state, needs_user, row_lines, RailCheckout, RailCluster, RailRow, RailState};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RailSections {
    pub agents: Vec<RailCluster>,
    pub opened: Vec<RailCluster>,
    pub others: Vec<RailCluster>,
}

pub fn has_agent_work(c: &RailCluster) -> bool {
    c.live && c.checkouts.iter().any(|k| k.rows.iter().any(|r| is_busy_state(r.state) || needs_user(r.state) || r.state == RailState::Starting))
}

fn row_text(r: &RailRow) -> String {
    format!("{} {} {}", row_lines(r, "").first, r.agent, r.task.as_deref().unwrap_or("")).to_lowercase()
}

fn checkout_hit(k: &RailCheckout, q: &str) -> Option<RailCheckout> {
    if k.branch.as_deref().is_some_and(|b| b.to_lowercase().contains(q)) {
        return Some(k.clone());
    }
    let group_hit = |r: &RailRow| {
        r.group.as_deref().is_some_and(|g| !g.is_empty()) && k.groups.iter().any(|x| Some(x.key.as_str()) == r.group.as_deref() && x.title.to_lowercase().contains(q))
    };
    let rows: Vec<RailRow> = k.rows.iter().filter(|r| row_text(r).contains(q) || group_hit(r)).cloned().collect();
    if rows.is_empty() {
        return None;
    }
    let kept = |key: &str| rows.iter().any(|r| r.group.as_deref() == Some(key));
    let groups = k.groups.iter().filter(|g| kept(&g.key)).cloned().collect();
    Some(RailCheckout { rows, groups, ..k.clone() })
}

pub fn filter_cluster(c: &RailCluster, query: &str, label: &str) -> Option<RailCluster> {
    let q = crate::js::js_trim(query).to_lowercase();
    if q.is_empty() {
        return Some(c.clone());
    }
    if label.to_lowercase().contains(&q) || c.root.as_deref().is_some_and(|r| r.to_lowercase().contains(&q)) {
        return Some(c.clone());
    }
    let checkouts: Vec<RailCheckout> = c.checkouts.iter().filter_map(|k| checkout_hit(k, &q)).collect();
    (!checkouts.is_empty()).then(|| RailCluster { checkouts, ..c.clone() })
}

pub fn build_sections(clusters: &[RailCluster], query: &str, label: &dyn Fn(&RailCluster) -> String) -> RailSections {
    let mut out = RailSections { agents: Vec::new(), opened: Vec::new(), others: Vec::new() };
    for c in clusters {
        let Some(hit) = filter_cluster(c, query, &label(c)) else { continue };
        if !c.live {
            out.others.push(hit);
        } else if has_agent_work(c) {
            out.agents.push(hit);
        } else {
            out.opened.push(hit);
        }
    }
    out
}

pub fn rail_move_indexes(shown: &[String], all: &[String], from: usize, to: usize) -> Option<(f64, f64)> {
    let pos = |i: usize| shown.get(i).and_then(|k| all.iter().position(|a| a == k));
    let (a, b) = (pos(from)?, pos(to)?);
    (a != b).then_some((a as f64, b as f64))
}
