use super::secret_guard::{SecretHit, base_name, is_env, is_template, mask, scan_line};
use std::io::{BufRead, BufReader, Read};

const MAX_HITS: usize = 200;
const PIECE: usize = 16 * 1024;
const OVERLAP: usize = 1024;

fn unquote(s: &str) -> String {
    let Some(inner) = s.strip_prefix('"').and_then(|r| r.strip_suffix('"')) else { return s.to_owned() };
    let (b, mut out, mut i) = (inner.as_bytes(), Vec::with_capacity(inner.len()), 0);
    while i < b.len() {
        if b[i] != b'\\' || i + 1 >= b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let octal = b.get(i + 1..i + 4).filter(|d| d.iter().all(|c| (b'0'..=b'7').contains(c)));
        if let Some(d) = octal {
            out.push(d.iter().fold(0u32, |n, c| n * 8 + u32::from(c - b'0')) as u8);
            i += 4;
            continue;
        }
        out.push(match b[i + 1] {
            b'a' => 7,
            b'b' => 8,
            b't' => b'\t',
            b'n' => b'\n',
            b'v' => 11,
            b'f' => 12,
            b'r' => b'\r',
            c => c,
        });
        i += 2;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn side_path(raw: &str, prefix: &str) -> Option<String> {
    let p = unquote(raw.strip_suffix('\t').unwrap_or(raw));
    (p != "/dev/null").then(|| p.strip_prefix(prefix).unwrap_or(&p).to_owned())
}

fn header_path(rest: &str) -> Option<String> {
    let mid = rest.len() / 2;
    if rest.as_bytes().get(mid) == Some(&b' ') {
        let (a, b) = (side_path(&rest[..mid], "a/"), side_path(&rest[mid + 1..], "b/"));
        if a == b {
            return b;
        }
    }
    rest.rsplit_once(" b/").map(|(_, p)| p.to_owned())
}

fn hunk_start(line: &str) -> u32 {
    line.split(' ').find_map(|part| part.strip_prefix('+')).and_then(|s| s.split(',').next()).and_then(|s| s.parse().ok()).unwrap_or(1)
}

#[derive(Default)]
struct Walker {
    hits: Vec<SecretHit>,
    path: Option<String>,
    skip: bool,
    in_hunk: bool,
    line_no: u32,
    first_added: Option<u32>,
    env_file: bool,
    added: bool,
    tail: Vec<u8>,
}

impl Walker {
    fn push(&mut self, path: &str, line: u32, kind: &'static str, masked: String) {
        if self.hits.len() < MAX_HITS && !self.hits.iter().any(|h| h.path == path && h.line == line && h.kind == kind) {
            self.hits.push(SecretHit { path: path.to_owned(), line, kind, masked });
        }
    }

    fn finish_file(&mut self) {
        if let (true, Some(path)) = (self.env_file, self.path.clone()) {
            self.push(&path, self.first_added.unwrap_or(1), "env", mask(&base_name(&path)));
        }
        *self = Walker { hits: std::mem::take(&mut self.hits), skip: true, ..Walker::default() };
    }

    fn set_path(&mut self, path: Option<String>) {
        self.skip = path.as_deref().is_none_or(is_template);
        self.env_file = path.as_deref().is_some_and(|p| is_env(p) && !is_template(p));
        self.path = path;
    }

    fn scan(&mut self, piece: &[u8]) {
        if self.skip {
            return;
        }
        let mut all = std::mem::take(&mut self.tail);
        all.extend_from_slice(piece);
        let plain: Vec<u8> = all.iter().copied().filter(|b| *b != 0).collect();
        let path = self.path.clone().unwrap_or_default();
        for (kind, masked) in scan_line(&path, &String::from_utf8_lossy(&plain)) {
            self.push(&path, self.line_no, kind, masked);
        }
        self.tail = all.split_off(all.len().saturating_sub(OVERLAP));
    }

    fn line(&mut self, raw: &[u8]) {
        self.added = false;
        self.tail.clear();
        if self.in_hunk {
            match raw.first() {
                Some(b'+') => {
                    self.first_added.get_or_insert(self.line_no);
                    self.added = true;
                    self.scan(&raw[1..]);
                    return;
                }
                Some(b'-' | b'\\' | b' ') => return,
                _ => {}
            }
        }
        let text = String::from_utf8_lossy(raw);
        let line = text.strip_suffix('\r').unwrap_or(&text);
        self.in_hunk = line.starts_with("@@");
        if let Some(header) = line.strip_prefix("diff --git ") {
            self.finish_file();
            self.set_path(header_path(header));
        } else if self.in_hunk {
            self.in_hunk = self.path.is_some();
            self.line_no = hunk_start(line);
        } else if line.starts_with("deleted file mode") {
            self.env_file = false;
        } else if let Some(p) = line.strip_prefix("rename to ").or_else(|| line.strip_prefix("copy to ")) {
            self.set_path(Some(unquote(p)));
        } else if let Some(p) = line.strip_prefix("+++ ") {
            self.set_path(side_path(p, "b/"));
        }
    }
}

pub fn scan_reader(source: impl Read) -> std::io::Result<Vec<SecretHit>> {
    let mut source = BufReader::with_capacity(64 * 1024, source);
    let mut w = Walker { skip: true, ..Walker::default() };
    let (mut buf, mut open) = (Vec::with_capacity(PIECE), false);
    loop {
        buf.clear();
        if source.by_ref().take(PIECE as u64).read_until(b'\n', &mut buf)? == 0 {
            break;
        }
        let ended = buf.last() == Some(&b'\n');
        let piece = if ended { &buf[..buf.len() - 1] } else { &buf[..] };
        if !open {
            w.line(piece);
        } else if w.added {
            w.scan(piece);
        }
        if ended && w.added {
            w.line_no += 1;
        }
        open = !ended;
    }
    w.finish_file();
    Ok(w.hits)
}

pub fn scan_diff(diff: &str) -> Vec<SecretHit> {
    scan_reader(diff.as_bytes()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::secret_guard::{group_hits, kind_key, later_notice, without_path};

    const GH: &str = "ghp_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6";
    const AWS: &str = "AKIAQ3EGRTWYZ7KJ2M4N";

    #[rustfmt::skip]
    fn sample() -> String {
        let rows = [
            "diff --git a/.env b/.env", "new file mode 100644", "--- /dev/null", "+++ b/.env", "@@ -0,0 +1,3 @@", "+DEBUG=1", "+NAME=demo", "+STRIPE_SECRET=Zq81kLmn02pX",
            "diff --git a/src/api.ts b/src/api.ts", "+++ b/src/api.ts", "@@ -10,0 +11,2 @@ fn x()", &format!("+const a = '{GH}'"), "-old line", "@@ -40 +42 @@", &format!("+++ AWS {AWS}"),
            "diff --git a/.env.example b/.env.example", "+++ b/.env.example", "@@ -0,0 +1 @@", "+STRIPE_SECRET=Zq81kLmn02pX",
        ];
        rows.join("\n")
    }

    #[test]
    fn scans_added_lines_with_numbers() {
        let hits = scan_diff(&sample());
        let got: Vec<_> = hits.iter().map(|h| (h.path.as_str(), h.line, h.kind)).collect();
        assert_eq!(got, [(".env", 3, "env"), (".env", 1, "env"), ("src/api.ts", 11, "github"), ("src/api.ts", 42, "aws")]);
        let text = format!("{hits:?}");
        assert!(!text.contains("Zq81kLmn") && !text.contains(&GH[4..]) && !text.contains(&AWS[4..]));
    }

    #[test]
    fn staged_env_file_flagged_without_secret_lines() {
        let d = "diff --git a/apps/.env.local b/apps/.env.local\nnew file mode 100644\n--- /dev/null\n+++ b/apps/.env.local\n@@ -0,0 +1,2 @@\n+A=1\n+B=2\n";
        assert_eq!(scan_diff(d), [SecretHit { path: "apps/.env.local".into(), line: 1, kind: "env", masked: ".env****".into() }]);
        assert_eq!(scan_diff("diff --git a/.env b/.env\nnew file mode 100644\nindex 0000000..e69de29\n").len(), 1);
        assert!(scan_diff("diff --git a/.env b/.env\ndeleted file mode 100644\n--- a/.env\n+++ /dev/null\n@@ -1 +0,0 @@\n-A=1\n").is_empty());
        assert!(scan_diff("diff --git a/.env.sample b/.env.sample\nnew file mode 100644\n").is_empty());
        assert!(scan_diff("diff --git a/.env.template b/.env.template\n--- /dev/null\n+++ b/.env.template\n@@ -0,0 +1 @@\n+K=1\n").is_empty());
    }

    #[test]
    fn group_without_notice_kind() {
        let hits = scan_diff(&sample());
        let files = group_hits(&hits);
        assert_eq!(files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), [".env", "src/api.ts"]);
        assert_eq!(files[0].hits.iter().map(|h| h.line).collect::<Vec<_>>(), [1, 3]);
        let rest = without_path(&hits, "src/api.ts");
        assert!(rest.iter().all(|h| h.path == ".env") && without_path(&rest, ".env").is_empty());
        assert!(!later_notice(300) && later_notice(301));
        assert_eq!((kind_key("aws").as_str(), kind_key("mystery").as_str()), ("secretGuard.kind.aws", "secretGuard.kind.other"));
    }

    #[test]
    fn paths_survive_tabs_quotes_renames_and_tricky_names() {
        let path = |head: &str| scan_diff(&format!("{head}\n@@ -0,0 +1 @@\n+x {GH}\n")).first().map(|h| h.path.clone());
        assert_eq!(path("diff --git a/my app.yaml b/my app.yaml\n+++ b/my app.yaml\t").as_deref(), Some("my app.yaml"));
        assert_eq!(path("diff --git \"a/c\\303\\242y.txt\" \"b/c\\303\\242y.txt\"\n+++ \"b/c\\303\\242y.txt\"").as_deref(), Some("cây.txt"));
        assert_eq!(path("diff --git \"a/q\\\"t\\tx\" \"b/q\\\"t\\tx\"").as_deref(), Some("q\"t\tx"));
        assert_eq!(path("diff --git a/my b/x b/my b/x").as_deref(), Some("my b/x"));
        let moved = scan_diff("diff --git a/plain.txt b/my b/.env\nsimilarity index 100%\nrename from plain.txt\nrename to my b/.env\n");
        assert_eq!(moved.iter().map(|h| (h.path.as_str(), h.kind)).collect::<Vec<_>>(), [("my b/.env", "env")]);
    }

    #[test]
    fn long_lines_are_scanned_in_pieces_and_keep_their_number() {
        for pad in [PIECE - GH.len() - 2, PIECE - 10, PIECE - 1, PIECE * 3 + 7] {
            let d = format!("diff --git a/a.js b/a.js\n+++ b/a.js\n@@ -0,0 +1,3 @@\n+one\n+{} {GH}\n+{AWS}\n", ";".repeat(pad));
            let got: Vec<_> = scan_diff(&d).iter().map(|h| (h.line, h.kind)).collect();
            assert_eq!(got, [(2, "github"), (3, "aws")], "{pad}");
        }
    }
}
