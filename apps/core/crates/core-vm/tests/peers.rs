mod vm_common;

use core_store::PeerLink;
use core_vm::entities::{opened_link_id, peer_link_id, parse_ms, PeerDir, PeerRecent, Peers, BOTH_MS, RECEIVED_MS, SENT_MS, WARM_MS};
use serde_json::{json, Value};
use vm_common::*;

const T0: &str = "2026-10-16T10:00:00.000Z";

fn t0() -> i64 {
    parse_ms(T0) as i64
}

fn iso(ms: i64) -> String {
    let base = parse_ms("2026-10-16T00:00:00.000Z") as i64;
    let d = ms - base;
    format!("2026-10-16T{:02}:{:02}:{:02}.{:03}Z", d / 3_600_000, d / 60_000 % 60, d / 1000 % 60, d % 1000)
}

fn link(a: &str, b: &str, over: Value) -> Value {
    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
    let mut l = json!({ "id": peer_link_id(a, b), "kind": "message", "a": lo, "b": hi, "ab": 1, "ba": 0, "firstAt": T0, "lastAt": T0, "lastDir": "ab" });
    merge(&mut l, over);
    l
}

fn snap(links: Vec<Value>) -> Value {
    snapshot(json!({ "collectorStartedAt": "", "supportedClaudeVersion": "", "terminals": [], "peerLinks": links }))
}

struct Rig {
    sim: Sim,
    seq: i64,
}

impl Rig {
    fn new() -> Rig {
        Rig { sim: Sim::at(T0), seq: 0 }
    }

    fn send(&mut self, events: Vec<Value>) {
        self.sim.on_message(msg(self.seq, Value::Array(events)));
        self.seq += 1;
    }

    fn now(&self) -> i64 {
        self.sim.wall()
    }

    fn peers(&self) -> &Peers {
        &self.sim.state().peers
    }

    fn recent(&self, id: &str) -> Option<PeerRecent> {
        self.peers().recent_of(id, self.now())
    }

    fn pulses(&self) -> Vec<(String, String, i64)> {
        self.peers().pulses().iter().map(|p| (p.from.clone(), p.to.clone(), p.n)).collect()
    }
}

fn created(l: Value) -> Value {
    json!({ "type": "link.created", "payload": l })
}

fn updated(p: Value) -> Value {
    json!({ "type": "link.updated", "payload": p })
}

#[test]
fn hydrates_links_from_the_snapshot_without_pulses() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![link("t1", "t2", json!({ "ab": 3, "ba": 2 }))])]);
    assert_eq!(r.peers().list().len(), 1);
    assert!(r.peers().pulses().is_empty());
    assert!(r.recent("t1").is_none());
}

#[test]
fn pulses_a_new_link_and_every_count_that_grows() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![])]);
    r.send(vec![created(link("t1", "t2", json!({})))]);
    assert_eq!(r.pulses(), vec![("t1".into(), "t2".into(), 1)]);
    r.send(vec![updated(json!({ "id": peer_link_id("t1", "t2"), "ab": 3, "lastDir": "ab" }))]);
    assert_eq!(r.pulses().last().cloned(), Some(("t1".into(), "t2".into(), 2)));
    r.send(vec![updated(json!({ "id": peer_link_id("t1", "t2"), "lastAt": iso(t0() + 5) }))]);
    assert_eq!(r.pulses().len(), 2);
}

#[test]
fn does_not_pulse_links_rebuilt_from_older_messages() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![])]);
    let old = iso(t0() - 60_000);
    r.send(vec![created(link("t1", "t2", json!({ "lastAt": old, "firstAt": old })))]);
    r.send(vec![updated(json!({ "id": peer_link_id("t1", "t2"), "ab": 2 }))]);
    assert_eq!(r.peers().list().len(), 1);
    assert!(r.peers().pulses().is_empty());
    r.send(vec![updated(json!({ "id": peer_link_id("t1", "t2"), "ab": 3, "lastAt": T0 }))]);
    assert_eq!(r.pulses().iter().map(|p| p.2).collect::<Vec<_>>(), vec![1]);
}

#[test]
fn shows_sent_for_4_s_and_received_for_8_s() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![]), created(link("t1", "t2", json!({})))]);
    let t1 = r.recent("t1").unwrap();
    assert_eq!((t1.dir, t1.others.clone(), t1.n), (PeerDir::Out, vec!["t2".to_string()], 1));
    let t2 = r.recent("t2").unwrap();
    assert_eq!((t2.dir, t2.others.clone(), t2.n), (PeerDir::In, vec!["t1".to_string()], 1));
    r.sim.advance((SENT_MS + 50) as f64);
    assert!(r.recent("t1").is_none());
    assert!(r.recent("t2").is_some());
    r.sim.advance((RECEIVED_MS - SENT_MS) as f64);
    assert!(r.recent("t2").is_none());
}

