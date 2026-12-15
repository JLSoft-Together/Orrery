mod golden_util;
mod support;

use golden_util::{load, strings};
use serde_json::{json, Value};
use term_core::menu::{
    is_plain_click, item_at_row, menu_layout_key, menu_question, menu_state_key, parse_term_menu,
    plan_confirm_keys, plan_highlight_keys, plan_menu_keys, read_screen, row_at, row_box, MenuPlan,
    MouseGate, ScreenBox, TermCursor, TermMenu,
};
use term_core::{ModelConfig, Platform, TermModel};

fn cursor_of(v: &Value) -> Option<TermCursor> {
    (!v.is_null()).then(|| TermCursor {
        x: v["x"].as_i64().unwrap(),
        y: v["y"].as_i64().unwrap(),
    })
}

fn menu_json(m: &TermMenu) -> Value {
    let items: Vec<Value> = m
        .items
        .iter()
        .map(|i| {
            let mut o =
                json!({"index": i.index, "label": i.label, "row": i.row, "selected": i.selected});
            if let Some(c) = i.checked {
                o["checked"] = json!(c);
            }
            if i.is_other {
                o["isOther"] = json!(true);
            }
            if i.is_submit {
                o["isSubmit"] = json!(true);
            }
            o
        })
        .collect();
    json!({
        "kind": m.kind.as_str(), "agent": m.agent, "items": items, "highlighted": m.highlighted,
        "numbered": m.numbered, "confident": m.confident, "firstRow": m.first_row, "lastRow": m.last_row,
    })
}

fn plan_json(p: Option<MenuPlan>) -> Value {
    p.map_or(
        Value::Null,
        |p| json!({"keys": p.keys, "after": p.after.as_str()}),
    )
}

fn check_case(c: &Value, group: &str) {
    let name = c["name"].as_str().unwrap();
    let tag = format!("{group}/{name}");
    let lines = strings(&c["lines"]);
    let menu = parse_term_menu(&lines, cursor_of(&c["cursor"]));
    if c["menu"].is_null() {
        assert!(menu.is_none(), "{tag}: expected no menu");
        return;
    }
    let menu = menu.unwrap_or_else(|| panic!("{tag}: expected a menu"));
    assert_eq!(menu_json(&menu), c["menu"], "{tag}: menu");
    assert_eq!(
        menu_question(&lines, &menu),
        c["question"].as_str().unwrap(),
        "{tag}: question"
    );
    assert_eq!(
        menu_layout_key(&menu),
        c["layoutKey"].as_str().unwrap(),
        "{tag}: layoutKey"
    );
    assert_eq!(
        menu_state_key(&menu),
        c["stateKey"].as_str().unwrap(),
        "{tag}: stateKey"
    );
    for entry in c["plans"].as_array().unwrap() {
        let item = entry["item"].as_u64().unwrap() as usize;
        for p in entry["plans"].as_array().unwrap() {
            let from = p["from"].as_u64().map(|f| f as usize);
            let at = format!("{tag}: item {item} from {from:?}");
            assert_eq!(
                plan_json(plan_menu_keys(&menu, item, from)),
                p["menu"],
                "{at}: menu"
            );
            assert_eq!(
                json!(plan_highlight_keys(&menu, item, from)),
                p["highlight"],
                "{at}: highlight"
            );
            assert_eq!(
                plan_json(plan_confirm_keys(&menu, item, from)),
                p["confirm"],
                "{at}: confirm"
            );
        }
    }
}

#[test]
fn text_fixtures_match_ts() {
    let g = load("menu.json");
    let cases = g["fixtures"].as_array().unwrap();
    assert_eq!(cases.len(), 23);
    assert_eq!(cases.iter().filter(|c| !c["menu"].is_null()).count(), 14);
    for c in cases {
        check_case(c, "fixture");
    }
}

#[test]
fn synthetic_cases_match_ts() {
    let g = load("menu.json");
    let cases = g["synthetic"].as_array().unwrap();
    assert!(cases.len() >= 14);
    for c in cases {
        check_case(c, "synthetic");
    }
}

