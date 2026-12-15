use std::collections::BTreeSet;

use core_store::model::{PeerLinkDir, PeerLinkKind};
use core_store::{PeerLink, PeerLinkPatch};
use serde::Serialize;

use super::peers_recent::{recent_for, PeerNote, PeerRecent, BOTH_MS, RECEIVED_MS, SENT_MS};
use super::time::parse_ms;

pub const WARM_MS: i64 = 15 * 60_000;
pub const COORDINATING_MIN: usize = 2;
pub const FRESH_MS: f64 = 10_000.0;
const PULSE_KEEP: usize = 32;
const NOTE_KEEP: usize = 64;
const COARSE_MS: i64 = 15_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeerPulse {
    pub key: u64,
    pub link_id: String,
    pub kind: PeerLinkKind,
    pub from: String,
    pub to: String,
    pub n: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    pub at: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeerRole {
    pub sent_to: Vec<String>,
    pub heard_from: Vec<String>,
    pub opened_by: Option<String>,
    pub opened: Vec<String>,
    pub coordinating: usize,
}

pub fn peer_link_id(a: &str, b: &str) -> String {
    if a.encode_utf16().lt(b.encode_utf16()) {
        format!("{a}>{b}")
    } else {
        format!("{b}>{a}")
    }
}

pub fn opened_link_id(by: &str, to: &str) -> String {
    format!("opened:{by}>{to}")
}

pub fn other_end<'a>(link: &'a PeerLink, terminal_id: &str) -> Option<&'a str> {
    if link.a == terminal_id {
        Some(&link.b)
    } else if link.b == terminal_id {
        Some(&link.a)
    } else {
        None
    }
}

fn sent(link: &PeerLink, id: &str) -> u64 {
    if link.a == id {
        link.ab
    } else if link.b == id {
        link.ba
    } else {
        0
    }
}

fn heard(link: &PeerLink, id: &str) -> u64 {
    if link.a == id {
        link.ba
    } else if link.b == id {
        link.ab
    } else {
        0
    }
}

fn fresh(link: &PeerLink, now_ms: i64) -> bool {
    now_ms as f64 - parse_ms(&link.last_at) < FRESH_MS
}

fn ends(link: &PeerLink, dir: PeerLinkDir) -> (&str, &str) {
    match dir {
        PeerLinkDir::Ab => (&link.a, &link.b),
        PeerLinkDir::Ba => (&link.b, &link.a),
    }
}

fn dirs(last: PeerLinkDir) -> [PeerLinkDir; 2] {
    match last {
        PeerLinkDir::Ab => [PeerLinkDir::Ba, PeerLinkDir::Ab],
        PeerLinkDir::Ba => [PeerLinkDir::Ab, PeerLinkDir::Ba],
    }
}

#[derive(Debug, Clone, Default)]
pub struct Peers {
    links: Vec<PeerLink>,
    opened: Vec<PeerLink>,
    pulses: Vec<PeerPulse>,
    notes: Vec<PeerNote>,
    seq: u64,
}

impl Peers {
    pub fn get(&self, id: &str) -> Option<&PeerLink> {
        self.links.iter().find(|l| l.id == id)
    }

    pub fn list(&self) -> Vec<&PeerLink> {
        self.links.iter().chain(self.opened.iter()).collect()
    }

    pub fn pulses(&self) -> &[PeerPulse] {
        &self.pulses
    }

    pub fn notes(&self) -> &[PeerNote] {
        &self.notes
    }

    pub fn warm(&self, now_ms: i64) -> Vec<&PeerLink> {
        let cutoff = (now_ms.div_euclid(COARSE_MS) * COARSE_MS - WARM_MS) as f64;
        self.list().into_iter().filter(|l| l.kind == PeerLinkKind::Opened || parse_ms(&l.last_at) > cutoff).collect()
    }

    pub fn links_of(&self, terminal_id: &str, now_ms: i64) -> Vec<&PeerLink> {
        self.warm(now_ms).into_iter().filter(|l| l.a == terminal_id || l.b == terminal_id).collect()
    }

    pub fn role_of(&self, terminal_id: &str, now_ms: i64) -> PeerRole {
        let mut role = PeerRole::default();
        for l in self.links_of(terminal_id, now_ms) {
            if l.kind == PeerLinkKind::Opened {
                if l.a == terminal_id {
                    role.opened.push(l.b.clone());
                } else {
                    role.opened_by = Some(l.a.clone());
                }
                continue;
            }
            let Some(other) = other_end(l, terminal_id) else { continue };
            if sent(l, terminal_id) > 0 {
                role.sent_to.push(other.to_string());
            }
            if heard(l, terminal_id) > 0 {
                role.heard_from.push(other.to_string());
            }
        }
        role.coordinating = if role.sent_to.len() >= COORDINATING_MIN { role.sent_to.len() } else { 0 };
        role
    }

