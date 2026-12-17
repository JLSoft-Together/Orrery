use term_core::menu::{holds_only, read_screen, scan_screen, Screen, ScreenAsk};
use term_core::{ModelConfig, TermModel};

const RULE: &str = "────────────────────────────────────────";
const STATUS: &str = "  ⏵⏵ accept edits on (shift+tab to cycle)";

fn show(cols: u16, bytes: &str) -> Screen {
    let mut model = TermModel::new(ModelConfig::new(cols, 24));
    model.feed(bytes.as_bytes());
    read_screen(&model)
}

fn claude(above: &str, prompt: &str) -> Screen {
    show(
        40,
        &format!("{above}\r\n{RULE}\r\n{prompt}\r\n{RULE}\r\n{STATUS}"),
    )
}

fn ask(screen: &Screen) -> ScreenAsk {
    scan_screen(screen).0
}

fn fixture(bytes: &[u8]) -> ScreenAsk {
    let mut model = TermModel::new(ModelConfig::new(80, 24));
    model.feed(bytes);
    ask(&read_screen(&model))
}

#[test]
fn recorded_screens_are_clear_only_at_the_idle_prompt() {
    assert_eq!(
        fixture(include_bytes!("fixtures/bytes/claude-idle.bin")),
        ScreenAsk::Clear
    );
    for other in [
        &include_bytes!("fixtures/bytes/claude-running.bin")[..],
        &include_bytes!("fixtures/bytes/claude-menu-permission.bin")[..],
        &include_bytes!("fixtures/bytes/claude-ask-multi.bin")[..],
        &include_bytes!("fixtures/bytes/codex-approval.bin")[..],
    ] {
        let got = fixture(other);
        assert!(
            matches!(got, ScreenAsk::Menu | ScreenAsk::Unsure),
            "{got:?}"
        );
    }
}

#[test]
fn a_dim_placeholder_is_empty_and_typed_text_is_a_draft() {
    let hint = "❯\u{a0}\x1b[7mT\x1b[27m\x1b[2mry \"fix lint\"\x1b[22m";
    assert_eq!(ask(&claude("Which file?", hint)), ScreenAsk::Clear);
    assert_eq!(
        ask(&claude("Which file?", "❯ \x1b[7m \x1b[27m")),
        ScreenAsk::Clear
    );
    for draft in [
        "❯ fix it\x1b[7m \x1b[27m",
        "❯ x",
        "❯ \x1b[7mx\x1b[27m",
        "❯ [y/n]",
        "❯ \r\n  second line",
    ] {
        assert_eq!(
            ask(&claude("Which file?", draft)),
            ScreenAsk::Draft,
            "{draft:?}"
        );
    }
}

#[test]
fn the_codex_prompt_needs_the_cursor_inside_it() {
    let codex = |prompt: &str, at: &str| {
        show(
            60,
            &format!("Done.\r\n\r\n› {prompt}\r\n\r\n  \x1b[2m? for shortcuts\x1b[22m\x1b[{at}H"),
        )
    };
    let hint = "\x1b[2mAsk Codex to do anything\x1b[22m";
    assert_eq!(ask(&codex(hint, "3;3")), ScreenAsk::Clear);
    assert_eq!(ask(&codex(hint, "9;1")), ScreenAsk::Unsure);
    assert_eq!(ask(&codex("half a thought", "3;17")), ScreenAsk::Draft);
    assert!(holds_only(&codex("yes please", "3;13"), "yes please"));
}

#[test]
fn typed_text_that_looks_like_a_menu_is_still_the_typed_text() {
    let above = "● Which port?\r\n  1. Keep 3000\r\n  2. Move to 4000";
    for text in [
        "2. Move to 4000",
        "3. Use a random port",
        "[y/n] is fine",
        "Esc to cancel",
        "press enter to confirm",
    ] {
        let s = claude(above, &format!("❯ {text}\x1b[7m \x1b[27m"));
        assert!(holds_only(&s, text), "{text}");
        assert_eq!(ask(&s), ScreenAsk::Draft, "{text}");
        assert!(!holds_only(&s, "something else"));
    }
}

#[test]
fn typed_text_is_recognised_after_the_box_wrapped_it() {
    let text = "3. Use a random port and tell me which one you picked please";
    let s = claude(
        "Which port?",
        "❯ 3. Use a random port and tell me which\r\n  one you picked please",
    );
    assert!(holds_only(&s, text));
    let hard = claude("Which port?", "❯ aaaaaaaaaaaaaaaaaaaa\r\n  aaaaa bbb");
    assert!(holds_only(&hard, "aaaaaaaaaaaaaaaaaaaaaaaaa bbb"));
    assert!(!holds_only(&hard, "aaaaaaaaaaaaaaaaaaaa"));
}

#[test]
fn a_real_menu_blocks_enter_even_when_the_typed_text_is_on_screen() {
    let text = "2. Move to 4000";
    let menu = "Do you want to proceed?\r\n❯ 1. Yes\r\n  2. No\r\n\r\nEsc to cancel";
    for s in [
        show(60, menu),
        show(60, &format!("> {text}\r\n\r\n{menu}")),
        show(
            60,
            "Which port?\r\n  1. Keep 3000\r\n❯ 2. Move to 4000\r\n\r\nEnter to select",
        ),
        show(
            60,
            "Which port?\r\n\r\n  1. Keep 3000\r\n\r\n› 2. Move to 4000\x1b[5;3H",
        ),
        claude("Keep it? Enter to confirm", &format!("❯ {text}")),
        claude("Port?", "❯ 1. Keep 3000\r\n  2. Move to 4000"),
        claude("Port?", &format!("❯ {text} now")),
        claude("Port?", "❯ "),
    ] {
        assert!(!holds_only(&s, text), "{:?}", s.lines);
    }
    assert_eq!(ask(&show(60, menu)), ScreenAsk::Menu);
}
