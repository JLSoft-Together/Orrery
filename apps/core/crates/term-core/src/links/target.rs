#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    Url { url: String },
    File { path: String, line: Option<u64>, col: Option<u64> },
}

const KNOWN_EXT: &[&str] = &[
    "html",
    "htm",
    "css",
    "scss",
    "sass",
    "less",
    "js",
    "mjs",
    "cjs",
    "jsx",
    "ts",
    "mts",
    "cts",
    "tsx",
    "vue",
    "svelte",
    "astro",
    "json",
    "jsonc",
    "json5",
    "yaml",
    "yml",
    "toml",
    "ini",
    "env",
    "xml",
    "svg",
    "md",
    "mdx",
    "txt",
    "log",
    "csv",
    "sql",
    "sh",
    "bash",
    "zsh",
    "ps1",
    "bat",
    "cmd",
    "py",
    "rb",
    "go",
    "rs",
    "java",
    "kt",
    "kts",
    "swift",
    "c",
    "h",
    "cc",
    "cpp",
    "hpp",
    "cs",
    "php",
    "lua",
    "dart",
    "gradle",
    "properties",
    "lock",
    "dockerfile",
    "makefile",
    "png",
    "jpg",
    "jpeg",
    "gif",
    "webp",
    "ico",
    "pdf",
];

pub fn is_drive_path(s: &[char]) -> bool {
    s.len() >= 3 && s[0].is_ascii_alphabetic() && s[1] == ':' && (s[2] == '\\' || s[2] == '/')
}

pub fn is_absolute(s: &[char]) -> bool {
    is_drive_path(s) || s.first() == Some(&'/')
}

fn extension(base: &[char]) -> Option<String> {
    let dot = base.iter().rposition(|&c| c == '.')?;
    let rest = &base[dot + 1..];
    let ok = !rest.is_empty() && rest.len() <= 10 && rest[0].is_ascii_alphabetic() && rest.iter().all(|c| c.is_ascii_alphanumeric());
    ok.then(|| rest.iter().collect::<String>().to_ascii_lowercase())
}

pub struct FileTarget {
    pub path: String,
    pub line: Option<u64>,
    pub col: Option<u64>,
}

pub fn file_target(raw: &[char], line: Option<u64>, col: Option<u64>) -> Option<FileTarget> {
    let mut end = raw.len();
    while end > 0 && raw[end - 1] == '.' {
        end -= 1;
    }
    let path = &raw[..end];
    if path.is_empty() || path.windows(2).any(|w| w == ['/', '/']) {
        return None;
    }
    let base_at = path.iter().rposition(|&c| c == '/' || c == '\\').map_or(0, |i| i + 1);
    let ext = extension(&path[base_at..]);
    if is_absolute(path) {
        if ext.is_none() && line.is_none() {
            return None;
        }
        if path.len() < 3 {
            return None;
        }
    } else {
        let ext = ext.as_deref()?;
        let has_dir = path.iter().any(|&c| c == '/' || c == '\\');
        if !has_dir && !KNOWN_EXT.contains(&ext) {
            return None;
        }
    }
    Some(FileTarget { path: path.iter().collect(), line: line.filter(|&n| n != 0), col: col.filter(|&n| n != 0) })
}

pub fn trim_url_end(url: &[char]) -> usize {
    let mut end = url.len();
    while end > 0 && ".,;:!?'\"".contains(url[end - 1]) {
        end -= 1;
    }
    while end > 0 && url[end - 1] == ')' {
        let open = url[..end].iter().filter(|&&c| c == '(').count();
        let close = url[..end].iter().filter(|&&c| c == ')').count();
        if close <= open {
            break;
        }
        end -= 1;
    }
    end
}

fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = b.get(i + 1..i + 3)?;
            let v = u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?;
            out.push(v);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn fold_dots(path: &str) -> String {
    let mut stack: Vec<&str> = Vec::new();
    let segs: Vec<&str> = path.split('/').skip(1).collect();
    let last = segs.len().saturating_sub(1);
    for (i, seg) in segs.iter().enumerate() {
        match *seg {
            "." => {
                if i == last {
                    stack.push("");
                }
            }
            ".." => {
                stack.pop();
                if i == last {
                    stack.push("");
                }
            }
            s => stack.push(s),
        }
    }
    format!("/{}", stack.join("/"))
}

pub fn file_url_to_path(url: &str) -> Option<String> {
    let rest = url.get(..5).filter(|p| p.eq_ignore_ascii_case("file:"))?;
    let rest = &url[rest.len()..];
    let rest = rest.strip_prefix("//")?;
    let host_end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    let (host, tail) = rest.split_at(host_end);
    let path_end = tail.find(['?', '#']).unwrap_or(tail.len());
    let mut path = tail[..path_end].replace('\\', "/");
    let mut host = host.to_ascii_lowercase();
    let hb = host.as_bytes();
    if hb.len() == 2 && hb[0].is_ascii_alphabetic() && (hb[1] == b':' || hb[1] == b'|') {
        path = format!("/{}:{}", hb[0] as char, path);
        host.clear();
    }
    if host == "localhost" {
        host.clear();
    }
    let path = if path.is_empty() { "/".to_string() } else { fold_dots(&path) };
    let decoded = percent_decode(&path)?;
    let b = decoded.as_bytes();
    let drive = b.len() >= 4 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' && b[3] == b'/';
    if !host.is_empty() {
        return Some(format!("//{host}{decoded}"));
    }
    Some(if drive { decoded[1..].to_string() } else { decoded })
}

pub fn join_path(cwd: &str, rel: &str) -> String {
    let cb = cwd.as_bytes();
    let drive = if cb.len() >= 2 && cb[0].is_ascii_alphabetic() && cb[1] == b':' { &cwd[..2] } else { "" };
    let sep = if cwd.contains('\\') || !drive.is_empty() { "\\" } else { "/" };
    let mut stack: Vec<&str> = Vec::new();
    for part in cwd[drive.len()..].split(['/', '\\']).chain(rel.split(['/', '\\'])) {
        match part {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            p => stack.push(p),
        }
    }
    format!("{drive}{sep}{}", stack.join(sep))
}

pub fn resolve_target(target: &LinkTarget, cwd: Option<&str>) -> Option<LinkTarget> {
    let LinkTarget::File { path, line, col } = target else {
        return Some(target.clone());
    };
    let chars: Vec<char> = path.chars().collect();
    if is_absolute(&chars) || path.starts_with("//") {
        return Some(target.clone());
    }
    let cwd = cwd.filter(|c| !c.is_empty())?;
    Some(LinkTarget::File { path: join_path(cwd, path), line: *line, col: *col })
}

pub fn is_loopback_url(url: &str) -> bool {
    let Some(at) = url.find("://") else {
        return false;
    };
    let scheme = &url[..at];
    let valid = scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c));
    if !valid {
        return false;
    }
    let rest = &url[at + 3..];
    let auth = &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())];
    let hostport = auth.rfind('@').map_or(auth, |i| &auth[i + 1..]);
    let host = if hostport.starts_with('[') {
        hostport.find(']').map_or(hostport, |i| &hostport[..=i])
    } else {
        hostport.split(':').next().unwrap_or("")
    };
    matches!(host.to_ascii_lowercase().as_str(), "localhost" | "127.0.0.1" | "[::1]")
}

pub fn osc_link_uri(data: &str) -> Option<&str> {
    let i = data.find(';')?;
    let uri = &data[i + 1..];
    (!uri.is_empty()).then_some(uri)
}
