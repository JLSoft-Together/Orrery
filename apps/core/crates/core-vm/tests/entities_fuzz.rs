use std::collections::BTreeMap;
use std::sync::Arc;

use core_store::{TerminalPatch, TerminalSession};
use core_vm::entities::{Entity, EntityMap, EntityOp};
use serde_json::json;

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn pick(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

enum Op {
    Upsert(TerminalSession),
    Patch(TerminalPatch),
    Remove(String),
}

const STATUSES: [&str; 4] = ["working", "waiting", "idle", "error"];
const TITLES: [&str; 4] = ["", "one", "two", "three"];

fn random_op(r: &mut Lcg) -> Op {
    let id = format!("t{}", r.pick(6));
    match r.pick(3) {
        0 => {
            let t = json!({ "id": id, "title": TITLES[r.pick(4) as usize], "status": STATUSES[r.pick(4) as usize] });
            Op::Upsert(serde_json::from_value(t).unwrap())
        }
        1 => {
            let mut p = json!({ "id": id });
            if r.pick(2) == 0 {
                p["title"] = json!(TITLES[r.pick(4) as usize]);
            }
            if r.pick(2) == 0 {
                p["status"] = json!(STATUSES[r.pick(4) as usize]);
            }
            if r.pick(3) == 0 {
                p["note"] = if r.pick(2) == 0 { json!(null) } else { json!("n") };
            }
            Op::Patch(serde_json::from_value(p).unwrap())
        }
        _ => Op::Remove(id),
    }
}

fn model_apply(model: &mut BTreeMap<String, TerminalSession>, op: &Op) {
    match op {
        Op::Upsert(t) => {
            model.insert(t.id.clone(), t.clone().sanitize());
        }
        Op::Remove(id) => {
            model.remove(id);
        }
        Op::Patch(p) => {
            if let Some(cur) = model.get_mut(&p.id) {
                cur.apply_patch(p);
                *cur = cur.clone().sanitize();
            }
        }
    }
}

#[test]
fn random_batches_match_a_one_op_at_a_time_model_and_report_exact_deltas() {
    let mut r = Lcg(0x5eed_2026);
    let mut map: EntityMap<TerminalSession> = EntityMap::default();
    let mut model: BTreeMap<String, TerminalSession> = BTreeMap::new();
    for round in 0..2_000 {
        let before: BTreeMap<String, Arc<TerminalSession>> = map.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        let ops: Vec<Op> = (0..1 + r.pick(8)).map(|_| random_op(&mut r)).collect();
        for op in &ops {
            model_apply(&mut model, op);
        }
        let refs: Vec<EntityOp<'_, TerminalSession>> = ops
            .iter()
            .map(|op| match op {
                Op::Upsert(t) => EntityOp::Upsert(t),
                Op::Patch(p) => EntityOp::Patch(p),
                Op::Remove(id) => EntityOp::Remove(id),
            })
            .collect();
        let delta = map.apply_ops(&refs);
        let got: BTreeMap<String, TerminalSession> = map.iter().map(|(k, v)| (k.to_string(), (**v).clone())).collect();
        assert_eq!(got, model, "round {round}");
        for (id, v) in map.iter() {
            let changed = before.get(id.as_ref()).is_none_or(|old| **old != **v);
            let kept = before.get(id.as_ref()).is_some_and(|old| Arc::ptr_eq(old, v));
            assert_eq!(delta.upserted.contains(id), changed, "round {round} {id}");
            assert_eq!(kept, !changed, "round {round} {id}");
        }
        for id in before.keys() {
            assert_eq!(delta.removed.iter().any(|r| r.as_ref() == id), !map.contains(id), "round {round} {id}");
        }
    }
}
