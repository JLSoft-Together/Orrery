use serde::{Deserialize, Serialize};

pub const DROP_EDGE: f64 = 6.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RailDragSource {
    pub kind: String,
    pub pane_key: Option<String>,
    pub tab_key: String,
    pub cluster: String,
    pub title: String,
    pub detachable: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RailDropSpot {
    pub tab_key: String,
    pub cluster: String,
    pub top: f64,
    pub bottom: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RailClusterBox {
    pub key: String,
    pub top: f64,
    pub bottom: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum RailDropAim {
    #[serde(rename_all = "camelCase")]
    Merge { tab_key: String },
    Detach { y: f64 },
    Blocked,
}

fn boundaries(spots: &[&RailDropSpot]) -> Vec<f64> {
    let Some(first) = spots.first() else { return Vec::new() };
    let mut out = vec![first.top];
    for i in 1..spots.len() {
        if spots[i].tab_key != spots[i - 1].tab_key {
            out.push((spots[i - 1].bottom + spots[i].top) / 2.0);
        }
    }
    out.push(spots[spots.len() - 1].bottom);
    out
}

pub fn drop_target(src: &RailDragSource, y: f64, clusters: &[RailClusterBox], spots: &[RailDropSpot]) -> Option<RailDropAim> {
    let b = clusters.iter().find(|c| y >= c.top && y <= c.bottom)?;
    if b.key != src.cluster {
        let other = spots.iter().find(|s| s.cluster == b.key && s.bottom - s.top >= 2.0 && y >= s.top && y <= s.bottom);
        return Some(match other {
            Some(o) => RailDropAim::Merge { tab_key: o.tab_key.clone() },
            None => RailDropAim::Blocked,
        });
    }
    let mut mine: Vec<&RailDropSpot> = spots.iter().filter(|s| s.cluster == b.key && s.bottom - s.top >= 2.0).collect();
    mine.sort_by(|a, c| a.top.total_cmp(&c.top));
    let edges = boundaries(&mine);
    let spot = mine.iter().find(|s| y >= s.top && y <= s.bottom);
    if src.detachable {
        if let Some(edge) = edges.iter().find(|e| (y - **e).abs() <= DROP_EDGE) {
            return Some(RailDropAim::Detach { y: *edge });
        }
        if spot.is_none() {
            let seed = edges.first().copied().unwrap_or(y);
            let nearest = edges.iter().fold(seed, |best, e| if (y - e).abs() < (y - best).abs() { *e } else { best });
            return Some(RailDropAim::Detach { y: nearest });
        }
    }
    match spot {
        Some(s) if s.tab_key != src.tab_key => Some(RailDropAim::Merge { tab_key: s.tab_key.clone() }),
        _ => None,
    }
}