#[test]
fn reads_a_reply_within_30_s_as_talking_with() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![]), created(link("t1", "t2", json!({})))]);
    r.sim.advance((BOTH_MS - 1_000) as f64);
    let now = iso(r.now());
    r.send(vec![updated(json!({ "id": peer_link_id("t1", "t2"), "ba": 1, "lastDir": "ba", "lastAt": now }))]);
    let t1 = r.recent("t1").unwrap();
    assert_eq!((t1.dir, t1.others.clone(), t1.n), (PeerDir::Both, vec!["t2".to_string()], 2));
    let t2 = r.recent("t2").unwrap();
    assert_eq!((t2.dir, t2.others), (PeerDir::Both, vec!["t1".to_string()]));
}

#[test]
fn keeps_talking_with_for_8_s_on_the_side_that_replied() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![]), created(link("t1", "t2", json!({})))]);
    r.sim.advance(2_000.0);
    let now = iso(r.now());
    r.send(vec![updated(json!({ "id": peer_link_id("t1", "t2"), "ba": 1, "lastDir": "ba", "lastAt": now }))]);
    r.sim.advance((SENT_MS + 1_000) as f64);
    assert_eq!(r.recent("t2").map(|x| x.dir), Some(PeerDir::Both));
    r.sim.advance((RECEIVED_MS - SENT_MS) as f64);
    assert!(r.recent("t2").is_none());
}

#[test]
fn stays_quiet_while_the_collector_is_still_loading_sessions() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![]), json!({ "type": "sessions.loading", "payload": { "loading": true } }), created(link("t1", "t2", json!({})))]);
    assert_eq!(r.peers().list().len(), 1);
    assert!(r.peers().pulses().is_empty());
    r.send(vec![json!({ "type": "sessions.loading", "payload": { "loading": false } })]);
    let now = iso(r.now());
    r.send(vec![updated(json!({ "id": peer_link_id("t1", "t2"), "ab": 2, "lastAt": now }))]);
    assert_eq!(r.peers().pulses().len(), 1);
}

#[test]
fn keeps_the_warm_list_while_nothing_changes() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![link("a", "b", json!({}))])]);
    let ids = |p: &Peers, at: i64| p.warm(at).iter().map(|l| l.id.clone()).collect::<Vec<_>>();
    let first = ids(r.peers(), r.now());
    assert_eq!(ids(r.peers(), t0() + 20_000), first);
}

#[test]
fn lists_several_receivers_newest_first() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![]), created(link("a", "b", json!({})))]);
    r.sim.advance(500.0);
    r.send(vec![created(link("a", "c", json!({})))]);
    let a = r.recent("a").unwrap();
    assert_eq!((a.dir, a.others, a.n), (PeerDir::Out, vec!["c".to_string(), "b".to_string()], 2));
}

#[test]
fn counts_coordination_over_warm_links_only() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![link("a", "b", json!({})), link("a", "c", json!({})), link("b", "c", json!({ "ab": 0, "ba": 1, "lastDir": "ba" }))])]);
    let a = r.peers().role_of("a", r.now());
    assert_eq!((a.sent_to.clone(), a.heard_from.clone(), a.coordinating), (vec!["b".to_string(), "c".to_string()], vec![], 2));
    let c = r.peers().role_of("c", r.now());
    assert_eq!((c.sent_to.clone(), c.heard_from.clone(), c.coordinating), (vec!["b".to_string()], vec!["a".to_string()], 0));
    assert_eq!(r.peers().role_of("a", t0() + WARM_MS + 30_000).coordinating, 0);
}

#[test]
fn drops_links_of_a_removed_terminal_and_removed_links() {
    let mut r = Rig::new();
    r.send(vec![snap(vec![link("a", "b", json!({})), link("c", "d", json!({}))])]);
    r.send(vec![json!({ "type": "terminal.removed", "payload": { "id": "a" } }), json!({ "type": "link.removed", "payload": { "id": peer_link_id("c", "d") } })]);
    assert!(r.peers().list().is_empty());
}

#[test]
fn keeps_opened_links_apart_and_announces_only_new_ones() {
    let mut peers = Peers::default();
    let now = t0();
    let opened = |by: &str, to: &str| -> PeerLink {
        let mut l = link(by, to, json!({}));
        merge(&mut l, json!({ "id": opened_link_id(by, to), "kind": "opened", "a": by, "b": to }));
        serde_json::from_value(l).unwrap()
    };
    peers.set_opened(&[opened("a", "b")], true, now);
    assert!(peers.recent_of("b", now).is_none());
    peers.set_opened(&[opened("a", "b"), opened("a", "c")], false, now);
    let c = peers.recent_of("c", now).unwrap();
    assert_eq!((c.dir, c.kind.as_str(), c.others), (PeerDir::In, "opened", vec!["a".to_string()]));
    assert!(peers.recent_of("a", now).is_none());
    let a = peers.role_of("a", now);
    assert_eq!((a.opened, a.coordinating), (vec!["b".to_string(), "c".to_string()], 0));
    assert_eq!(peers.role_of("b", now).opened_by.as_deref(), Some("a"));
}
