use super::*;
use serde_json::json;

#[test]
fn json_checklist_gets_ids_and_drops_bad_rows() {
    let text = r#"{"version":1,"items":[
        {"screen":"Home","step":"Open app","expect":"No crash"},
        {"screen":"Home","step":"Tap start","expect":"Game starts","tag":"ads"},
        {"id":"x","screen":"Shop","step":"Buy","tag":"weird"},
        {"id":"x","screen":"Shop","step":"Restore"},
        {"screen":"","step":"no screen"}
    ]}"#;
    let items = parse_json(text).unwrap();
    assert_eq!(items.len(), 4);
    assert_eq!(items[0]["id"], "home-1");
    assert_eq!(items[1]["id"], "home-2");
    assert_eq!(items[1]["tag"], "ads");
    assert_eq!(items[2]["tag"], Value::Null);
    assert_eq!(items[3]["id"], "x-2");
    assert!(parse_json("not json").is_none());
    assert_eq!(parse_json(r#"[{"screen":"A","step":"b"}]"#).unwrap().len(), 1);
}

#[test]
fn markdown_checklist_reads_screens_steps_and_tags() {
    let md = "# QA\n- orphan => skipped\n## Màn chính\n- [ ] Mở app => Không crash\n- [ads] Tắt mạng -> Không treo\n### Cửa hàng\n* [IAP] Mua premium => Hết ads\n- Chỉ bước\n";
    let items = parse_md(md);
    assert_eq!(items.len(), 4);
    assert_eq!((items[0]["screen"].as_str(), items[0]["step"].as_str(), items[0]["expect"].as_str()), (Some("Màn chính"), Some("Mở app"), Some("Không crash")));
    assert_eq!(items[1]["tag"], "ads");
    assert_eq!(items[1]["expect"], "Không treo");
    assert_eq!(items[2]["tag"], "iap");
    assert_eq!(items[2]["id"], "c-a-h-ng-1");
    assert_eq!(items[3]["expect"], "");
}

#[test]
fn template_has_ads_and_iap_samples_in_both_languages() {
    for vi in [true, false] {
        let t = template(vi);
        assert_eq!(t.len(), 6);
        assert_eq!(t.iter().filter(|i| i["tag"] == "ads").count(), 3);
        assert_eq!(t.iter().filter(|i| i["tag"] == "iap").count(), 2);
        assert_eq!(parse_json(&template_file(vi)).unwrap(), t);
    }
    assert!(template(true)[1]["expect"].as_str().unwrap().contains("max 5s"));
}

#[test]
fn fail_line_and_stamp() {
    assert_eq!(fail_line("Home", "Open app", "crash\non start"), "QA fail: Home / Open app: crash on start");
    assert_eq!(fail_line("Home", "Open", ""), "QA fail: Home / Open");
    assert!(fail_line("S", "T", &"n".repeat(500)).chars().count() <= LINE_MAX);
    assert!(is_stamp("20261215-143000"));
    assert!(!is_stamp("20261215_143000"));
    assert!(!is_stamp("../../etc/pass"));
}

#[test]
fn report_counts_fails_and_escapes_cells() {
    let items = vec![json!({"id": "a", "screen": "Home", "step": "Open", "expect": "ok"}), json!({"id": "b", "screen": "Shop", "step": "Buy | pay", "expect": "done"}), json!({"id": "c", "screen": "Shop", "step": "Restore", "expect": ""})];
    let results = json!({"a": {"mark": "pass"}, "b": {"mark": "fail", "note": "spinner", "shot": "/p/.jin/qa/runs/x/b.png"}});
    let (md, fails, done) = report_md("1.4.3 (43)", "2026-12-15 14:30", &items, &results);
    assert_eq!((fails, done), (1, 2));
    assert!(md.contains("- Result: 1 fail, 2/3 checked"));
    assert!(md.contains("| Shop | Buy / pay | done | FAIL | spinner | [shot](b.png) |"));
    assert!(md.contains("| Shop | Restore |  | - |  |  |"));
}
