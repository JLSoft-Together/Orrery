use std::path::PathBuf;

use core_store::replay::replay_store;
use core_store::{MonitorEvent, ServerMessage};
use core_vm::client::Client;
use core_vm::state::MonitorState;
use serde_json::{json, Value};

fn store_tests(rel: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../core-store/tests").join(rel);
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

fn view(state: &MonitorState) -> Value {
    let terminals: Value = state.terminals.iter().map(|(k, v)| (k.to_string(), serde_json::to_value(v.as_ref()).unwrap())).collect::<serde_json::Map<_, _>>().into();
    let agents: Value = state.agents.iter().map(|(k, v)| (k.to_string(), serde_json::to_value(v.as_ref()).unwrap())).collect::<serde_json::Map<_, _>>().into();
    let mut links: Vec<Value> = state.peers.list().iter().map(|l| serde_json::to_value(l).unwrap()).collect();
    links.sort_by_key(|l| l["id"].as_str().unwrap_or("").to_string());
    json!({
        "terminals": terminals,
        "agents": agents,
        "links": links,
        "favorites": serde_json::to_value(&state.favorites.list).unwrap(),
        "jobs": serde_json::to_value(&state.extras.jobs).unwrap(),
        "limits": serde_json::to_value(&state.extras.limits).unwrap(),
        "response": serde_json::to_value(&state.extras.response).unwrap(),
        "loading": state.sessions_loading,
    })
}

fn activity_ids(state: &MonitorState) -> Vec<String> {
    state.activity.items().iter().map(|e| e.id.clone()).collect()
}

fn from_snapshot(m: &ServerMessage) -> MonitorState {
    let mut s = MonitorState::default();
    s.apply(&m.events, 0);
    s
}

fn frames(trace: &Value) -> Vec<ServerMessage> {
    trace["steps"].as_array().unwrap().iter().flat_map(|s| s["frames"].as_array().unwrap().clone()).map(|f| serde_json::from_value(f).unwrap()).collect()
}

fn same_activity(live: &MonitorState, snap: &MonitorState) {
    let mut want = activity_ids(snap);
    let mut got = activity_ids(live);
    want.sort();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn the_node_trace_replays_to_its_final_snapshot() {
    let trace = store_tests("replay/monitor.node.trace.json");
    let all = frames(&trace);
    let (last, live) = all.split_last().unwrap();
    assert!(matches!(last.events.first(), Some(MonitorEvent::Snapshot(_))));
    let mut client = Client::default();
    for m in live {
        client.on_message(m, 0);
    }
    assert_eq!(client.gate().last_seq(), last.seq);
    let want = from_snapshot(last);
    assert_eq!(view(client.state()), view(&want));
    same_activity(client.state(), &want);
    client.on_message(last, 0);
    assert_eq!(view(client.state()), view(&want));
}

#[test]
fn the_rust_store_replay_ends_where_the_node_frames_end() {
    let ops = store_tests("replay/monitor.ops.json");
    let (mut store, stats) = replay_store(&ops).unwrap();
    assert_eq!(stats.dropped, 0);
    let rust_final = store.snapshot_message();
    let trace = store_tests("replay/monitor.node.trace.json");
    let mut client = Client::default();
    for m in frames(&trace) {
        client.on_message(&m, 0);
    }
    let want = from_snapshot(&rust_final);
    assert_eq!(view(client.state()), view(&want));
    same_activity(client.state(), &want);
}

#[test]
fn every_golden_message_applies_and_snapshots_reset_the_entities() {
    for name in ["golden/demo-30x6.json", "golden/monitor-fixture.json"] {
        let doc = store_tests(name);
        let mut state = MonitorState::default();
        let mut snapshots = 0;
        for raw in doc["messages"].as_array().unwrap() {
            let m: ServerMessage = serde_json::from_value(raw.clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
            state.apply(&m.events, 0);
            if let Some(MonitorEvent::Snapshot(s)) = m.events.last() {
                snapshots += 1;
                let ids: Vec<String> = state.terminals.keys().map(|k| k.to_string()).collect();
                let mut want: Vec<String> = s.terminals.iter().map(|t| t.id.clone()).collect();
                want.sort();
                assert_eq!(ids, want, "{name}");
            }
        }
        assert!(snapshots >= 1, "{name}");
    }
}
