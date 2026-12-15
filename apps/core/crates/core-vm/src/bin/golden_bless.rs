#![allow(dead_code)]

#[path = "../../tests/golden_fns/mod.rs"]
mod golden_fns;

use std::path::PathBuf;

use core_vm::disk::time::civil_from_days;
use golden_fns::bless::{bless, BlessOpts};

fn today() -> String {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    let (y, m, d) = civil_from_days(ms.div_euclid(86_400_000));
    format!("{y:04}-{m:02}-{d:02}")
}

fn value_of(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(module) = value_of(&args, "--module") else {
        eprintln!("usage: golden-bless --module <m> --reason \"<one sentence>\" [--dry] [--dir <golden dir>]");
        std::process::exit(2);
    };
    let root = value_of(&args, "--dir").map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden"), PathBuf::from);
    let opts = BlessOpts { root, module, reason: value_of(&args, "--reason").unwrap_or_default(), dry: args.iter().any(|a| a == "--dry"), date: value_of(&args, "--date").unwrap_or_else(today) };
    match bless(&opts) {
        Ok(r) => {
            for c in &r.changed {
                println!("{} {c}", if opts.dry { "would change" } else { "changed" });
            }
            for c in &r.skipped {
                println!("skipped (no Rust dispatch) {c}");
            }
            println!("{}: {} changed, {} unchanged, {} skipped; hash {} -> {}", opts.module, r.changed.len(), r.unchanged, r.skipped.len(), r.old_hash, r.new_hash);
        }
        Err(e) => {
            eprintln!("golden-bless: {e}");
            std::process::exit(1);
        }
    }
}
