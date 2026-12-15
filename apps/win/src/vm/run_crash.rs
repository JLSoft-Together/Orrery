use super::run_crash_parse::*;
use super::run_dto::RunLogLine;

const BLOCK_MAX: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrashKind {
    Crash,
    Anr,
    FlutterError,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CrashBlock {
    pub kind: CrashKind,
    pub at: f64,
    pub start: usize,
    pub len: usize,
    pub exception: String,
    pub message: String,
    pub causes: Vec<(String, String)>,
    pub frames: Vec<CrashFrame>,
    pub key: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CrashGroup {
    pub key: String,
    pub kind: CrashKind,
    pub exception: String,
    pub message: String,
    pub count: usize,
    pub first_index: usize,
    pub last_index: usize,
    pub first_at: f64,
    pub last_at: f64,
}

fn key_of(kind: CrashKind, exception: &str, frames: &[CrashFrame]) -> String {
    let top: Vec<String> = frames.iter().take(3).map(|f| format!("{}@{}:{}", f.symbol, f.file, f.line)).collect();
    format!("{kind:?}|{exception}|{}", top.join("|"))
}

fn android_block(rows: &[Row], i: usize) -> (CrashBlock, usize) {
    let tag = rows[i].tag;
    let (mut frames, mut causes, mut head) = (Vec::new(), Vec::new(), None);
    let mut j = i;
    while j < rows.len() && j - i < BLOCK_MAX {
        let r = &rows[j];
        if j > i && (r.tag != tag || r.text.starts_with("FATAL EXCEPTION:")) {
            break;
        }
        j += 1;
        if j - 1 == i || after_label(r.text, "Process: ").is_some() || is_more(r.text) {
            continue;
        }
        if let Some(f) = jvm_frame(r.text) {
            frames.push(f);
        } else if let Some(c) = after_label(r.text, "Caused by:") {
            causes.push(split_exception(c));
        } else if head.is_none() && !r.text.trim().is_empty() {
            head = Some(split_exception(r.text));
        }
    }
    let (exception, message) = head.unwrap_or_else(|| ("FATAL EXCEPTION".into(), String::new()));
    let key = key_of(CrashKind::Crash, &exception, &frames);
    (CrashBlock { kind: CrashKind::Crash, at: rows[i].at, start: i, len: j - i, exception, message, causes, frames, key }, j)
}

fn anr_block(rows: &[Row], i: usize) -> (CrashBlock, usize) {
    let tag = rows[i].tag;
    let mut reason = String::new();
    let mut j = i + 1;
    while j < rows.len() && j - i < 40 && rows[j].tag == tag && !rows[j].text.starts_with("ANR in ") {
        if let Some(r) = after_label(rows[j].text, "Reason:").filter(|_| reason.is_empty()) {
            reason = r.trim().to_owned();
        }
        j += 1;
    }
    let who = rows[i].text["ANR in ".len()..].split_whitespace().next().unwrap_or("");
    let exception = format!("ANR in {who}");
    let key = key_of(CrashKind::Anr, &exception, &[]);
    (CrashBlock { kind: CrashKind::Anr, at: rows[i].at, start: i, len: j - i, exception, message: reason, causes: Vec::new(), frames: Vec::new(), key }, j)
}

fn flutter_caught(rows: &[Row], i: usize, library: &str) -> (CrashBlock, usize) {
    let (mut frames, mut exception, mut message) = (Vec::new(), String::new(), String::new());
    let mut j = i + 1;
    while j < rows.len() && j - i < BLOCK_MAX {
        let t = flutter_text(&rows[j]);
        if flutter_open(&t).is_some() {
            break;
        }
        j += 1;
        if is_close_rule(&t) {
            break;
        }
        if let Some(f) = dart_frame(&t) {
            frames.push(f);
        } else if let Some(e) = thrown(&t).filter(|_| exception.is_empty()) {
            exception = e;
        } else if !exception.is_empty() && message.is_empty() && !t.trim().is_empty() {
            message = t.trim().to_owned();
        }
    }
    if exception.is_empty() {
        exception = format!("Exception caught by {}", library.to_lowercase());
    }
    let key = key_of(CrashKind::FlutterError, &exception, &frames);
    (CrashBlock { kind: CrashKind::FlutterError, at: rows[i].at, start: i, len: j - i, exception, message, causes: Vec::new(), frames, key }, j)
}

fn flutter_unhandled(rows: &[Row], i: usize, rest: &str) -> (CrashBlock, usize) {
    let mut frames = Vec::new();
    let (exception, message) = split_exception(rest);
    let mut j = i + 1;
    while j < rows.len() && j - i < BLOCK_MAX {
        let t = flutter_text(&rows[j]);
        if let Some(f) = dart_frame(&t) {
            frames.push(f);
        } else if t.trim() != "<asynchronous suspension>" && !(frames.is_empty() && j - i <= 3) {
            break;
        }
        j += 1;
    }
    let key = key_of(CrashKind::FlutterError, &exception, &frames);
    (CrashBlock { kind: CrashKind::FlutterError, at: rows[i].at, start: i, len: j - i, exception, message, causes: Vec::new(), frames, key }, j)
}

pub fn crash_blocks(lines: &[RunLogLine]) -> Vec<CrashBlock> {
    let rows: Vec<Row> = lines.iter().map(row_of).collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < rows.len() {
        let r = &rows[i];
        let hit = if r.text.starts_with("FATAL EXCEPTION:") && matches!(r.tag, None | Some("AndroidRuntime")) {
            Some(android_block(&rows, i))
        } else if r.text.strip_prefix("ANR in ").is_some_and(|w| w.chars().next().is_some_and(|c| !c.is_whitespace())) {
            Some(anr_block(&rows, i))
        } else {
            let t = flutter_text(r);
            match (flutter_open(&t), unhandled(&t)) {
                (Some(lib), _) => Some(flutter_caught(&rows, i, lib)),
                (None, Some(rest)) => Some(flutter_unhandled(&rows, i, rest)),
                _ => None,
            }
        };
        match hit {
            Some((b, end)) => {
                out.push(b);
                i = end.max(i + 1);
            }
            None => i += 1,
        }
    }
    out
}

pub fn group_crashes(blocks: &[CrashBlock]) -> Vec<CrashGroup> {
    let mut groups: Vec<CrashGroup> = Vec::new();
    for b in blocks {
        if let Some(g) = groups.iter_mut().find(|g| g.key == b.key) {
            g.count += 1;
            g.last_index = b.start;
            g.last_at = b.at;
            g.message = b.message.clone();
        } else {
            groups.push(CrashGroup {
                key: b.key.clone(),
                kind: b.kind,
                exception: b.exception.clone(),
                message: b.message.clone(),
                count: 1,
                first_index: b.start,
                last_index: b.start,
                first_at: b.at,
                last_at: b.at,
            });
        }
    }
    groups.sort_by(|a, b| b.last_at.total_cmp(&a.last_at));
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn logcat(text: &str, tag: &str, at: f64) -> RunLogLine {
        RunLogLine { stream: "logcat".into(), text: text.into(), level: Some("E".into()), tag: Some(tag.into()), at }
    }

    fn app(text: &str) -> RunLogLine {
        RunLogLine { stream: "app".into(), text: text.into(), at: 2000.0, ..Default::default() }
    }

    fn fatal(at: f64) -> Vec<RunLogLine> {
        let t = "AndroidRuntime";
        vec![
            logcat("Sending token=abc to user@example.com", "NetClient", at),
            logcat("FATAL EXCEPTION: main", t, at),
            logcat("Process: com.example.shop, PID: 12345", t, at),
            logcat("java.lang.RuntimeException: Unable to start activity ComponentInfo{com.example.shop/.Main}: boom", t, at),
            logcat("\tat android.app.ActivityThread.performLaunchActivity(ActivityThread.java:3449)", t, at),
            logcat("Caused by: java.lang.IllegalStateException: cart missing", t, at),
            logcat("\tat com.example.shop.ui.MainActivity.onCreate(MainActivity.kt:42)", t, at),
            logcat("\tat com.example.shop.cart.CartRepo$load$1.invoke(CartRepo.kt:17)", t, at),
            logcat("\t... 11 more", t, at),
            logcat("Sending signal. PID: 12345 SIG: 9", "Process", at),
        ]
    }

    fn flutter() -> Vec<RunLogLine> {
        let rule = "═".repeat(100);
        let open = format!("══╡ EXCEPTION CAUGHT BY WIDGETS LIBRARY ╞{}", "═".repeat(60));
        [
            "Reloaded 1 of 512 libraries",
            open.as_str(),
            "The following _Exception was thrown building HomePage(dirty):",
            "Exception: boom",
            "",
            "When the exception was thrown, this was the stack:",
            "#0      _HomePageState.build (package:shop/home/home_page.dart:105:5)",
            "#1      StatefulElement.build (package:flutter/src/widgets/framework.dart:5592:27)",
            rule.as_str(),
            "next line",
        ]
        .iter()
        .map(|t| app(t))
        .collect()
    }

    fn unhandled_log() -> Vec<RunLogLine> {
        [
            "I/flutter (12345): [ERROR:flutter/runtime/dart_vm_initializer.cc(41)] Unhandled Exception: Bad state: no element",
            "#0      ListBase.first (dart:collection/list.dart:167:5)",
            "#1      loadOrders (package:shop/orders/orders.dart:12:3)",
            "<asynchronous suspension>",
            "Done",
        ]
        .iter()
        .map(|t| app(t))
        .collect()
    }

    #[test]
    fn reads_android_fatal_exception() {
        let blocks = crash_blocks(&fatal(1000.0));
        assert_eq!(blocks.len(), 1);
        let b = &blocks[0];
        assert_eq!((b.kind, b.start, b.len), (CrashKind::Crash, 1, 8));
        assert_eq!(b.exception, "java.lang.RuntimeException");
        assert_eq!(b.causes, vec![("java.lang.IllegalStateException".to_owned(), "cart missing".to_owned())]);
        let syms: Vec<_> = b.frames.iter().map(|f| f.symbol.as_str()).collect();
        assert_eq!(syms, vec!["android.app.ActivityThread.performLaunchActivity", "com.example.shop.ui.MainActivity.onCreate", "com.example.shop.cart.CartRepo$load$1.invoke"]);
        assert_eq!((b.frames[1].file.as_str(), b.frames[1].line), ("MainActivity.kt", 42));
    }

    #[test]
    fn parses_raw_threadtime_and_brief_lines() {
        let raw = vec![
            app("10-29 12:03:41.123 12345 12345 E AndroidRuntime: FATAL EXCEPTION: main"),
            app("10-29 12:03:41.123 12345 12345 E AndroidRuntime: java.lang.NullPointerException"),
            app("E/AndroidRuntime(12345): \tat com.example.shop.App.onCreate(App.java:9)"),
        ];
        let blocks = crash_blocks(&raw);
        assert_eq!(blocks.len(), 1);
        assert_eq!((blocks[0].exception.as_str(), blocks[0].message.as_str(), blocks[0].frames.len()), ("java.lang.NullPointerException", "", 1));
    }

    #[test]
    fn reads_anr() {
        let t = "ActivityManager";
        let lines = vec![
            logcat("ANR in com.example.shop (com.example.shop/.ui.MainActivity)", t, 1.0),
            logcat("PID: 12345", t, 1.0),
            logcat("Reason: Input dispatching timed out", t, 1.0),
            logcat("other", "Choreographer", 1.0),
        ];
        let b = &crash_blocks(&lines)[0];
        assert_eq!((b.kind, b.exception.as_str(), b.message.as_str(), b.len), (CrashKind::Anr, "ANR in com.example.shop", "Input dispatching timed out", 3));
    }

    #[test]
    fn reads_flutter_caught_block() {
        let blocks = crash_blocks(&flutter());
        assert_eq!(blocks.len(), 1);
        let b = &blocks[0];
        assert_eq!((b.kind, b.exception.as_str(), b.message.as_str(), b.start, b.len), (CrashKind::FlutterError, "_Exception", "Exception: boom", 1, 8));
        let f: Vec<_> = b.frames.iter().map(|f| (f.file.as_str(), f.line, f.col)).collect();
        assert_eq!(f, vec![("home/home_page.dart", 105, 5), ("src/widgets/framework.dart", 5592, 27)]);
    }

    #[test]
    fn reads_unhandled_dart_exception() {
        let blocks = crash_blocks(&unhandled_log());
        assert_eq!(blocks.len(), 1);
        let b = &blocks[0];
        assert_eq!((b.exception.as_str(), b.message.as_str(), b.frames.len(), b.len), ("Bad state", "no element", 2, 4));
        assert_eq!(b.frames[0].symbol, "ListBase.first");
    }

    #[test]
    fn finds_nothing_in_ordinary_output() {
        assert!(crash_blocks(&[app("Exception handling is fine"), logcat("All good", "MyTag", 1.0)]).is_empty());
        assert!(crash_blocks(&[]).is_empty());
    }

    #[test]
    fn groups_repeats_newest_first() {
        let mut lines = fatal(1000.0);
        lines.extend(unhandled_log());
        lines.extend(fatal(5000.0));
        let groups = group_crashes(&crash_blocks(&lines));
        assert_eq!(groups.iter().map(|g| g.count).collect::<Vec<_>>(), vec![2, 1]);
        assert_eq!((groups[0].kind, groups[0].first_at, groups[0].last_at, groups[0].first_index, groups[0].last_index), (CrashKind::Crash, 1000.0, 5000.0, 1, 16));
        assert_eq!(groups[1].kind, CrashKind::FlutterError);
    }
}
