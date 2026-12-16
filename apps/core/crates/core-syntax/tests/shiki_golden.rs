use core_syntax::{highlight, Scope};
use std::fs;
use std::path::PathBuf;

const FLOORS: &[(&str, f64, f64)] = &[
    ("bash", 0.66, 0.63),
    ("bat", 0.55, 0.66),
    ("c", 0.65, 0.65),
    ("cpp", 0.73, 0.75),
    ("csharp", 0.50, 0.55),
    ("css", 0.21, 0.20),
    ("dart", 0.55, 0.61),
    ("diff", 0.34, 0.00),
    ("go", 0.69, 0.56),
    ("html", 0.30, 0.32),
    ("ini", 0.41, 0.29),
    ("java", 0.61, 0.57),
    ("javascript", 0.72, 0.77),
    ("json", 0.33, 0.35),
    ("kotlin", 0.77, 0.70),
    ("less", 0.14, 0.16),
    ("lua", 0.79, 0.92),
    ("make", 0.25, 0.17),
    ("markdown", 0.49, 0.10),
    ("php", 0.58, 0.56),
    ("powershell", 0.82, 0.78),
    ("python", 0.69, 0.71),
    ("ruby", 0.72, 0.73),
    ("rust", 0.49, 0.53),
    ("scss", 0.28, 0.28),
    ("sql", 0.64, 0.80),
    ("swift", 0.57, 0.60),
    ("toml", 0.39, 0.98),
    ("tsx", 0.50, 0.52),
    ("typescript", 0.60, 0.63),
    ("xml", 0.31, 0.35),
    ("yaml", 0.47, 0.48),
];

fn norm(s: Option<Scope>) -> Option<Scope> {
    match s {
        Some(Scope::Var) | None => None,
        other => other,
    }
}

fn shiki_scope(name: &str) -> Option<Scope> {
    Some(match name {
        "keyword" => Scope::Keyword,
        "string" => Scope::String,
        "number" => Scope::Number,
        "comment" => Scope::Comment,
        "type" => Scope::Type,
        "func" => Scope::Func,
        "punct" => Scope::Punct,
        _ => return None,
    })
}

struct Score {
    ok: usize,
    total: usize,
    rec_ok: usize,
    rec_total: usize,
}

fn ratio(lang: &str, src: &str, spans: &[serde_json::Value]) -> Score {
    let mut want: Vec<Option<Scope>> = vec![None; src.len()];
    for s in spans {
        let a = s[0].as_u64().unwrap() as usize;
        let b = s[1].as_u64().unwrap() as usize;
        let sc = shiki_scope(s[2].as_str().unwrap());
        for w in &mut want[a..b] {
            *w = sc;
        }
    }
    let mut got: Vec<Option<Scope>> = vec![None; src.len()];
    for s in highlight(lang, src, 0..src.len()) {
        for g in &mut got[s.start..s.end] {
            *g = Some(s.scope);
        }
    }
    let (mut ok, mut total, mut rec_ok, mut rec_total) = (0, 0, 0, 0);
    let mut conf = std::collections::BTreeMap::new();
    for (i, b) in src.bytes().enumerate() {
        if b.is_ascii_whitespace() {
            continue;
        }
        total += 1;
        let same = norm(want[i]) == norm(got[i]);
        if same {
            ok += 1;
        }
        if matches!(want[i], Some(Scope::Keyword | Scope::String | Scope::Number | Scope::Comment | Scope::Func)) {
            rec_total += 1;
            if same {
                rec_ok += 1;
            }
        } else if std::env::var("CONF").is_ok() {
            *conf.entry(format!("got={:?} want={:?}", norm(got[i]), norm(want[i]))).or_insert(0) += 1;
        }
    }
    if !conf.is_empty() {
        println!("CONF {lang} {conf:?}");
    }
    Score { ok, total, rec_ok, rec_total }
}

#[test]
fn match_ratio_against_shiki() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut files: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    let mut low = Vec::new();
    for f in files {
        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&f).unwrap()).unwrap();
        let lang = v["lang"].as_str().unwrap();
        let src = v["src"].as_str().unwrap();
        let sc = ratio(lang, src, v["spans"].as_array().unwrap());
        let strict = sc.ok as f64 / sc.total as f64;
        let recall = sc.rec_ok as f64 / sc.rec_total.max(1) as f64;
        println!("RATIO {lang} strict={strict:.3} ({}/{}) recall={recall:.3} ({}/{})", sc.ok, sc.total, sc.rec_ok, sc.rec_total);
        let floor = FLOORS.iter().find(|(l, _, _)| *l == lang);
        match floor {
            Some((_, fs, fr)) => {
                if strict < *fs || recall < *fr {
                    low.push(lang.to_string());
                }
            }
            None => low.push(format!("{lang} (no floor)")),
        }
    }
    assert!(low.is_empty(), "{low:?}");
}
