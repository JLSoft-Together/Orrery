use super::{b, Case};

fn sgr_text(code: &str, text: &str) -> String {
    format!("\x1b[{code}m{text}\x1b[0m")
}

fn colors_256() -> String {
    let mut s = String::new();
    for i in 0..256 {
        s.push_str(&format!("\x1b[48;5;{i}m  \x1b[0m"));
        if i % 16 == 15 {
            s.push_str("\r\n");
        }
    }
    s
}

fn truecolor() -> String {
    let mut s = String::new();
    for row in 0..4 {
        for i in 0..64 {
            let r = i * 4;
            let g = 255 - i * 4;
            let bl = row * 60;
            s.push_str(&format!("\x1b[48;2;{r};{g};{bl}m\x1b[38;2;{bl};{r};{g}mx\x1b[0m"));
        }
        s.push_str("\r\n");
    }
    s
}

fn full_screen(lines: &[&str], rows: usize) -> String {
    let mut s = String::from("\x1b[?1049h\x1b[2J\x1b[H");
    for (i, l) in lines.iter().enumerate().take(rows) {
        s.push_str(&format!("\x1b[{};1H{l}", i + 1));
    }
    s
}

pub fn cases() -> Vec<Case> {
    let ls = format!(
        "$ ls --color\r\n{}  {}  {}  {}  notes.txt\r\n{}  {}  {}\r\n$ ",
        sgr_text("01;34", "apps"),
        sgr_text("01;34", "docs"),
        sgr_text("01;32", "run.sh"),
        sgr_text("01;31", "backup.tar.gz"),
        sgr_text("01;36", "link -> apps"),
        sgr_text("30;42", "tmpdir"),
        sgr_text("34;42", "sticky"),
    );
    let styles = format!(
        "{}\r\n{}\r\n{}\r\n{}\r\n{}\r\n{}\r\n{}\r\n{}\r\n{}\r\n",
        sgr_text("1", "bold"),
        sgr_text("3", "italic"),
        sgr_text("4", "underline"),
        sgr_text("9", "strike"),
        sgr_text("7", "inverse"),
        sgr_text("2", "dim"),
        sgr_text("1;3;4;9;31;47", "all combined"),
        sgr_text("21", "double underline"),
        sgr_text("4:3;58;2;255;0;0", "undercurl red"),
    );
    let vim = full_screen(
        &[
            "fn main() {",
            "    println!(\"hi\");",
            "}",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
            "~",
        ],
        22,
    ) + "\x1b[23;1H\x1b[7m main.rs [+]                                         3,1  All \x1b[0m\x1b[24;1H-- INSERT --\x1b[2;5H";
    let htop = full_screen(&[], 0)
        + "\x1b[1;1H\x1b[36m  1  \x1b[32m[|||||||||||         34.0%]\x1b[0m\x1b[2;1H\x1b[36m  2  \x1b[32m[||||               12.5%]\x1b[0m\x1b[3;1H\x1b[36m Mem \x1b[32m[|||||||\x1b[34m|||\x1b[33m||     3.1G/16G]\x1b[0m\x1b[5;1H\x1b[30;42m  PID USER      PRI  NI  VIRT   RES  S CPU% MEM%   TIME+  Command    \x1b[0m\x1b[6;1H 1234 jin        20   0 1.2G  300M  S  3.0  1.9  0:10.2  node\x1b[7;1H\x1b[30;46m 1301 jin        20   0 800M  120M  R 12.0  0.7  0:02.1  orrery-core\x1b[0m\x1b[24;1H\x1b[30;46mF1\x1b[0mHelp \x1b[30;46mF2\x1b[0mSetup \x1b[30;46mF10\x1b[0mQuit";
    let claude_idle = "\x1b[2m\u{256d}\u{2500} Claude Code \u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{256e}\x1b[0m\r\n\x1b[2m\u{2502}\x1b[0m > \x1b[7m \x1b[0m                                \x1b[2m\u{2502}\x1b[0m\r\n\x1b[2m\u{2570}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{256f}\x1b[0m\r\n  ? for shortcuts";
    let mut running = String::from("\x1b[38;5;174m\u{273b} Thinking\u{2026}\x1b[0m (1s \u{00b7} esc to interrupt)");
    for sec in 2..6 {
        running.push_str(&format!("\x1b[2K\r\x1b[38;5;174m\u{273b} Thinking\u{2026}\x1b[0m ({sec}s \u{00b7} esc to interrupt)"));
    }
    running.push_str("\r\n\x1b[1A\x1b[2K\r\x1b[32m\u{25cf}\x1b[0m Read(src/main.ts)\r\n  \u{23bf} Read 120 lines\r\n");
    let menu_perm = "\x1b[1mBash command\x1b[0m\r\n\r\n  git status\r\n  Show working tree status\r\n\r\nDo you want to proceed?\r\n\x1b[36m\u{276f} 1. Yes\x1b[0m\r\n  2. Yes, and don't ask again for git commands\r\n  3. No, and tell Claude what to do differently (esc)\r\n";
    let ask_multi = "\x1b[1mWhich features?\x1b[0m\r\n\r\n\x1b[36m\u{276f} [x] Telegram bot\x1b[0m\r\n  [ ] Phone app\r\n  [x] Disk manager\r\n  [ ] Run pane\r\n\r\n  Space to select \u{00b7} Enter to confirm \u{00b7} Esc to cancel\r\n";
    let codex = "\x1b[1mAllow Codex to run this command?\x1b[0m\r\n\r\n  $ cargo test -p term-core\r\n\r\n  \x1b[32m[y]\x1b[0m yes   \x1b[31m[n]\x1b[0m no   \x1b[33m[a]\x1b[0m always for session\r\n";
    let fullscreen = full_screen(&["\x1b[7m Orrery fullscreen \x1b[0m", "", "  click here", "  or scroll"], 4)
        + "\x1b[?1000h\x1b[?1006h\x1b[?2004h\x1b[?25l\x1b[3;3H\x1b[?1000l";
    let cjk = format!("你好世界 こんにちは 한국어\r\n{}\x1b[1;80H世\r\n{}世界\r\n", "a".repeat(79), "b".repeat(78));
    vec![
        Case::new("ls-color", 80, 24, vec![b(&ls)]),
        Case::new("color-256", 80, 24, vec![b(&colors_256())]),
        Case::new("truecolor", 80, 24, vec![b(&truecolor())]),
        Case::new("sgr-styles", 80, 24, vec![b(&styles)]),
        Case::new("wide-cjk", 80, 24, vec![b(&cjk)]),
        Case::new("emoji-zwj", 80, 24, vec![b("\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{200d}\u{1f466} \u{1f3f3}\u{fe0f}\u{200d}\u{1f308} \u{1f44d}\u{1f3fd} \u{2764}\u{fe0f}\r\nok\r\n")]),
        Case::new("vi-nfc", 80, 24, vec![b("Ti\u{1ebf}ng Vi\u{1ec7}t: Nguy\u{1ec5}n V\u{0103}n \u{00c1} \u{01a1}\r\n")]),
        Case::new("vi-nfd", 80, 24, vec![b("Tie\u{0302}\u{0301}ng Vie\u{0323}\u{0302}t: Nguye\u{0302}\u{0303}n Va\u{0306}n A\u{0301} o\u{031b}\r\n")]),
        Case::new("vim-alt-screen", 80, 24, vec![b(&vim)]),
        Case::new("htop", 80, 24, vec![b(&htop)]),
        Case::new("claude-idle", 80, 24, vec![b(claude_idle)]).preset("claude"),
        Case::new("claude-running", 80, 24, vec![b(&running)]).preset("claude"),
        Case::new("claude-menu-permission", 80, 24, vec![b(menu_perm)]).preset("claude"),
        Case::new("claude-ask-multi", 80, 24, vec![b(ask_multi)]).preset("claude"),
        Case::new("codex-approval", 80, 24, vec![b(codex)]).preset("codex"),
        Case::new("tui-fullscreen-mouse", 80, 24, vec![b(&fullscreen)]).preset("claude"),
    ]
}