fn replay(name: &str) -> TermModel {
    let root = support::fixtures_dir().join("bytes");
    let bytes = std::fs::read(root.join(format!("{name}.bin"))).unwrap();
    let meta: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(format!("{name}.json"))).unwrap())
            .unwrap();
    let mut m = TermModel::new(ModelConfig {
        cols: meta["cols"].as_u64().unwrap() as u16,
        rows: meta["rows"].as_u64().unwrap() as u16,
        scrollback: meta["scrollback"].as_u64().unwrap() as usize,
        platform: Platform::Windows,
    });
    let mut pos = 0;
    for s in meta["steps"].as_array().unwrap() {
        if s["op"].as_str().unwrap() == "feed" {
            let to = s["to"].as_u64().unwrap() as usize;
            m.feed(&bytes[pos..to]);
            pos = to;
        } else {
            m.resize(
                s["cols"].as_u64().unwrap() as u16,
                s["rows"].as_u64().unwrap() as u16,
            );
        }
    }
    m
}

#[test]
fn bin_fixtures_through_model_match_ts() {
    let g = load("menu.json");
    let cases = g["bins"].as_array().unwrap();
    assert_eq!(cases.len(), 10);
    let mut found = 0;
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let screen = read_screen(&replay(name));
        let want = strings(&c["lines"]);
        let mut got = screen.lines.clone();
        while got.last().is_some_and(|l| l.trim().is_empty()) {
            got.pop();
        }
        assert_eq!(got, want, "{name}: screen rows");
        let menu = parse_term_menu(&screen.lines, None);
        assert_eq!(
            menu.as_ref().map(menu_json).unwrap_or(Value::Null),
            c["menu"],
            "{name}: menu"
        );
        if let Some(m) = &menu {
            found += 1;
            assert_eq!(
                menu_question(&screen.lines, m),
                c["question"].as_str().unwrap(),
                "{name}: question"
            );
        }
        check_case(c, "bin");
    }
    assert!(found >= 2);
}

#[test]
fn bin_menus_are_confident_with_real_cursor() {
    for name in ["claude-menu-permission", "claude-ask-multi"] {
        let screen = read_screen(&replay(name));
        assert!(screen.at_bottom);
        let menu = parse_term_menu(&screen.lines, Some(screen.cursor)).unwrap();
        assert!(menu.confident, "{name}");
    }
}

fn gate_box(v: &Value) -> ScreenBox {
    ScreenBox {
        left: v["left"].as_f64().unwrap(),
        top: v["top"].as_f64().unwrap(),
        width: v["width"].as_f64().unwrap(),
        height: v["height"].as_f64().unwrap(),
    }
}

#[test]
fn hit_helpers_match_ts() {
    let g = load("menu.json");
    let h = &g["hits"];
    for c in h["rowAt"]
        .as_array()
        .unwrap()
        .iter()
        .chain(h["rowAtBadBox"].as_array().unwrap())
    {
        let got = row_at(
            gate_box(&c["box"]),
            c["rows"].as_i64().unwrap(),
            c["x"].as_f64().unwrap(),
            c["y"].as_f64().unwrap(),
        );
        assert_eq!(json!(got), c["expect"], "rowAt {c}");
    }
    for c in h["rowBox"].as_array().unwrap() {
        let b = row_box(
            gate_box(&c["box"]),
            c["rows"].as_i64().unwrap(),
            c["row"].as_i64().unwrap(),
        );
        let e = &c["expect"];
        for (got, key) in [
            (b.left, "left"),
            (b.top, "top"),
            (b.width, "width"),
            (b.height, "height"),
        ] {
            assert_eq!(got, e[key].as_f64().unwrap(), "rowBox {key} {c}");
        }
    }
    for c in h["isPlainClick"].as_array().unwrap() {
        let gate = MouseGate {
            button: c["button"].as_i64().unwrap() as i32,
            shift: c["shiftKey"].as_bool().unwrap(),
            alt: c["altKey"].as_bool().unwrap(),
            ctrl: c["ctrlKey"].as_bool().unwrap(),
            meta: c["metaKey"].as_bool().unwrap(),
        };
        assert_eq!(
            is_plain_click(gate),
            c["expect"].as_bool().unwrap(),
            "isPlainClick {c}"
        );
    }
    let permission = g["fixtures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "claude-permission")
        .unwrap();
    let menu = parse_term_menu(
        &strings(&permission["lines"]),
        cursor_of(&permission["cursor"]),
    )
    .unwrap();
    for c in h["itemAtRow"].as_array().unwrap() {
        let got = item_at_row(Some(&menu), c["row"].as_i64()).map(|i| i.index);
        assert_eq!(json!(got), c["expect"], "itemAtRow {c}");
    }
}
