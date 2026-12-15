use super::{b, raw, Case, Seg};

fn numbered(n: usize, width: usize) -> String {
    (0..n).map(|i| format!("{i:04} {}\r\n", "w".repeat(width))).collect()
}

fn zsh_session() -> String {
    "\x1b]633;P;Cwd=/home/jin/work\x07\x1b]633;A\x07jin@mac work % \x1b]633;B\x07\x1b]633;E;ls -la\x07ls -la\r\n\x1b]633;C\x07total 8\r\ndrwxr-xr-x  3 jin  staff   96 Dec  9 10:00 .\r\n\x1b]633;D;0\x07\x1b]633;A\x07jin@mac work % \x1b]633;B\x07".to_string()
}

fn ps_session() -> String {
    "\x1b[?25lPS C:\\work> \x1b[?25h\x1b[93mgit\x1b[0m status\x1b[0m\x1b[90m --short\x1b[0m\x1b[K\x1b[10D\x1b[K\r\nOn branch main\r\n\x1b[?25lPS C:\\work> \x1b[?25h".to_string()
}

fn tsc_error() -> String {
    "\x1b]633;A\x07$ \x1b]633;B\x07\x1b]633;E;npx tsc\x07npx tsc\r\n\x1b]633;C\x07\x1b[96msrc/a.ts\x1b[0m:\x1b[93m4\x1b[0m:\x1b[93m7\x1b[0m - \x1b[91merror\x1b[0m\x1b[90m TS2304: \x1b[0mCannot find name 'x'.\r\n\r\nFound 1 error.\r\n\x1b]633;D;2\x07\x1b]633;A\x07$ \x1b]633;B\x07".to_string()
}

fn osc8_indent() -> String {
    "    \x1b]8;id=a;https://orrery.dev/docs\x1b\\docs link\x1b]8;;\x1b\\ and plain text\r\n        \x1b]8;;file:///tmp/a.ts\x07a.ts\x1b]8;;\x07\r\n".to_string()
}

fn ink_box() -> String {
    let url = "https://example.com/a/very/long/path/that/gets/cut/hard/inside/an/ink/box?x=1&y=2";
    let mut s = String::from("\u{256d}");
    s.push_str(&"\u{2500}".repeat(58));
    s.push_str("\u{256e}\r\n");
    for chunk in url.as_bytes().chunks(56) {
        s.push_str(&format!("\u{2502} {:<56} \u{2502}\r\n", String::from_utf8_lossy(chunk)));
    }
    s.push('\u{2570}');
    s.push_str(&"\u{2500}".repeat(58));
    s.push_str("\u{256f}\r\n");
    s
}

fn big_stream() -> Vec<Seg> {
    let mut data = Vec::new();
    let mut i = 0;
    while data.len() < 66 * 1024 {
        data.extend_from_slice(format!("\x1b]633;A\x07row {i:05} caf\u{e9} \u{1f600} \u{4f60}\u{597d}\r\n").as_bytes());
        i += 1;
    }
    let cut_utf8 = data.iter().position(|x| *x == 0xc3).map_or(100, |p| p + 1);
    let cut_osc = data.windows(4).position(|w| w == b"\x1b]63").map_or(200, |p| p + 4);
    let (first, rest) = data.split_at(cut_utf8);
    let (second, third) = rest.split_at(65_536usize.saturating_sub(cut_utf8).max(cut_osc));
    vec![raw(first.to_vec()), raw(second.to_vec()), raw(third.to_vec())]
}

pub fn cases() -> Vec<Case> {
    vec![
        Case::new("powershell-psreadline", 100, 24, vec![b(&ps_session())]),
        Case::new("zsh-osc633", 80, 24, vec![b(&zsh_session())]).preset("shell").scrollback(3000),
        Case::new("cmd-error-exit2", 80, 24, vec![b(&tsc_error())]),
        Case::new(
            "cd-osc7",
            80,
            24,
            vec![b("\x1b]7;file://mac.local/Users/jin/My%20App\x1b\\\x1b]9;9;\"C:\\work\\api\"\x07jin@mac My App % ")],
        ),
        Case::new(
            "link-win-path",
            100,
            24,
            vec![b("src\\app\\main.ts:12:3 - error TS2304\r\nC:\\work\\api\\index.ts:40\r\n  at C:\\Users\\jin\\a b.ts:5:1\r\n")],
        ),
        Case::new(
            "link-rel-path",
            100,
            24,
            vec![b("./apps/web/src/a.vue:34\r\n  apps/core/crates/term-core/src/model.rs:120:9\r\nsee ../docs/README.md\r\n")],
        ),
        Case::new("link-url-hardwrap-ink-box", 60, 24, vec![b(&ink_box())]).preset("claude"),
        Case::new("link-osc8-indent", 80, 24, vec![b(&osc8_indent())]),
        Case::new(
            "resize-shrink-120-60",
            120,
            24,
            vec![b(&format!("{}\r\n{}\r\nshort\r\n", "a".repeat(110), "b".repeat(115))), Seg::Resize(60, 24), b("after resize\r\n")],
        ),
        Case::new("resize-grow-rows", 80, 10, vec![b(&numbered(25, 30)), Seg::Resize(80, 24), b("grown\r\n")]),
        Case::new(
            "resize-alt-screen",
            100,
            30,
            vec![
                b("\x1b[?1049h\x1b[2J\x1b[H\x1b[7m status \x1b[0m\r\nline in alt\r\n"),
                Seg::Resize(80, 20),
                b("\x1b[10;1Hafter resize\r\n"),
            ],
        ),
        Case::new(
            "stream-replay-esc-c",
            80,
            24,
            vec![b(&numbered(30, 20)), b("\x1bc"), b("\x1b[1mreplayed\x1b[0m\r\n"), b(&numbered(3, 5))],
        ),
        Case::new("stream-chunk-64k-utf8-osc", 80, 24, big_stream()).scrollback(500),
        Case::new("scrollback-cut", 80, 24, vec![b(&numbered(5000, 10))]).scrollback(1000),
    ]
}
