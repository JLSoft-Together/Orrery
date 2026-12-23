pub struct ExeVersion {
    pub text: String,
    pub parts: [u16; 4],
}

fn json_str(json: &str, key: &str) -> Option<String> {
    let at = json.find(&format!("\"{key}\""))? + key.len() + 2;
    let rest = json[at..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].trim().to_owned()).filter(|s| !s.is_empty())
}

fn quad(text: &str) -> Option<[u16; 4]> {
    let parts: Vec<u16> = text.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    match parts[..] {
        [a, b, c, d] => Some([a, b, c, d]),
        [a, b, c] => Some([a, b, c, 0]),
        _ => None,
    }
}

pub fn from_json(json: &str) -> Option<ExeVersion> {
    let text = json_str(json, "version")?;
    let core = text.split(['-', '+']).next().unwrap_or_default().to_owned();
    let parts = json_str(json, "winFile").and_then(|w| quad(&w)).or_else(|| quad(&core))?;
    Some(ExeVersion { text, parts })
}

pub fn from_cargo(text: &str) -> ExeVersion {
    let core = text.split(['-', '+']).next().unwrap_or_default();
    ExeVersion { text: text.to_owned(), parts: quad(core).unwrap_or([0, 0, 0, 0]) }
}
