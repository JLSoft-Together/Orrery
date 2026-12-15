use core_vm::search::fuzzy::{fuzzy_filter, fuzzy_score, parse_quick_open, FilterOpts};
use core_vm::search::next::{cycle_next_scope, in_next_scope, NextGroup, NextScope, NEXT_GROUP_ORDER};
use core_vm::search::palette::{match_text, searchable, Searchable};

#[test]
fn score_is_deterministic_and_prefers_name_prefix() {
    let a = fuzzy_score("app", "src/app.ts").unwrap();
    let b = fuzzy_score("app", "src/zapp.ts").unwrap();
    assert!(a.score > b.score);
    assert_eq!(fuzzy_score("app", "src/app.ts"), Some(a));
}

#[test]
fn filter_handles_default_limit_and_empty_input() {
    let items: Vec<String> = (0..300).map(|i| format!("f{i}.ts")).collect();
    assert_eq!(fuzzy_filter(&items, "", &FilterOpts::default()).len(), 200);
    assert_eq!(fuzzy_filter(&items, "ts", &FilterOpts::default()).len(), 200);
    assert!(fuzzy_filter(&[], "x", &FilterOpts::default()).is_empty());
}

#[test]
fn quick_open_huge_line_stays_finite_or_clamped() {
    let q = parse_quick_open("a.ts:99999999999999999999999");
    assert_eq!(q.query, "a.ts");
    assert!(q.line.unwrap() >= 1.0);
}

#[test]
fn scopes_cycle_and_prompts_is_outside_the_ring() {
    assert_eq!(cycle_next_scope(NextScope::Projects, 1), NextScope::All);
    assert_eq!(cycle_next_scope(NextScope::All, -1), NextScope::Projects);
    assert_eq!(cycle_next_scope(NextScope::Prompts, 1), NextScope::All);
    assert!(in_next_scope(NextGroup::Favorites, NextScope::Projects));
    assert!(!in_next_scope(NextGroup::Prompts, NextScope::Commands));
    assert_eq!(NEXT_GROUP_ORDER.len(), 14);
}

#[test]
fn match_text_keeps_input_order_for_equal_scores() {
    let items: Vec<Searchable> = ["Beta x", "Alpha x", "Gamma x"].iter().map(|l| searchable(l, &[])).collect();
    let labels: Vec<&str> = match_text(&items, "x").iter().map(|i| i.label.as_str()).collect();
    assert_eq!(labels, vec!["Beta x", "Alpha x", "Gamma x"]);
}
