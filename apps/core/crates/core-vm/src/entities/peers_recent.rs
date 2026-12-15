use core_store::model::PeerLinkKind;
use serde::Serialize;

pub const SENT_MS: i64 = 4_000;
pub const RECEIVED_MS: i64 = 8_000;
pub const BOTH_MS: i64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PeerDir {
    Out,
    In,
    Both,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PeerNote {
    pub from: String,
    pub to: String,
    pub kind: PeerLinkKind,
    pub n: i64,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PeerRecent {
    pub dir: PeerDir,
    pub kind: PeerLinkKind,
    pub others: Vec<String>,
    pub n: i64,
    pub at: i64,
    pub until: i64,
}

fn window_of(note: &PeerNote, me: &str) -> i64 {
    if note.kind == PeerLinkKind::Opened {
        return if note.to == me { RECEIVED_MS } else { 0 };
    }
    if note.from == me {
        SENT_MS
    } else {
        RECEIVED_MS
    }
}

fn latest_of<'a>(notes: &[&'a PeerNote]) -> Option<&'a PeerNote> {
    notes.iter().copied().reduce(|x, y| if y.at >= x.at { y } else { x })
}

fn unique(ids: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in ids {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

pub fn recent_for(notes: &[PeerNote], me: &str, at: i64) -> Option<PeerRecent> {
    let mine: Vec<&PeerNote> = notes.iter().filter(|n| n.from == me || n.to == me).collect();
    let live: Vec<&PeerNote> = mine.iter().copied().filter(|n| n.at + window_of(n, me) > at).collect();
    let wide: Vec<&PeerNote> = mine.iter().copied().filter(|n| n.kind == PeerLinkKind::Message && n.at + RECEIVED_MS > at).collect();
    let latest_live = latest_of(&live);
    if let Some(latest) = latest_live.filter(|l| l.kind == PeerLinkKind::Opened) {
        let opened = live.iter().filter(|n| n.kind == PeerLinkKind::Opened && n.to == me).map(|n| n.from.clone());
        return Some(PeerRecent { dir: PeerDir::In, kind: PeerLinkKind::Opened, others: unique(opened), n: 1, at: latest.at, until: latest.at + RECEIVED_MS });
    }
    if let Some(newest) = latest_of(&wide) {
        let other = if newest.from == me { &newest.to } else { &newest.from };
        let with_other: Vec<&PeerNote> =
            mine.iter().copied().filter(|n| n.kind == PeerLinkKind::Message && n.at > at - BOTH_MS && (n.from == *other || n.to == *other)).collect();
        if with_other.iter().any(|n| n.from == me) && with_other.iter().any(|n| n.to == me) {
            return Some(PeerRecent {
                dir: PeerDir::Both,
                kind: PeerLinkKind::Message,
                others: vec![other.clone()],
                n: with_other.iter().map(|n| n.n).sum(),
                at: newest.at,
                until: newest.at + RECEIVED_MS,
            });
        }
    }
    let latest = latest_live?;
    let dir = if latest.from == me { PeerDir::Out } else { PeerDir::In };
    let same: Vec<&PeerNote> =
        live.iter().copied().filter(|n| n.kind == PeerLinkKind::Message && if dir == PeerDir::Out { n.from == me } else { n.to == me }).collect();
    let mut ordered = same.clone();
    ordered.sort_by_key(|n| std::cmp::Reverse(n.at));
    let others = unique(ordered.iter().map(|n| if dir == PeerDir::Out { n.to.clone() } else { n.from.clone() }));
    Some(PeerRecent { dir, kind: PeerLinkKind::Message, others, n: same.iter().map(|n| n.n).sum(), at: latest.at, until: latest.at + window_of(latest, me) })
}
