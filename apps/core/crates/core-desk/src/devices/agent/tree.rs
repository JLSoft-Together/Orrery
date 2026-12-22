use crate::devices::uidump::clip_text;
use core_adb::UiNode;
use serde_json::{json, Value};

fn is_ancestor(a: &str, b: &str) -> bool {
    b.len() > a.len() && b.starts_with(a) && b.as_bytes()[a.len()] == b'.'
}

fn visible(b: (i32, i32, i32, i32), screen: (i32, i32)) -> [i32; 4] {
    let r = (b.0.max(0), b.1.max(0), b.2.min(screen.0), b.3.min(screen.1));
    if r.2 > r.0 && r.3 > r.1 {
        [r.0, r.1, r.2, r.3]
    } else {
        [b.0, b.1, b.2, b.3]
    }
}

pub fn hide_passwords(nodes: &mut [UiNode]) {
    for n in nodes.iter_mut().filter(|n| n.password) {
        n.text.clear();
    }
}

pub fn dump_nodes(nodes: &[UiNode], screen: (i32, i32)) -> Vec<Value> {
    let mut stack: Vec<usize> = Vec::new();
    let mut out = Vec::with_capacity(nodes.len());
    for (i, n) in nodes.iter().enumerate() {
        while stack.last().is_some_and(|p| !is_ancestor(&nodes[*p].path, &n.path)) {
            stack.pop();
        }
        out.push(json!({
            "parent": stack.last().map_or(-1, |p| *p as i64),
            "depth": stack.len(),
            "cls": clip_text(&n.class),
            "resId": clip_text(&n.resource_id),
            "text": if n.password { String::new() } else { clip_text(&n.text) },
            "desc": clip_text(&n.desc),
            "pkg": clip_text(&n.package),
            "bounds": visible(n.bounds, screen),
            "clickable": n.clickable,
            "focusable": n.focusable.unwrap_or(n.clickable || n.long_clickable || n.checkable || n.focused),
        }));
        stack.push(i);
    }
    out
}

pub fn from_dump(dump: &Value) -> Vec<UiNode> {
    let empty = Vec::new();
    let list = dump["nodes"].as_array().unwrap_or(&empty);
    let mut out: Vec<UiNode> = Vec::with_capacity(list.len());
    let mut kids: Vec<u32> = Vec::with_capacity(list.len());
    let mut roots = 0u32;
    for v in list {
        let parent = v["parent"].as_i64().and_then(|p| usize::try_from(p).ok()).filter(|p| *p < out.len());
        let (path, index) = match parent {
            Some(p) => {
                kids[p] += 1;
                (format!("{}.{}", out[p].path, kids[p] - 1), kids[p] - 1)
            }
            None => {
                roots += 1;
                ((roots - 1).to_string(), roots - 1)
            }
        };
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let b = |i: usize| v["bounds"][i].as_i64().and_then(|n| i32::try_from(n).ok()).unwrap_or(0);
        out.push(UiNode {
            path,
            index,
            text: s("text"),
            resource_id: s("resId"),
            desc: s("desc"),
            class: s("cls"),
            package: s("pkg"),
            bounds: (b(0), b(1), b(2), b(3)),
            clickable: v["clickable"] == json!(true),
            long_clickable: false,
            checkable: false,
            enabled: true,
            checked: false,
            focused: false,
            scrollable: false,
            selected: false,
            password: false,
            focusable: v["focusable"].as_bool(),
        });
        kids.push(0);
    }
    out
}

pub struct View {
    pub nodes: Vec<Value>,
    pub total: usize,
    pub truncated: bool,
}

fn short_id(id: &str) -> &str {
    id.rsplit_once('/').map_or(id, |x| x.1)
}

fn row(n: &UiNode) -> Value {
    let mut v = json!({"path": n.path, "cls": clip_text(n.class.rsplit('.').next().unwrap_or("")), "bounds": n.bounds});
    for (k, t) in [("id", short_id(&n.resource_id)), ("text", if n.password { "" } else { n.text.as_str() }), ("desc", n.desc.as_str())] {
        if !t.is_empty() {
            v[k] = json!(clip_text(t));
        }
    }
    for (k, on) in [("clickable", n.clickable), ("longClickable", n.long_clickable), ("scrollable", n.scrollable), ("checkable", n.checkable), ("checked", n.checked), ("focused", n.focused), ("selected", n.selected), ("disabled", !n.enabled), ("password", n.password)] {
        if on {
            v[k] = json!(true);
        }
    }
    v
}

pub fn view(nodes: &[UiNode], interactive: bool, max_nodes: usize, max_bytes: usize) -> View {
    let keep = |n: &&UiNode| core_adb::ui::meaningful(n) && (!interactive || n.clickable || n.long_clickable || n.scrollable || n.checkable || n.password);
    let wanted: Vec<&UiNode> = nodes.iter().filter(keep).collect();
    let mut out = Vec::new();
    let mut bytes = 0;
    for n in &wanted {
        let v = row(n);
        bytes += v.to_string().len() + 1;
        if out.len() >= max_nodes || bytes > max_bytes {
            break;
        }
        out.push(v);
    }
    View { truncated: out.len() < wanted.len(), total: wanted.len(), nodes: out }
}
