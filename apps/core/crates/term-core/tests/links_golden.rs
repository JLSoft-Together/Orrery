use std::rc::Rc;

use serde_json::{json, Value};
use term_core::copy::{in_links, join_wrapped_links};
use term_core::links::{
    breaks_inside_url, file_url_to_path, find_links, is_loopback_url, join_path, osc_link_uri, resolve_target, LinkTarget, RowInfo, Rows,
};

fn golden() -> Value {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/links/golden.json")).unwrap();
    serde_json::from_str(&raw).unwrap()
}

fn target_json(t: &LinkTarget) -> Value {
    match t {
        LinkTarget::Url { url } => json!({"kind": "url", "url": url}),
        LinkTarget::File { path, line, col } => {
            json!({"kind": "file", "path": path, "line": line, "col": col})
        }
    }
}

fn norm(mut v: Value) -> Value {
    if v["kind"] == "file" {
        for k in ["line", "col"] {
            if v.get(k).is_none() {
                v[k] = Value::Null;
            }
        }
    }
    v
}

fn target_of(v: &Value) -> LinkTarget {
    if v["kind"] == "url" {
        return LinkTarget::Url { url: v["url"].as_str().unwrap().into() };
    }
    LinkTarget::File { path: v["path"].as_str().unwrap().into(), line: v["line"].as_u64(), col: v["col"].as_u64() }
}

#[test]
fn find_links_matches_typescript() {
    for case in golden()["finds"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let got: Vec<Value> = find_links(text)
            .iter()
            .map(|l| json!({"start": l.start, "end": l.end, "text": l.text, "target": target_json(&l.target)}))
            .collect();
        let want: Vec<Value> = case["expect"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                let mut e = e.clone();
                e["target"] = norm(e["target"].clone());
                e
            })
            .collect();
        assert_eq!(got, want, "text: {text:?}");
    }
}

#[test]
fn join_wrapped_links_matches_typescript() {
    for case in golden()["joins"].as_array().unwrap() {
        let uris: Vec<String> = case["uris"].as_array().unwrap().iter().map(|u| u.as_str().unwrap().to_string()).collect();
        let test = in_links(&uris);
        let mut f = |a: &str, b: &str, i: usize| test(a, b, i);
        let got = join_wrapped_links(case["sel"].as_str().unwrap(), &mut f);
        assert_eq!(got, case["expect"].as_str().unwrap(), "sel: {:?}", case["sel"]);
    }
}

#[test]
fn join_predicate_sees_break_index() {
    let mut seen = Vec::new();
    let mut f = |_: &str, _: &str, i: usize| {
        seen.push(i);
        i == 1
    };
    assert_eq!(join_wrapped_links("a\nb\r\nc", &mut f), "a\nbc");
    assert_eq!(seen, vec![0, 1]);
}

#[test]
fn breaks_inside_url_matches_typescript() {
    let g = golden();
    let screens: Vec<Vec<Rc<RowInfo>>> = g["screens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            s.as_array()
                .unwrap()
                .iter()
                .map(|r| {
                    Rc::new(RowInfo {
                        text: r["text"].as_str().unwrap().into(),
                        end: r["end"].as_i64().unwrap(),
                        wrapped: r["wrapped"].as_bool().unwrap(),
                    })
                })
                .collect()
        })
        .collect();
    for case in g["breaks"].as_array().unwrap() {
        let rows = &screens[case["screen"].as_u64().unwrap() as usize];
        let f = |y: i64| usize::try_from(y).ok().and_then(|i| rows.get(i).cloned());
        let rows: Rows = &f;
        let got = breaks_inside_url(rows, case["y"].as_i64().unwrap(), case["cols"].as_i64().unwrap());
        assert_eq!(got, case["expect"].as_bool().unwrap(), "case {case}");
    }
}

#[test]
fn path_helpers_match_typescript() {
    let g = golden();
    for c in g["joinPaths"].as_array().unwrap() {
        assert_eq!(join_path(c["cwd"].as_str().unwrap(), c["rel"].as_str().unwrap()), c["expect"].as_str().unwrap(), "{c}");
    }
    for c in g["resolves"].as_array().unwrap() {
        let found = find_links(c["text"].as_str().unwrap());
        let got = resolve_target(&found[0].target, c["cwd"].as_str()).map(|t| target_json(&t));
        let want = (!c["expect"].is_null()).then(|| norm(c["expect"].clone()));
        assert_eq!(got, want, "{c}");
        if let Some(w) = &want {
            assert_eq!(target_of(w), resolve_target(&found[0].target, c["cwd"].as_str()).unwrap());
        }
    }
    for c in g["fileUrls"].as_array().unwrap() {
        assert_eq!(file_url_to_path(c["url"].as_str().unwrap()).as_deref(), c["expect"].as_str(), "{c}");
    }
    for c in g["loopbacks"].as_array().unwrap() {
        assert_eq!(is_loopback_url(c["url"].as_str().unwrap()), c["expect"].as_bool().unwrap(), "{c}");
    }
    for c in g["oscUris"].as_array().unwrap() {
        assert_eq!(osc_link_uri(c["data"].as_str().unwrap()), c["expect"].as_str(), "{c}");
    }
}
