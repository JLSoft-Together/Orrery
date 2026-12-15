pub const SECRET_KINDS: [&str; 8] = ["github", "aws", "openai", "slack", "cloudflare", "private-key", "env", "assignment"];
pub const SCAN_NOTICE_MS: u64 = 300;
const MAX_HITS: usize = 200;
const MAX_LINE: usize = 4096;
const PLACEHOLDERS: [&str; 14] = ["example", "xxx", "changeme", "change_me", "placeholder", "your_", "your-", "yourkey", "dummy", "redacted", "sample", "****", "...", "fake"];
const CONFIG_EXT: [&str; 10] = [".properties", ".ini", ".cfg", ".conf", ".toml", ".yaml", ".yml", ".json", ".xml", ".plist"];
const CONFIG_NAMES: [&str; 4] = [".npmrc", ".pypirc", ".netrc", ".git-credentials"];
const TEMPLATE_SUFFIX: [&str; 5] = [".example", ".sample", ".template", ".dist", ".defaults"];
const KEYWORDS: [&str; 15] =
    ["TOKEN", "SECRET", "PASSWORD", "PASSWD", "PWD", "APIKEY", "API_KEY", "ACCESSKEY", "ACCESS_KEY", "PRIVATEKEY", "PRIVATE_KEY", "AUTH", "CREDENTIAL", "COOKIE", "SESSION"];
