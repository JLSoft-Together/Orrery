use std::cmp::Ordering;

use core_vm::collate::{Collator, DEFAULT, NAME};
use serde_json::Value;

fn sign(o: Ordering) -> char {
    match o {
        Ordering::Less => '-',
        Ordering::Equal => '0',
        Ordering::Greater => '+',
    }
}

fn mismatches(c: Collator, words: &[String], want: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut k = want.chars();
    for i in 0..words.len() {
        for j in i + 1..words.len() {
            let w = k.next().unwrap();
            let got = sign(c.compare(&words[i], &words[j]));
            if got != w {
                out.push(format!("{:?} vs {:?}: want {w} got {got}", words[i], words[j]));
            }
        }
    }
    out
}

#[test]
fn collation_matches_icu_locale_compare() {
    let doc: Value = serde_json::from_str(include_str!("collate.json")).unwrap();
    let words: Vec<String> = serde_json::from_value(doc["words"].clone()).unwrap();
    let name = mismatches(NAME, &words, doc["name"].as_str().unwrap());
    let variant = mismatches(DEFAULT, &words, doc["variant"].as_str().unwrap());
    assert!(name.is_empty() && variant.is_empty(), "name:\n{}\nvariant:\n{}", name.join("\n"), variant.join("\n"));
}
