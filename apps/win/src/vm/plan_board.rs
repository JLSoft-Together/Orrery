use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub const PLAN_MAX_FILES: usize = 80;
pub const PLAN_MAX_BYTES: u64 = 512 * 1024;
const PREFIXES: [&str; 4] = ["plan-", "progress-", "spec-", "todo-"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanState {
    Todo,
    Done,
    Partial,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanItem {
    pub line: usize,
    pub depth: usize,
    pub state: PlanState,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanFile {
    pub path: PathBuf,
    pub name: String,
    pub mtime_ms: i64,
    pub items: Vec<PlanItem>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanError {
    Stale,
    TooLarge,
    Io,
}

pub fn is_plan_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    PREFIXES.iter().any(|p| lower.starts_with(p) && lower.ends_with(".md") && lower.len() >= p.len() + 3)
}

struct Parsed<'a> {
    indent: &'a str,
    mark: char,
    text: &'a str,
}

fn parse_item(raw: &str) -> Option<Parsed<'_>> {
    let body = raw.trim_start_matches([' ', '\t']);
    let indent = &raw[..raw.len() - body.len()];
    let after_bullet = if let Some(rest) = body.strip_prefix(['-', '*', '+']) {
        rest
    } else {
        let digits = body.bytes().take_while(u8::is_ascii_digit).count();
        body[digits..].strip_prefix(['.', ')']).filter(|_| digits > 0)?
    };
    let spaced = after_bullet.trim_start_matches([' ', '\t']);
    if spaced.len() == after_bullet.len() {
        return None;
    }
    let mut chars = spaced.strip_prefix('[')?.chars();
    let mark = chars.next().filter(|c| matches!(c, ' ' | 'x' | 'X' | '~'))?;
    let rest = chars.as_str().strip_prefix(']')?;
    let text = rest.trim_start_matches([' ', '\t']);
    (text.len() != rest.len()).then_some(Parsed { indent, mark, text })
}

fn state_of(mark: char) -> PlanState {
    match mark {
        ' ' => PlanState::Todo,
        '~' => PlanState::Partial,
        _ => PlanState::Done,
    }
}

fn columns(indent: &str) -> usize {
    indent.chars().fold(0, |n, c| if c == '\t' { n + 4 - n % 4 } else { n + 1 })
}

fn fence_of(raw: &str) -> Option<&'static str> {
    let t = raw.trim_start_matches([' ', '\t']);
    ["```", "~~~"].into_iter().find(|f| t.starts_with(f))
}

fn split_keep(text: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    let (mut start, mut i) = (0, 0);
    while i < b.len() {
        let term = match b[i] {
            b'\r' if b.get(i + 1) == Some(&b'\n') => 2,
            b'\r' | b'\n' => 1,
            _ => 0,
        };
        if term == 0 {
            i += 1;
            continue;
        }
        out.push((&text[start..i], &text[i..i + term]));
        i += term;
        start = i;
    }
    out.push((&text[start..], ""));
    out
}

pub fn parse_plan_items(text: &str) -> Vec<PlanItem> {
    let mut items = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut fence: Option<&str> = None;
    for (i, (raw, _)) in split_keep(text).into_iter().enumerate() {
        if let Some(f) = fence_of(raw) {
            fence = match fence {
                None => Some(f),
                Some(open) if open == f => None,
                keep => keep,
            };
            continue;
        }
        if fence.is_some() {
            continue;
        }
        let Some(p) = parse_item(raw) else { continue };
        let col = columns(p.indent);
        while stack.last().is_some_and(|top| *top >= col) {
            stack.pop();
        }
        items.push(PlanItem { line: i + 1, depth: stack.len(), state: state_of(p.mark), text: p.text.trim().to_owned() });
        stack.push(col);
    }
    items
}

pub fn next_state(state: PlanState) -> PlanState {
    if state == PlanState::Done { PlanState::Todo } else { PlanState::Done }
}

