use super::*;

pub(super) fn obj(raw: &Value) -> Option<&Map<String, Value>> {
    raw.as_object()
}

pub(super) fn id_ok(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    (!s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')).then(|| s.to_owned())
}

pub(super) fn text_ok(v: &Value, max: usize) -> Option<String> {
    let s = v.as_str()?;
    let n = s.encode_utf16().count();
    (n > 0 && n <= max && !s.chars().any(|c| (c as u32) < 0x20)).then(|| s.to_owned())
}

pub fn parse_plan(raw: &Value) -> Option<(String, String)> {
    let o = obj(raw)?;
    Some((id_ok(o.get("candidate")?)?, text_ok(o.get("volume")?, 1024)?))
}

pub fn parse_id(raw: &Value, key: &str) -> Option<String> {
    id_ok(obj(raw)?.get(key)?)
}

pub fn parse_recover(raw: &Value) -> Option<(String, &'static str)> {
    let o = obj(raw)?;
    let id = id_ok(o.get("pending")?)?;
    let action = match o.get("action")?.as_str()? {
        "restore" => "restore",
        "finish" => "finish",
        _ => return None,
    };
    Some((id, action))
}

pub fn parse_from_clean(raw: &Value) -> Option<(String, bool)> {
    let o = obj(raw)?;
    Some((text_ok(o.get("path")?, 4096)?, o.get("open") == Some(&Value::Bool(true))))
}

pub fn move_need(bytes: u64) -> u64 {
    ((bytes as f64) * 1.1).ceil() as u64
}

pub(super) const TOOLS: [&str; 18] = ["java", "javaw", "gradle", "gradlew", "adb", "emulator", "docker", "dockerd", "node", "dart", "dartaotruntime", "flutter", "studio", "studio64", "idea", "idea64", "kotlin-daemon", "pub"];

pub(super) fn tool_stem(n: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if TOOLS.contains(&n) {
        return true;
    }
    if let Some(rest) = n.strip_prefix("qemu-system") {
        return rest.chars().all(|c| word(c) || c == '-');
    }
    if let Some(rest) = n.strip_prefix("com.docker.") {
        return !rest.is_empty() && rest.chars().all(|c| word(c) || c == '.' || c == '-');
    }
    false
}

pub fn is_tool(name: &str) -> bool {
    let n = name.to_lowercase();
    tool_stem(&n) || n.strip_suffix(".exe").is_some_and(tool_stem)
}

pub fn holder_of(source: &str, procs: &[ProcInfo], plat: Plat) -> Option<String> {
    let fold = |s: &str| {
        let n = s.replace('\\', "/");
        let n = n.trim_end_matches('/');
        if plat == Plat::Linux {
            n.to_owned()
        } else {
            n.to_lowercase()
        }
    };
    let needle = fold(source);
    if needle.is_empty() {
        return None;
    }
    for p in procs {
        if !is_tool(&p.name) {
            continue;
        }
        let cmd = fold(&p.cmd);
        let Some(at) = cmd.find(&needle) else { continue };
        match cmd[at + needle.len()..].chars().next() {
            None => return Some(p.name.clone()),
            Some(c) if c == '/' || c.is_whitespace() || matches!(c, '"' | '\'' | ';' | ':') => return Some(p.name.clone()),
            _ => {}
        }
    }
    None
}

pub fn parse_proc_lines(text: &str) -> Vec<ProcInfo> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| match l.find('\t') {
            Some(i) => ProcInfo { name: l[..i].to_lowercase(), cmd: l[i + 1..].to_owned() },
            None => ProcInfo { name: l.to_lowercase(), cmd: String::new() },
        })
        .collect()
}

pub fn sdk_spots(plat: Plat, home: &str, env: &dyn Fn(&str) -> Option<String>) -> (String, String) {
    let j = |parts: &[&str]| parts.iter().skip(1).fold(parts[0].to_owned(), |acc, p| guard::join(&acc, p, plat));
    let get = |k: &str| env(k).filter(|v| !v.is_empty());
    let local = get("LOCALAPPDATA").unwrap_or_else(|| j(&[home, "AppData", "Local"]));
    let sdk = get("ANDROID_HOME").or_else(|| get("ANDROID_SDK_ROOT")).unwrap_or_else(|| match plat {
        Plat::Win => j(&[&local, "Android", "Sdk"]),
        Plat::Mac => j(&[home, "Library", "Android", "sdk"]),
        Plat::Linux => j(&[home, "Android", "Sdk"]),
    });
    let user = get("ANDROID_USER_HOME").unwrap_or_else(|| get("ANDROID_SDK_HOME").map_or_else(|| j(&[home, ".android"]), |h| j(&[&h, ".android"])));
    let avd = get("ANDROID_AVD_HOME").unwrap_or_else(|| j(&[&user, "avd"]));
    (sdk, avd)
}

pub fn move_suggestions(plat: Plat, home: &str, env: &dyn Fn(&str) -> Option<String>) -> Vec<Suggestion> {
    let j = |parts: &[&str]| parts.iter().skip(1).fold(parts[0].to_owned(), |acc, p| guard::join(&acc, p, plat));
    let get = |k: &str| env(k).filter(|v| !v.is_empty());
    let local = get("LOCALAPPDATA").unwrap_or_else(|| j(&[home, "AppData", "Local"]));
    let (sdk, avd) = sdk_spots(plat, home, env);
    let s = |kind: &'static str, path: String| Suggestion { kind, path, guide: false };
    vec![
        s("gradle", get("GRADLE_USER_HOME").unwrap_or_else(|| j(&[home, ".gradle"]))),
        s("pub", get("PUB_CACHE").unwrap_or_else(|| if plat == Plat::Win { j(&[&local, "Pub", "Cache"]) } else { j(&[home, ".pub-cache"]) })),
        s("avd", avd),
        s("sdk", sdk),
        s("npm", get("npm_config_cache").unwrap_or_else(|| if plat == Plat::Win { j(&[&local, "npm-cache"]) } else { j(&[home, ".npm"]) })),
        Suggestion {
            kind: "docker",
            path: match plat {
                Plat::Win => j(&[&local, "Docker", "wsl"]),
                Plat::Mac => j(&[home, "Library", "Containers", "com.docker.docker"]),
                Plat::Linux => "/var/lib/docker".into(),
            },
            guide: true,
        },
    ]
}