const TOKENS: [(&str, &[&str], usize, bool); 4] = [
    ("openai", &["sk-"], 8, false),
    ("github", &["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"], 16, false),
    ("slack", &["xoxb-", "xoxp-"], 8, false),
    ("aws", &["AKIA"], 16, true),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretHit {
    pub path: String,
    pub line: u32,
    pub kind: &'static str,
    pub masked: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretFile {
    pub path: String,
    pub hits: Vec<SecretHit>,
}

pub fn mask(s: &str) -> String {
    s.chars().take(4).chain("****".chars()).collect()
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_sp(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn token_class(kind: &str, prefix: &str, c: char) -> bool {
    match kind {
        "openai" => is_word(c) || c == '-',
        "slack" => c.is_ascii_alphanumeric() || c == '-',
        "aws" => c.is_ascii_digit() || c.is_ascii_uppercase(),
        _ if prefix == "github_pat_" => is_word(c),
        _ => c.is_ascii_alphanumeric(),
    }
}

fn token_end(t: &[char], i: usize) -> Option<(&'static str, usize, usize)> {
    if i > 0 && is_word(t[i - 1]) {
        return None;
    }
    TOKENS.iter().find_map(|(kind, prefixes, min, exact)| {
        let prefix = prefixes.iter().find(|p| p.chars().enumerate().all(|(k, c)| t.get(i + k) == Some(&c)))?;
        let (start, mut j) = (i + prefix.len(), i + prefix.len());
        while j < t.len() && token_class(kind, prefix, t[j]) && (!exact || j - start < *min) {
            j += 1;
        }
        (j - start >= *min && (!exact || t.get(j).is_none_or(|c| !is_word(*c)))).then_some((*kind, prefix.len(), j))
    })
}

fn is_placeholder(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    if PLACEHOLDERS.iter().any(|p| lower.contains(p)) || lower.starts_with('<') {
        return true;
    }
    let mut seen: Vec<char> = value.chars().collect();
    seen.sort_unstable();
    seen.dedup();
    seen.len() < 5
}

fn find_tokens(line: &str) -> Vec<(&'static str, String)> {
    let t: Vec<char> = line.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < t.len() {
        let Some((kind, plen, j)) = token_end(&t, i) else {
            i += 1;
            continue;
        };
        let value: String = t[i..j].iter().collect();
        if !is_placeholder(&value[plen..]) {
            out.push((kind, value));
        }
        i = j;
    }
    out
}

fn cloudflare(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("cfut_") {
        let before_ok = rest[..at].chars().last().is_none_or(|c| !is_word(c));
        let tail = &rest[at + 5..];
        let body: String = tail.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        if before_ok && body.len() >= 16 && !is_placeholder(&body) {
            out.push(format!("cfut_{body}"));
        }
        rest = &tail[body.len()..];
    }
    out
}

fn named_secrets(line: &str) -> Vec<(String, String)> {
    let t: Vec<char> = line.chars().collect();
    let skip_sp = |j: usize| j + t[j..].iter().take_while(|c| is_sp(**c)).count();
    let (mut i, mut out) = (0, Vec::new());
    while i < t.len() {
        if !is_word(t[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < t.len() && is_word(t[i]) {
            i += 1;
        }
        let name: String = t[start..i].iter().collect();
        let upper = name.to_ascii_uppercase();
        let j = skip_sp(i);
        if !KEYWORDS.iter().any(|k| upper.contains(k)) || !t.get(j).is_some_and(|c| *c == '=' || *c == ':') {
            continue;
        }
        let j = skip_sp(j + 1);
        let end = match t.get(j) {
            Some(q @ ('"' | '\'')) => t[j + 1..].iter().position(|c| c == q).map(|p| j + p + 2),
            Some(_) => Some(j + t[j..].iter().take_while(|c| !is_sp(**c) && !matches!(**c, ';' | '&' | '|' | '"' | '\'')).count()),
            None => None,
        };
        let Some(end) = end.filter(|e| *e > j) else { continue };
        let value: String = t[j..end].iter().collect();
        i = end;
        let count = (upper == "SESSION" || upper == "SESSIONS") && (1..=4).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_digit());
        if !count {
            out.push((name, value));
        }
    }
    out
}

fn base_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase()
}

fn is_template(path: &str) -> bool {
    TEMPLATE_SUFFIX.iter().any(|s| base_name(path).ends_with(s))
}

fn is_env(path: &str) -> bool {
    let b = base_name(path);
    b == ".env" || b.starts_with(".env.") || b.ends_with(".env")
}

fn is_config(path: &str) -> bool {
    CONFIG_NAMES.contains(&base_name(path).as_str()) || CONFIG_EXT.iter().any(|e| base_name(path).ends_with(e))
}

fn is_reference(v: &str) -> bool {
    let lower = v.to_ascii_lowercase();
    v.starts_with(['$', '%', '{', '[', '/', '.', '@', '&', '*'])
        || v.contains('(')
        || lower.starts_with("http")
        || ["process.env", "os.environ", "getenv"].iter().any(|k| lower.contains(k))
        || matches!(lower.as_str(), "true" | "false" | "null" | "none" | "nil" | "undefined")
}

fn strong(v: &str) -> bool {
    let has = |f: fn(&char) -> bool| v.chars().any(|c| f(&c));
    let (digit, upper, lower) = (has(char::is_ascii_digit), has(char::is_ascii_uppercase), has(char::is_ascii_lowercase));
    digit && (upper || lower) && ((upper && lower) || v.chars().count() >= 20)
}

fn named_kind(path: &str, value: &str) -> Option<&'static str> {
    let v = value.trim();
    let quoted = v.len() >= 2 && (v.starts_with('"') || v.starts_with('\'')) && v.ends_with(v.chars().next()?);
    let v = if quoted { &v[1..v.len() - 1] } else { v };
    let n = v.chars().count();
    if v.is_empty() || v.chars().any(char::is_whitespace) || is_reference(v) || is_placeholder(v) {
        return None;
    }
    if is_env(path) {
        return (n >= 8 && !v.chars().all(|c| c.is_ascii_digit())).then_some("env");
    }
    ((is_config(path) || quoted) && n >= 12 && strong(v)).then_some("assignment")
}

pub fn scan_line(path: &str, line: &str) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    if line.contains("-----BEGIN") && line.contains("PRIVATE KEY-----") {
        out.push(("private-key", mask(&line[line.find("-----BEGIN").unwrap_or(0)..])));
    }
    out.extend(find_tokens(line).into_iter().map(|(k, v)| (k, mask(&v))));
    out.extend(cloudflare(line).into_iter().map(|v| ("cloudflare", mask(&v))));
    if out.is_empty() {
        out.extend(named_secrets(line).into_iter().filter_map(|(name, value)| Some((named_kind(path, &value)?, mask(&name)))));
    }
    out
}

fn diff_path(header: &str) -> Option<String> {
    let p = header.trim_end_matches('\r').trim_matches('"');
    (p != "/dev/null").then(|| p.strip_prefix("b/").unwrap_or(p).to_owned())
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
        *self = Walker { hits: std::mem::take(&mut self.hits), ..Walker::default() };
    }

    fn added_line(&mut self, text: &str) {
        let at = self.line_no;
        self.line_no += 1;
        self.first_added.get_or_insert(at);
        if !self.skip && text.len() <= MAX_LINE {
            let path = self.path.clone().unwrap_or_default();
            for (kind, masked) in scan_line(&path, text) {
                self.push(&path, at, kind, masked);
            }
        }
    }
}

pub fn scan_diff(diff: &str) -> Vec<SecretHit> {
    let mut w = Walker { skip: true, ..Walker::default() };
    for raw in diff.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(header) = line.strip_prefix("diff --git ") {
            w.finish_file();
            let path = header.rsplit_once(" b/").map(|(_, p)| p.to_owned());
            w.skip = path.as_deref().is_none_or(is_template);
            w.env_file = path.as_deref().is_some_and(|p| is_env(p) && !is_template(p));
            w.path = path;
            continue;
        }
        if w.in_hunk {
            if let Some(text) = line.strip_prefix('+') {
                w.added_line(text);
                continue;
            }
            if line.starts_with(['-', '\\', ' ']) {
                continue;
            }
            w.in_hunk = line.starts_with("@@");
        }
        if line.starts_with("@@") {
            w.in_hunk = w.path.is_some();
            w.line_no = hunk_start(line);
        } else if line.starts_with("deleted file mode") {
            w.env_file = false;
        } else if let Some(h) = line.strip_prefix("+++ ") {
            w.path = diff_path(h);
            w.skip = w.path.as_deref().is_none_or(is_template);
            w.env_file = w.env_file && w.path.is_some();
        }
    }
    w.finish_file();
    w.hits
}

