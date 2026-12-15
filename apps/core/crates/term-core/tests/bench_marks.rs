use std::time::Instant;

use term_core::marks::{output_prompt, PromptFacts, ShellMarks};
use term_core::{ModelConfig, Platform, TermModel};

fn session(n: usize) -> Vec<u8> {
    let mut s = String::new();
    for i in 0..n {
        s.push_str(&format!(
            "\x1b]633;A\x07$ \x1b]633;B\x07\x1b]633;E;cmd {i};n\x07cmd {i}\r\n\x1b]633;C\x07line a {i}\r\nline b {i}\r\nline c {i}\r\n\x1b]633;D;{}\x07",
            i % 2
        ));
    }
    s.into_bytes()
}

#[test]
#[ignore]
fn marks_overhead_on_the_byte_path() {
    let bytes = session(2000);
    let model = || TermModel::new(ModelConfig { cols: 120, rows: 40, scrollback: 3000, platform: Platform::Windows });
    let t = Instant::now();
    let mut plain = model();
    for chunk in bytes.chunks(4096) {
        plain.feed(chunk);
    }
    let base = t.elapsed();
    let t = Instant::now();
    let mut m = model();
    let mut marks = ShellMarks::new();
    marks.attach(Some("n"), false, 0);
    let mut finished = 0;
    for chunk in bytes.chunks(4096) {
        let at = m.feed(chunk);
        finished += marks.feed(&m, &at, 0).len();
        marks.prune(&m);
    }
    let with = t.elapsed();
    assert_eq!(finished, 2000);
    println!("feed {} KiB: model {:?}, model + marks {:?}, extra {:.1}%", bytes.len() / 1024, base, with, (with.as_secs_f64() / base.as_secs_f64() - 1.0) * 100.0);

    let out: String = (0..5000).map(|i| format!("src/a{i}.ts(1,1): error TS1: token=abc{i} at me@example.com\n")).collect();
    let t = Instant::now();
    let p = output_prompt(PromptFacts { command: "npx tsc", exit_code: Some(2), elapsed_ms: Some(1200) }, &out, "~/w");
    println!("output_prompt 5000 lines: {:?}, {} chars", t.elapsed(), p.chars().count());
}
