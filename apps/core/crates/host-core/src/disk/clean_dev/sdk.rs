use super::*;

pub struct SdkDeps {
    pub sdk_root: Option<String>,
    pub avd_home: String,
    pub gradle_home: String,
    pub xcode_base: String,
    pub procs: Box<dyn Fn() -> Vec<ProcInfo> + Send + Sync>,
    pub simctl: Option<Simctl>,
}

pub fn tool_procs() -> Vec<ProcInfo> {
    let Some(rows) = core_procs::table() else { return Vec::new() };
    let tools: Vec<(u32, String)> = rows.into_iter().filter(|r| is_tool(&r.name)).map(|r| (r.pid, r.name.to_lowercase())).collect();
    if tools.is_empty() {
        return Vec::new();
    }
    let pids: Vec<u32> = tools.iter().map(|t| t.0).collect();
    let cmds: HashMap<u32, String> = core_procs::cmdline(&pids).into_iter().map(|c| (c.pid, c.cmd)).collect();
    tools.into_iter().map(|(pid, name)| ProcInfo { name, cmd: cmds.get(&pid).cloned().unwrap_or_default() }).collect()
}

pub fn sdk_deps(plat: Plat, home: &str, env: &dyn Fn(&str) -> Option<String>, fake: Option<String>) -> SdkDeps {
    let j = |base: &str, p: &str| guard::join(base, p, plat);
    if let Some(f) = fake {
        let procs_file = j(&f, "procs.txt");
        return SdkDeps {
            sdk_root: Some(j(&f, "sdk")),
            avd_home: j(&f, "avd"),
            gradle_home: j(&f, "gradle"),
            xcode_base: j(&f, "Xcode"),
            procs: Box::new(move || parse_proc_lines(&std::fs::read_to_string(&procs_file).unwrap_or_default())),
            simctl: None,
        };
    }
    let (sdk, avd) = crate::disk::moves::sdk_spots(plat, home, env);
    let gradle = env("GRADLE_USER_HOME").filter(|v| !v.is_empty()).unwrap_or_else(|| j(home, ".gradle"));
    let xcode = j(&j(&j(home, "Library"), "Developer"), "Xcode");
    let simctl: Option<Simctl> =
        if plat == Plat::Mac { Some(Box::new(|args: &[String]| Some(run("xcrun", args, Duration::from_secs(15)).stdout).filter(|s| !s.is_empty()))) } else { None };
    SdkDeps { sdk_root: Some(sdk), avd_home: avd, gradle_home: gradle, xcode_base: xcode, procs: Box::new(tool_procs), simctl }
}

#[derive(Default, Debug)]
pub struct AndroidUse {
    pub compile: HashSet<u32>,
    pub tools: HashSet<String>,
    pub gradle: HashSet<String>,
    pub android: bool,
    pub compile_unsure: bool,
    pub tools_unsure: bool,
    pub gradle_unsure: bool,
}

pub(super) fn read_small(p: &str) -> Option<String> {
    let m = lstat(p)?;
    if !m.is_file() || m.len() > READ_MAX {
        return None;
    }
    std::fs::read_to_string(p).ok()
}

pub(super) fn skip_ws(s: &[char], mut i: usize) -> usize {
    while i < s.len() && s[i].is_whitespace() {
        i += 1;
    }
    i
}

pub(super) fn after_key(chars: &[char], at: usize, key_len: usize) -> Option<usize> {
    let start = at + key_len;
    let i = skip_ws(chars, start);
    match chars.get(i) {
        Some('=') | Some('(') => Some(skip_ws(chars, i + 1)),
        _ if i > start => Some(i),
        _ => None,
    }
}

pub(super) fn find_all(chars: &[char], key: &str) -> Vec<usize> {
    let k: Vec<char> = key.chars().collect();
    (0..chars.len().saturating_sub(k.len() - 1)).filter(|&i| chars[i..].starts_with(&k)).collect()
}

pub(super) fn android_block(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    find_all(&chars, "android").into_iter().any(|i| chars.get(skip_ws(&chars, i + 7)) == Some(&'{'))
}