pub fn group_hits(hits: &[SecretHit]) -> Vec<SecretFile> {
    let mut files: Vec<SecretFile> = Vec::new();
    for h in hits {
        match files.iter_mut().find(|f| f.path == h.path) {
            Some(f) => f.hits.push(h.clone()),
            None => files.push(SecretFile { path: h.path.clone(), hits: vec![h.clone()] }),
        }
    }
    files.iter_mut().for_each(|f| f.hits.sort_by_key(|h| h.line));
    files
}

pub fn without_path(hits: &[SecretHit], path: &str) -> Vec<SecretHit> {
    hits.iter().filter(|h| h.path != path).cloned().collect()
}

pub fn later_notice(elapsed_ms: u64) -> bool {
    elapsed_ms > SCAN_NOTICE_MS
}

pub fn kind_key(kind: &str) -> String {
    format!("secretGuard.kind.{}", if SECRET_KINDS.contains(&kind) { kind } else { "other" })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GH: &str = "ghp_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6";
    const AWS: &str = "AKIAQ3EGRTWYZ7KJ2M4N";

    fn kinds(path: &str, line: &str) -> Vec<&'static str> {
        scan_line(path, line).into_iter().map(|f| f.0).collect()
    }

    #[test]
    #[rustfmt::skip]
    fn detects_known_secrets() {
        let cases = [
            ("src/api.ts", format!("const t = '{GH}'"), "github"), ("deploy.sh", format!("export AWS_ACCESS_KEY_ID={AWS}"), "aws"),
            ("keys/id_rsa", "-----BEGIN RSA PRIVATE KEY-----".into(), "private-key"), (".env", "STRIPE_SECRET=Zq81kLmn02pX".into(), "env"),
            ("apps/web/.env.local", "DB_PASSWORD=\"s3cr3t-pass\"".into(), "env"), ("config/app.yaml", "api_key: Qw9ErT5yU3iO1pAs".into(), "assignment"),
            ("src/a.ts", "const apiKey = 'Qw9ErT5yU3iO1pAs'".into(), "assignment"), ("relay.json", "\"t\": \"cfut_9aZk3Lm2Qp8Rx7Wv\"".into(), "cloudflare"),
            ("x.py", "slack = 'xoxb-1234567890-abcdefgh'".into(), "slack"), ("x.ts", "key = 'sk-proj-abcdefgh12345'".into(), "openai"),
        ];
        for (path, line, kind) in cases {
            assert_eq!(kinds(path, &line), [kind], "{line}");
        }
    }

    #[test]
    #[rustfmt::skip]
    fn skips_samples_and_code() {
        let cases = [
            ("docs/aws.md", "AKIAIOSFODNN7EXAMPLE"), ("README.md", "token: ghp_xxxxxxxxxxxxxxxxxxxxxxxx"), (".env", "API_KEY=your_api_key_here"),
            (".env", "SESSION_TIMEOUT=3600"), (".env", "GITHUB_TOKEN=${GITHUB_TOKEN}"), (".env", "AUTH_ENABLED=true"), (".env", "SESSION=4821"),
            ("src/a.ts", "const token = getToken(user)"), ("src/a.ts", "const password = process.env.DB_PASSWORD"),
            ("src/a.ts", "const sessionKey = 'ccm.session.v1'"), ("i18n/vi.json", "\"passwordLabel\": \"Mật khẩu của bạn\""), ("src/a.ts", "let token = abc123XYZ987def"),
        ];
        assert!(cases.iter().all(|(p, l)| kinds(p, l).is_empty()));
    }

    #[test]
    fn masks_to_four_chars() {
        assert_eq!(scan_line("a.ts", &format!("x = '{GH}'"))[0].1, "ghp_****");
        assert_eq!(scan_line("b.sh", AWS)[0].1, "AKIA****");
        assert_eq!(scan_line(".env", "STRIPE_SECRET=Zq81kLmn02pX")[0].1, "STRI****");
        assert_eq!(scan_line("k", "-----BEGIN PRIVATE KEY-----")[0].1, "----****");
    }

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
}