fn flip(text: &str, line: usize, accept: impl Fn(&Parsed, PlanState) -> bool) -> Result<String, PlanError> {
    let parts = split_keep(text);
    let (raw, _) = *parts.get(line.wrapping_sub(1)).ok_or(PlanError::Stale)?;
    let p = parse_item(raw).ok_or(PlanError::Stale)?;
    let state = state_of(p.mark);
    if !accept(&p, state) {
        return Err(PlanError::Stale);
    }
    let open = raw.find('[').ok_or(PlanError::Stale)?;
    let mark = if next_state(state) == PlanState::Done { 'x' } else { ' ' };
    let toggled = format!("{}{mark}{}", &raw[..=open], &raw[open + 2..]);
    Ok(parts.iter().enumerate().map(|(i, (r, t))| format!("{}{t}", if i == line - 1 { toggled.as_str() } else { r })).collect())
}

pub fn toggle_item(text: &str, item: &PlanItem) -> Result<String, PlanError> {
    flip(text, item.line, |p, s| p.text.trim() == item.text && s == item.state)
}

pub fn toggle_line(text: &str, line: usize, expect_checked: bool) -> Result<String, PlanError> {
    flip(text, line, |_, s| (s == PlanState::Done) == expect_checked)
}

pub fn pending_items(items: &[PlanItem]) -> Vec<PlanItem> {
    items.iter().filter(|x| x.state != PlanState::Done).cloned().collect()
}

pub fn plan_counts(items: &[PlanItem]) -> (usize, usize) {
    (items.iter().filter(|x| x.state == PlanState::Done).count(), items.len())
}

pub fn sort_plan_files(files: &mut [PlanFile]) {
    files.sort_by(|a, b| b.mtime_ms.cmp(&a.mtime_ms).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())).then_with(|| a.name.cmp(&b.name)));
}

fn read_plan(path: &Path) -> Option<PlanFile> {
    let name = path.file_name()?.to_str()?.to_owned();
    let meta = fs::metadata(path).ok().filter(|m| m.is_file() && m.len() <= PLAN_MAX_BYTES)?;
    let text = fs::read_to_string(path).ok()?;
    let mtime_ms = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as i64;
    Some(PlanFile { path: path.to_path_buf(), name, mtime_ms, items: parse_plan_items(&text) })
}

pub fn scan(dir: &Path) -> Vec<PlanFile> {
    let mut files = Vec::new();
    for base in [dir.to_path_buf(), dir.join(".planning")] {
        let Ok(rd) = fs::read_dir(&base) else { continue };
        files.extend(rd.flatten().filter(|e| e.file_name().to_str().is_some_and(is_plan_file)).filter_map(|e| read_plan(&e.path())));
    }
    sort_plan_files(&mut files);
    files.truncate(PLAN_MAX_FILES);
    files
}

