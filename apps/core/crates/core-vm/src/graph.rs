use serde::{Deserialize, Serialize};

pub const MAX_LANES: usize = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitLink {
    pub hash: String,
    pub parents: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Half {
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: usize,
    pub to: usize,
    pub color: u32,
    pub half: Half,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphRow {
    pub lane: usize,
    pub color: u32,
    pub edges: Vec<GraphEdge>,
    pub width: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphState {
    pub lanes: Vec<Option<String>>,
    pub colors: Vec<u32>,
    pub next: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphPage {
    pub state: GraphState,
    pub rows: Vec<GraphRow>,
}

pub fn clamp_lane(i: usize) -> usize {
    i.min(MAX_LANES - 1)
}

pub fn flat_rows(n: usize) -> Vec<GraphRow> {
    (0..n).map(|_| GraphRow { lane: 0, color: 0, edges: Vec::new(), width: 1 }).collect()
}

pub fn graph_width(rows: &[GraphRow]) -> usize {
    rows.iter().fold(1, |w, r| w.max(r.width))
}

fn free_slot(lanes: &[Option<String>]) -> usize {
    lanes.iter().position(Option::is_none).unwrap_or(lanes.len())
}

fn put<T: Clone + Default>(v: &mut Vec<T>, i: usize, x: T) {
    if i >= v.len() {
        v.resize(i + 1, T::default());
    }
    v[i] = x;
}

fn find(lanes: &[Option<String>], hash: &str) -> Option<usize> {
    lanes.iter().position(|l| l.as_deref() == Some(hash))
}

pub fn extend_graph(state: &GraphState, commits: &[CommitLink]) -> GraphPage {
    let mut lanes = state.lanes.clone();
    let mut colors = state.colors.clone();
    let mut next = state.next;
    let mut rows = Vec::with_capacity(commits.len());
    for commit in commits {
        let mut edges = Vec::new();
        let found = find(&lanes, &commit.hash);
        for (i, l) in lanes.iter().enumerate() {
            let Some(h) = l else { continue };
            let to = match found {
                Some(f) if *h == commit.hash => f,
                _ => i,
            };
            edges.push(GraphEdge { from: i, to, color: colors.get(i).copied().unwrap_or(0), half: Half::Top });
        }
        let lane = match found {
            Some(l) => l,
            None => {
                let l = free_slot(&lanes);
                put(&mut colors, l, next);
                next += 1;
                l
            }
        };
        let color = colors[lane];
        for l in lanes.iter_mut() {
            if l.as_deref() == Some(commit.hash.as_str()) {
                *l = None;
            }
        }
        let mut touched = Vec::new();
        match commit.parents.first() {
            Some(first) => {
                put(&mut lanes, lane, Some(first.clone()));
                edges.push(GraphEdge { from: lane, to: lane, color, half: Half::Bottom });
                touched.push(lane);
            }
            None => put(&mut lanes, lane, None),
        }
        for parent in commit.parents.iter().skip(1) {
            let j = match find(&lanes, parent) {
                Some(j) => j,
                None => {
                    let j = free_slot(&lanes);
                    put(&mut lanes, j, Some(parent.clone()));
                    put(&mut colors, j, next);
                    next += 1;
                    touched.push(j);
                    j
                }
            };
            edges.push(GraphEdge { from: lane, to: j, color: colors[j], half: Half::Bottom });
        }
        for (i, l) in lanes.iter().enumerate() {
            if l.is_some() && !touched.contains(&i) {
                edges.push(GraphEdge { from: i, to: i, color: colors.get(i).copied().unwrap_or(0), half: Half::Bottom });
            }
        }
        while matches!(lanes.last(), Some(None)) {
            lanes.pop();
            colors.pop();
        }
        let width = edges.iter().fold(lane + 1, |w, e| w.max(e.from + 1).max(e.to + 1));
        rows.push(GraphRow { lane, color, edges, width });
    }
    GraphPage { state: GraphState { lanes, colors, next }, rows }
}
