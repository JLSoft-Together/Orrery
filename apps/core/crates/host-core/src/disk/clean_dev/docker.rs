use super::*;

pub type Simctl = Box<dyn Fn(&[String]) -> Option<String> + Send + Sync>;
pub type Runner = Box<dyn Fn(&[String], Duration) -> RunOut + Send + Sync>;

pub struct DockerDeps {
    pub run: Runner,
}

pub fn docker_deps(fake: Option<String>) -> DockerDeps {
    match fake {
        Some(script) => DockerDeps {
            run: Box::new(move |args: &[String], t: Duration| {
                let mut all = vec![script.clone()];
                all.extend(args.iter().cloned());
                run("node", &all, t)
            }),
        },
        None => DockerDeps { run: Box::new(|args: &[String], t: Duration| run("docker", args, t)) },
    }
}

pub const DOCKER_KINDS: [&str; 4] = ["images", "containers", "volumes", "buildCache"];

pub fn docker_prune(kind: &str) -> Option<&'static [&'static str]> {
    match kind {
        "images" => Some(&["image", "prune", "-a", "-f"]),
        "containers" => Some(&["container", "prune", "-f"]),
        "volumes" => Some(&["volume", "prune", "-f"]),
        "buildCache" => Some(&["builder", "prune", "-f"]),
        _ => None,
    }
}

pub fn docker_bytes(v: &Value) -> u64 {
    let Some(s) = v.as_str() else { return 0 };
    let s = s.trim_start();
    let num: String = s.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let unit: String = s[num.len()..].trim_start().chars().take_while(char::is_ascii_alphabetic).collect();
    let Ok(n) = num.parse::<f64>() else { return 0 };
    let mul = match unit.to_lowercase().as_str() {
        "" | "b" => 1.0,
        "kb" => 1e3,
        "mb" => 1e6,
        "gb" => 1e9,
        "tb" => 1e12,
        "kib" => 1024.0,
        "mib" => 1024f64.powi(2),
        "gib" => 1024f64.powi(3),
        "tib" => 1024f64.powi(4),
        _ => 0.0,
    };
    (n * mul).round() as u64
}

#[derive(Debug, Clone, PartialEq)]
pub struct DockerRow {
    pub kind: &'static str,
    pub total: u64,
    pub active: u64,
    pub size: u64,
    pub reclaimable: u64,
}

pub(super) fn count(v: &Value) -> u64 {
    match v {
        Value::Number(n) => n.as_f64().filter(|f| *f >= 0.0).map_or(0, |f| f as u64),
        Value::String(s) => s.trim().parse::<f64>().ok().filter(|f| *f >= 0.0).map_or(0, |f| f as u64),
        _ => 0,
    }
}

pub fn parse_docker_df(stdout: &str) -> Vec<DockerRow> {
    let mut out = Vec::new();
    for line in stdout.lines() {
        let s = line.trim();
        if !s.starts_with('{') {
            continue;
        }
        let Ok(o) = serde_json::from_str::<Value>(s) else { continue };
        let kind = match o["Type"].as_str().unwrap_or("").to_lowercase().as_str() {
            "images" => "images",
            "containers" => "containers",
            "local volumes" => "volumes",
            "build cache" => "buildCache",
            _ => continue,
        };
        out.push(DockerRow { kind, total: count(&o["TotalCount"]), active: count(&o["Active"]), size: docker_bytes(&o["Size"]), reclaimable: docker_bytes(&o["Reclaimable"]) });
    }
    out
}

pub(super) fn strs(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

pub fn docker_probe(d: &DockerDeps) -> Option<&'static str> {
    let r = (d.run)(&strs(&["info", "--format", "{{.ServerVersion}}"]), DOCKER_PROBE);
    if r.ok && !r.stdout.trim().is_empty() {
        return None;
    }
    match r.code.as_deref() {
        Some("ENOENT") => Some("noCli"),
        Some("ETIMEDOUT") => Some("timeout"),
        _ => Some("noDaemon"),
    }
}

pub fn docker_rows(d: &DockerDeps) -> Option<Vec<DockerRow>> {
    let r = (d.run)(&strs(&["system", "df", "--format", "{{json .}}"]), DOCKER_DF);
    r.ok.then(|| parse_docker_df(&r.stdout))
}

pub fn scan_docker(ctx: &Ctx) {
    let Some(d) = ctx.docker else { return };
    if let Some(note) = docker_probe(d) {
        ctx.set_note(note);
        return;
    }
    let Some(rows) = docker_rows(d) else {
        ctx.set_note("noDaemon");
        return;
    };
    for kind in DOCKER_KINDS {
        let Some(row) = rows.iter().find(|r| r.kind == kind) else { continue };
        let prune = docker_prune(kind).unwrap_or(&[]);
        let mut it = Item::new(&format!("docker:{kind}"), row.reclaimable, "dev", "docker").kind(kind);
        it.action = Some("command");
        it.files = Some(row.total.saturating_sub(row.active));
        it.detail = Some(format!("{}/{}", row.total, row.active));
        it.restore = Some(format!("docker {}", prune.iter().filter(|a| **a != "-f").copied().collect::<Vec<_>>().join(" ")));
        if kind == "volumes" {
            it.warn = true;
            it.hold = true;
        }
        ctx.emit(it);
    }
}
