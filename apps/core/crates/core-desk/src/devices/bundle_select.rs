use super::bundle::BundleError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Role {
    Base,
    Feature,
    Abi(String),
    Density(String),
    Lang,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub entry: String,
    pub role: Role,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub sdk: u32,
    pub abis: Vec<String>,
    pub density: u32,
}

pub const ABIS: [&str; 8] = ["arm64_v8a", "armeabi_v7a", "armeabi", "x86_64", "x86", "riscv64", "mips64", "mips"];

pub fn norm_abi(s: &str) -> String {
    s.trim().to_ascii_lowercase().replace('-', "_")
}

pub fn density_value(name: &str) -> Option<u32> {
    match name {
        "ldpi" => Some(120),
        "mdpi" => Some(160),
        "tvdpi" => Some(213),
        "hdpi" => Some(240),
        "xhdpi" => Some(320),
        "xxhdpi" => Some(480),
        "xxxhdpi" => Some(640),
        other => other.strip_suffix("dpi").and_then(|n| n.parse().ok()),
    }
}

pub fn file_name(entry: &str) -> &str {
    entry.rsplit('/').next().unwrap_or(entry)
}

pub fn classify(name: &str) -> Role {
    let stem = name.strip_suffix(".apk").unwrap_or(name);
    let lower = stem.to_ascii_lowercase();
    let token = if let Some(i) = lower.rfind("config.") {
        &lower[i + 7..]
    } else if let Some(rest) = lower.strip_prefix("base-") {
        rest
    } else {
        return if lower == "base" { Role::Base } else { Role::Feature };
    };
    let abi = norm_abi(token);
    if ABIS.contains(&abi.as_str()) {
        return Role::Abi(abi);
    }
    if token == "nodpi" || token == "anydpi" || density_value(token).is_some() {
        return Role::Density(token.to_string());
    }
    if token == "master" {
        return Role::Base;
    }
    let mut pieces = token.split(['_', '-']);
    let first = pieces.next().unwrap_or("");
    if (2..=3).contains(&first.len()) && first.bytes().all(|b| b.is_ascii_lowercase()) && pieces.all(|p| !p.is_empty() && p.len() <= 8) {
        return Role::Lang;
    }
    Role::Feature
}

pub fn select(parts: Vec<Part>, profile: &Profile) -> Result<Vec<Part>, BundleError> {
    let has_abi = |a: &str| parts.iter().any(|p| matches!(&p.role, Role::Abi(x) if x == a));
    let abi = profile.abis.iter().map(|a| norm_abi(a)).find(|a| has_abi(a));
    if abi.is_none() && parts.iter().any(|p| matches!(p.role, Role::Abi(_))) {
        return Err(BundleError::Abi);
    }
    let want = i64::from(profile.density);
    let density = parts
        .iter()
        .filter_map(|p| match &p.role {
            Role::Density(d) => density_value(d).map(|v| ((i64::from(v) - want).abs(), -i64::from(v), d.clone())),
            _ => None,
        })
        .min()
        .map(|(_, _, d)| d);
    let mut out: Vec<Part> = parts
        .into_iter()
        .filter(|p| match &p.role {
            Role::Base | Role::Feature | Role::Lang => true,
            Role::Abi(a) => abi.as_ref() == Some(a),
            Role::Density(d) => density_value(d).is_none() || density.as_ref() == Some(d),
        })
        .collect();
    out.sort_by_key(|p| match p.role {
        Role::Base => 0,
        Role::Feature => 1,
        _ => 2,
    });
    match out.iter().filter(|p| p.role == Role::Base).count() {
        1 => Ok(out),
        0 => Err(BundleError::NoSplit),
        _ => Err(BundleError::Bad),
    }
}
