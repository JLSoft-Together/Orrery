use super::error_log::stack_lines;
use super::flash::flash_folds;
use super::setup::{chip_hidden, chip_visible};
use super::tour::tour_done;

#[test]
fn stack_drops_the_message_line_and_caps_length() {
    let raw = "Error: boom happened\n    at a (x.js:1)\n\n    at b (y.js:2)";
    assert_eq!(stack_lines(raw, "boom happened"), vec!["at a (x.js:1)", "at b (y.js:2)"]);
    assert_eq!(stack_lines(raw, ""), vec!["Error: boom happened", "at a (x.js:1)", "at b (y.js:2)"]);
    let long = format!("at {}", "z".repeat(400));
    let out = stack_lines(&long, "other");
    assert_eq!(out[0].chars().count(), 301);
    assert!(out[0].ends_with('…'));
    let many: Vec<String> = (0..20).map(|i| format!("at f{i}")).collect();
    assert_eq!(stack_lines(&many.join("\n"), "x").len(), 15);
}

#[test]
fn flash_opens_the_fold_that_holds_the_row() {
    assert!(flash_folds("phone").notify_more);
    assert!(flash_folds("office").general_more);
    assert!(flash_folds("remoteRelay").remote_more);
    assert!(flash_folds("budget").reminders_more);
    assert_eq!(flash_folds("sound"), Default::default());
}

#[test]
fn setup_chip_and_tour_flags() {
    assert!(chip_hidden(Some("1"), None));
    assert!(chip_hidden(None, Some("1")));
    assert!(!chip_hidden(Some("0"), None));
    assert!(chip_visible(&["hooks".into()], false));
    assert!(!chip_visible(&["hooks".into()], true));
    assert!(!chip_visible(&[], false));
    assert!(tour_done(Some("1")));
    assert!(!tour_done(None));
}