    pub fn recent_of(&self, terminal_id: &str, now_ms: i64) -> Option<PeerRecent> {
        recent_for(&self.notes, terminal_id, now_ms)
    }

    pub fn next_change_at(&self, now_ms: i64) -> Option<i64> {
        self.notes.iter().flat_map(|n| [n.at + SENT_MS, n.at + RECEIVED_MS]).filter(|end| *end > now_ms).min()
    }

    fn note(&mut self, link: &PeerLink, from: &str, to: &str, n: i64, agent_id: Option<String>, at: i64) {
        if n <= 0 {
            return;
        }
        self.notes.retain(|x| x.at > at - BOTH_MS);
        self.notes.push(PeerNote { from: from.into(), to: to.into(), kind: link.kind, n, at });
        if self.notes.len() > NOTE_KEEP {
            self.notes.drain(..self.notes.len() - NOTE_KEEP);
        }
        self.seq += 1;
        self.pulses.push(PeerPulse { key: self.seq, link_id: link.id.clone(), kind: link.kind, from: from.into(), to: to.into(), n, agent_id, at });
        if self.pulses.len() > PULSE_KEEP {
            self.pulses.drain(..self.pulses.len() - PULSE_KEEP);
        }
    }

    fn pulse(&mut self, link: &PeerLink, delta_ab: i64, delta_ba: i64, now_ms: i64) {
        for dir in dirs(link.last_dir) {
            let n = if dir == PeerLinkDir::Ab { delta_ab } else { delta_ba };
            let (from, to) = ends(link, dir);
            let agent = if dir == link.last_dir { link.last_agent_id.clone() } else { None };
            self.note(link, from, to, n, agent, now_ms);
        }
    }

    pub fn replace_all(&mut self, links: &[PeerLink]) {
        self.links = links.iter().filter(|l| l.kind == PeerLinkKind::Message).cloned().collect();
    }

    pub fn upsert(&mut self, link: &PeerLink, quiet: bool, now_ms: i64) -> bool {
        if link.kind != PeerLinkKind::Message {
            return false;
        }
        if self.get(&link.id).is_some() {
            let patch = PeerLinkPatch {
                id: link.id.clone(),
                kind: Some(Some(link.kind)),
                a: Some(Some(link.a.clone())),
                b: Some(Some(link.b.clone())),
                ab: Some(Some(link.ab)),
                ba: Some(Some(link.ba)),
                first_at: Some(Some(link.first_at.clone())),
                last_at: Some(Some(link.last_at.clone())),
                last_dir: Some(Some(link.last_dir)),
                last_agent_id: link.last_agent_id.clone().map(Some),
            };
            return self.patch(&patch, quiet, now_ms);
        }
        self.links.push(link.clone());
        if !quiet && fresh(link, now_ms) {
            self.pulse(link, link.ab as i64, link.ba as i64, now_ms);
        }
        true
    }

    pub fn patch(&mut self, p: &PeerLinkPatch, quiet: bool, now_ms: i64) -> bool {
        let Some(current) = self.links.iter_mut().find(|l| l.id == p.id) else { return false };
        let (ab, ba) = (current.ab as i64, current.ba as i64);
        current.apply(p);
        let link = current.clone();
        if quiet || !fresh(&link, now_ms) {
            return true;
        }
        self.pulse(&link, link.ab as i64 - ab, link.ba as i64 - ba, now_ms);
        true
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.links.len();
        self.links.retain(|l| l.id != id);
        before != self.links.len()
    }

    pub fn drop_terminal(&mut self, terminal_id: &str) -> Vec<String> {
        let gone: Vec<String> = self.links.iter().filter(|l| l.a == terminal_id || l.b == terminal_id).map(|l| l.id.clone()).collect();
        self.links.retain(|l| l.a != terminal_id && l.b != terminal_id);
        gone
    }

    pub fn set_opened(&mut self, links: &[PeerLink], quiet: bool, now_ms: i64) {
        let known: BTreeSet<String> = self.opened.iter().map(|l| l.id.clone()).collect();
        self.opened = links.iter().map(|l| PeerLink { kind: PeerLinkKind::Opened, ..l.clone() }).collect();
        if quiet {
            return;
        }
        let fresh: Vec<PeerLink> = self.opened.iter().filter(|l| !known.contains(&l.id)).cloned().collect();
        for l in fresh {
            self.note(&l, &l.a, &l.b, 1, None, now_ms);
        }
    }
}