pub fn write_toggle(path: &Path, line: usize, expect_checked: bool) -> Result<String, PlanError> {
    if fs::metadata(path).map_err(|_| PlanError::Io)?.len() > PLAN_MAX_BYTES {
        return Err(PlanError::TooLarge);
    }
    let text = fs::read_to_string(path).map_err(|_| PlanError::Io)?;
    let next = toggle_line(&text, line, expect_checked)?;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".orrery-tmp");
    let tmp = PathBuf::from(tmp);
    if fs::write(&tmp, &next).and_then(|()| fs::rename(&tmp, path)).is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(PlanError::Io);
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> String {
        [
            "# Plan",
            "",
            "- [ ] First",
            "  - [x] Child done",
            "    * [~] Grandchild partial",
            "- [X] Second",
            "1. [ ] Numbered",
            "```",
            "- [ ] in code",
            "```",
            "- [] not a box",
            "-[ ] no space",
        ]
        .join("\r\n")
    }

    fn item(line: usize, depth: usize, state: PlanState, text: &str) -> PlanItem {
        PlanItem { line, depth, state, text: text.to_owned() }
    }

    #[test]
    fn parses_lines_states_nesting() {
        use PlanState::*;
        assert_eq!(
            parse_plan_items(&doc()),
            vec![item(3, 0, Todo, "First"), item(4, 1, Done, "Child done"), item(5, 2, Partial, "Grandchild partial"), item(6, 0, Done, "Second"), item(7, 0, Todo, "Numbered")]
        );
        assert_eq!(parse_plan_items("- [ ] a\n\t- [ ] b").iter().map(|x| x.depth).collect::<Vec<_>>(), [0, 1]);
        let items = parse_plan_items(&doc());
        assert_eq!(pending_items(&items).iter().map(|x| x.line).collect::<Vec<_>>(), [3, 5, 7]);
        assert_eq!(plan_counts(&items), (2, 5));
    }

    #[test]
    fn toggles_keep_crlf() {
        let (d, items) = (doc(), parse_plan_items(&doc()));
        let next = toggle_item(&d, &items[0]).unwrap();
        assert_eq!(next.split("\r\n").nth(2), Some("- [x] First"));
        assert_eq!(next.replace("- [x] First", "- [ ] First"), d);
        assert_eq!(toggle_item(&d, &items[1]).unwrap().split("\r\n").nth(3), Some("  - [ ] Child done"));
        assert_eq!(toggle_item(&d, &items[2]).unwrap().split("\r\n").nth(4), Some("    * [x] Grandchild partial"));
        assert_eq!(toggle_item(&d, &items[3]).unwrap().split("\r\n").nth(5), Some("- [ ] Second"));
    }

    #[test]
    fn refuses_stale() {
        let (d, items) = (doc(), parse_plan_items(&doc()));
        assert_eq!(toggle_item(&d, &PlanItem { line: 4, ..items[0].clone() }), Err(PlanError::Stale));
        assert_eq!(toggle_item(&d, &PlanItem { state: PlanState::Done, ..items[0].clone() }), Err(PlanError::Stale));
        assert_eq!(toggle_item(&d, &PlanItem { line: 99, ..items[0].clone() }), Err(PlanError::Stale));
        assert_eq!(toggle_item(&d, &PlanItem { line: 0, ..items[0].clone() }), Err(PlanError::Stale));
        assert_eq!(toggle_line(&d, 3, true), Err(PlanError::Stale));
        assert_eq!(toggle_line("a\n- [ ] x\nb", 2, false).as_deref(), Ok("a\n- [x] x\nb"));
    }

    #[test]
    fn file_names_and_sorting() {
        let names = ["PLAN-v1.md", "progress-2026.md", "SPEC-x.md", "TODO-a.md", "NOTES.md", "PLAN-x.txt", "HANDOFF-1.md"];
        assert_eq!(names.iter().filter(|n| is_plan_file(n)).count(), 4);
        let f = |name: &str, mtime_ms| PlanFile { path: PathBuf::from(name), name: name.to_owned(), mtime_ms, items: Vec::new() };
        let mut files = vec![f("a", 1), f("b", 3), f("c", 2)];
        sort_plan_files(&mut files);
        assert_eq!(files.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["b", "c", "a"]);
    }

    #[test]
    fn scan_and_write_on_disk() {
        let root = std::env::temp_dir().join(format!("orrery-plan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".planning")).unwrap();
        fs::write(root.join("PLAN-a.md"), "- [ ] one\r\n- [x] two\r\n").unwrap();
        fs::write(root.join(".planning").join("TODO-b.md"), "- [ ] three").unwrap();
        fs::write(root.join("NOTES.md"), "- [ ] no").unwrap();
        fs::write(root.join("SPEC-big.md"), "x".repeat(600 * 1024)).unwrap();
        let files = scan(&root);
        assert_eq!(files.len(), 2);
        let a = files.iter().find(|f| f.name == "PLAN-a.md").unwrap();
        assert_eq!(plan_counts(&a.items), (1, 2));
        let next = write_toggle(&a.path, 1, false).unwrap();
        assert_eq!(next, "- [x] one\r\n- [x] two\r\n");
        assert_eq!(fs::read_to_string(&a.path).unwrap(), next);
        assert_eq!(write_toggle(&a.path, 1, false), Err(PlanError::Stale));
        assert_eq!(write_toggle(&root.join("missing.md"), 1, false), Err(PlanError::Io));
        assert_eq!(write_toggle(&root.join("SPEC-big.md"), 1, false), Err(PlanError::TooLarge));
        assert!(!root.join("PLAN-a.md.orrery-tmp").exists());
        fs::remove_dir_all(&root).unwrap();
    }
}