pub fn read_build_file(text: &str, u: &mut AndroidUse) {
    let chars: Vec<char> = text.chars().collect();
    let is_app = text.contains("com.android.application") || text.contains("com.android.library") || android_block(text);
    let mut saw_compile = false;
    for at in find_all(&chars, "compileSdk") {
        let len = if chars[at + 10..].starts_with(&['V', 'e', 'r', 's', 'i', 'o', 'n']) { 17 } else { 10 };
        let Some(i) = after_key(&chars, at, len) else { continue };
        let raw: String = chars[i..].iter().take_while(|c| !c.is_whitespace() && **c != ')').collect();
        if raw.is_empty() {
            continue;
        }
        saw_compile = true;
        let clean: String = raw.chars().filter(|c| !matches!(c, '"' | '\'' | ')')).collect();
        let clean = clean.strip_prefix("android-").unwrap_or(&clean).to_owned();
        match clean.parse::<u32>() {
            Ok(n) if clean.chars().all(|c| c.is_ascii_digit()) => {
                u.compile.insert(n);
            }
            _ => u.compile_unsure = true,
        }
    }
    if find_all(&chars, "compileSdk").into_iter().any(|at| chars.get(skip_ws(&chars, at + 10)) == Some(&'{')) {
        u.compile_unsure = true;
    }
    let mut saw_tools = false;
    for at in find_all(&chars, "buildToolsVersion") {
        let Some(i) = after_key(&chars, at, 17) else { continue };
        if !chars.get(i).is_some_and(|c| matches!(c, '"' | '\'')) {
            continue;
        }
        let body: String = chars[i + 1..].iter().take_while(|c| !matches!(c, '"' | '\'')).collect();
        let digits = body.chars().take_while(|c| c.is_ascii_digit() || *c == '.').count();
        let ok = digits > 0 && body[digits..].chars().all(|c| c == '-' || c.is_alphanumeric() || c == '_') && chars.get(i + 1 + body.chars().count()).is_some();
        if ok {
            saw_tools = true;
            u.tools.insert(body);
        }
    }
    if is_app {
        u.android = true;
        let block = android_block(text);
        if !saw_compile && block {
            u.compile_unsure = true;
        }
        if !saw_tools && block {
            u.tools_unsure = true;
        }
    }
}

pub fn read_wrapper(text: &str) -> Option<String> {
    let at = text.find("distributionUrl")?;
    let rest = text[at + 15..].trim_start();
    let rest = rest.strip_prefix('=')?.trim_start();
    let token: String = rest.chars().take_while(|c| !c.is_whitespace()).collect();
    let seg = token.rsplit('/').next()?;
    let stem = seg.strip_suffix(".zip")?;
    let ok = stem.starts_with("gradle-") && (stem.ends_with("-bin") || stem.ends_with("-all")) && stem.len() > 11 && stem.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'));
    ok.then(|| stem.to_owned())
}

pub(super) const BUILD_FILES: [&[&str]; 8] = [
    &["build.gradle"],
    &["build.gradle.kts"],
    &["app", "build.gradle"],
    &["app", "build.gradle.kts"],
    &["android", "build.gradle"],
    &["android", "build.gradle.kts"],
    &["android", "app", "build.gradle"],
    &["android", "app", "build.gradle.kts"],
];
pub(super) const WRAPPER_FILES: [&[&str]; 2] = [&["gradle", "wrapper", "gradle-wrapper.properties"], &["android", "gradle", "wrapper", "gradle-wrapper.properties"]];

pub(super) fn join_all(root: &str, parts: &[&str]) -> String {
    parts.iter().fold(root.to_owned(), |acc, p| join(&acc, p))
}

pub fn android_use(roots: &[String]) -> AndroidUse {
    let mut u = AndroidUse::default();
    let mut wrappers = 0;
    for root in roots {
        for parts in BUILD_FILES {
            if let Some(t) = read_small(&join_all(root, parts)) {
                read_build_file(&t, &mut u);
            }
        }
        for parts in WRAPPER_FILES {
            let Some(t) = read_small(&join_all(root, parts)) else { continue };
            wrappers += 1;
            match read_wrapper(&t) {
                Some(d) => {
                    u.gradle.insert(d);
                }
                None => u.gradle_unsure = true,
            }
        }
    }
    if !u.android {
        u.compile_unsure = true;
        u.tools_unsure = true;
    }
    if wrappers == 0 {
        u.gradle_unsure = true;
    }
    u
}

pub fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering as O;
    let pa: Vec<&str> = a.split(['.', '-']).collect();
    let pb: Vec<&str> = b.split(['.', '-']).collect();
    let num = |s: &str| (!s.is_empty() && s.chars().all(|c| c.is_ascii_digit())).then(|| s.parse::<f64>().unwrap_or(0.0));
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).copied().unwrap_or("");
        let y = pb.get(i).copied().unwrap_or("");
        let (nx, ny) = (num(x), num(y));
        if let (Some(nx), Some(ny)) = (nx, ny) {
            if nx != ny {
                return nx.partial_cmp(&ny).unwrap_or(O::Equal);
            }
            continue;
        }
        if x == y {
            continue;
        }
        if x.is_empty() {
            return if ny.is_none() { O::Greater } else { O::Less };
        }
        if y.is_empty() {
            return if nx.is_none() { O::Less } else { O::Greater };
        }
        if nx.is_some() {
            return O::Greater;
        }
        if ny.is_some() {
            return O::Less;
        }
        return x.cmp(y);
    }
    O::Equal
}
