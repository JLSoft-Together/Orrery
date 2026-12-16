use core_vm::chart::{ChartSpec, Kind, Pad, layout, sparkline};
use core_vm::markdown;
use core_vm::qr;
use serde_json::{Value, json};
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("kit_golden")
}

fn check(name: &str, actual: &Value) {
    let path = dir().join(name);
    let text = serde_json::to_string_pretty(actual).unwrap() + "\n";
    if std::env::var("KIT_GOLDEN_BLESS").is_ok() {
        std::fs::write(&path, &text).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {name}, run with KIT_GOLDEN_BLESS=1"));
    assert_eq!(want, text, "{name} differs, bless only after review");
}

#[test]
fn qr_matches_qrcode_npm_on_20_strings() {
    let cases: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(dir().join("qr.json")).unwrap()).unwrap();
    assert_eq!(cases.len(), 20);
    let mut bad = Vec::new();
    for c in cases {
        let text = c["text"].as_str().unwrap();
        let m = qr::matrix(text).unwrap_or_else(|| panic!("no matrix for {text:?}"));
        assert_eq!(m.width as u64, c["width"].as_u64().unwrap(), "width of {text:?}");
        assert_eq!(m.version() as u64, c["version"].as_u64().unwrap(), "version of {text:?}");
        let want: Vec<String> = c["rows"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect();
        if m.rows_hex() != want {
            bad.push(text.to_string());
        }
    }
    assert!(bad.is_empty(), "modules differ for {bad:?}");
}

fn spec(kind: Kind, stacked: bool) -> ChartSpec {
    ChartSpec {
        width: 320.0,
        height: 160.0,
        pad: Pad { left: 36.0, right: 8.0, top: 8.0, bottom: 22.0 },
        kind,
        stacked,
        y_ticks: 5,
        max_x_labels: 5,
        categories: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(String::from).to_vec(),
        series: vec![vec![3.0, 8.0, 5.5, 12.0, 0.0, 7.0, 9.0], vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]],
    }
}

#[test]
fn chart_geometry_golden() {
    let out = json!({
        "line": layout(&spec(Kind::Line, false)),
        "area_stacked": layout(&spec(Kind::Area, true)),
        "bar_grouped": layout(&spec(Kind::Bar, false)),
        "bar_stacked": layout(&spec(Kind::Bar, true)),
        "spark": sparkline(&[4.0, 9.0, 2.0, 7.0, 7.0, 1.0], 80.0, 16.0),
    });
    check("chart.json", &out);
}

#[test]
fn markdown_layout_golden() {
    let src = "# Orrery\n\nPlain **bold** and *soft* with `code` and [link](https://orrery.dev/x).\n\n## List\n\n1. first\n2. **second** item\n\n- a\n- b\n\n> quoted words\n\n---\n\n```rust\nlet x = 1;\n\nlet y = 2;\n```\n\n| name | value |\n|---|---|\n| alpha | 1 |\n| beta gamma | [x](javascript:alert) |\n";
    check("markdown.json", &serde_json::to_value(markdown::layout(src)).unwrap());
}
