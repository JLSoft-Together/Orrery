use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
pub struct FeedAsset {
    pub name: String,
    pub size: f64,
    pub url: String,
    pub sha256: Option<String>,
    pub signature: Option<String>,
}

fn major(version: &str) -> u32 {
    super::semver::parse_version(version).map_or(0, |v| v[0])
}

fn native_name(version: &str, kind: &str, arch: &str) -> Option<String> {
    match kind {
        "nsis" => Some(format!("Orrery_Setup_{version}.exe")),
        "mac" if arch == "arm64" || arch == "x64" => Some(format!("Orrery_{version}_{arch}.dmg")),
        _ => None,
    }
}

pub fn pick_asset(assets: &[FeedAsset], version: &str, kind: &str, arch: &str) -> Option<FeedAsset> {
    let (exact, loose) = match kind {
        "nsis" => (format!("Orrery-Setup-{version}.exe"), r"(?i)^Orrery-Setup-[A-Za-z0-9_.-]+\.exe$".to_string()),
        "portable" => (format!("Orrery-Portable-{version}.exe"), r"(?i)^Orrery-Portable-[A-Za-z0-9_.-]+\.exe$".to_string()),
        "mac" if arch == "arm64" || arch == "x64" => (format!("Orrery-{version}-{arch}.dmg"), format!(r"(?i)^Orrery-[A-Za-z0-9_.-]+-{}\.dmg$", regex::escape(arch))),
        _ => return None,
    };
    if major(version) >= 5 {
        let native = native_name(version, kind, arch);
        return native.and_then(|n| assets.iter().find(|a| a.name == n)).or_else(|| assets.iter().find(|a| a.name == exact)).cloned();
    }
    let re = Regex::new(&loose).ok()?;
    assets.iter().find(|a| a.name == exact).or_else(|| assets.iter().find(|a| re.is_match(&a.name))).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(name: &str) -> FeedAsset {
        FeedAsset { name: name.into(), size: 10.0, url: "https://github.com/x".into(), sha256: None, signature: None }
    }

    #[test]
    fn picks_by_kind_and_arch() {
        let all = [a("Orrery-Setup-2.5.0.exe"), a("Orrery-Portable-2.5.0.exe"), a("Orrery-2.5.0-arm64.dmg"), a("Orrery-2.5.0-x64.dmg")];
        assert_eq!(pick_asset(&all, "2.5.0", "nsis", "x64").unwrap().name, "Orrery-Setup-2.5.0.exe");
        assert_eq!(pick_asset(&all, "2.5.0", "portable", "x64").unwrap().name, "Orrery-Portable-2.5.0.exe");
        assert_eq!(pick_asset(&all, "2.5.0", "mac", "arm64").unwrap().name, "Orrery-2.5.0-arm64.dmg");
        assert_eq!(pick_asset(&all, "2.5.1", "nsis", "x64").unwrap().name, "Orrery-Setup-2.5.0.exe");
        assert!(pick_asset(&all[1..], "2.5.0", "nsis", "x64").is_none());
        assert!(pick_asset(&all, "2.5.0", "mac", "ia32").is_none());
        assert!(pick_asset(&all, "2.5.0", "dev", "x64").is_none());
    }

    #[test]
    fn native_names_win_from_version_5() {
        let all = [
            a("Orrery-Setup-4.2.3.exe"),
            a("Orrery-4.2.3-arm64.dmg"),
            a("Orrery-4.2.3-x64.dmg"),
            a("Orrery_Setup_5.0.0.exe"),
            a("Orrery_5.0.0_arm64.dmg"),
            a("Orrery_5.0.0_x64.dmg"),
            a("Orrery_Preview_Setup_5.0.0.exe"),
            a("Orrery_Preview_5.0.0_arm64.dmg"),
        ];
        assert_eq!(pick_asset(&all, "5.0.0", "nsis", "x64").unwrap().name, "Orrery_Setup_5.0.0.exe");
        assert_eq!(pick_asset(&all, "5.0.0", "mac", "arm64").unwrap().name, "Orrery_5.0.0_arm64.dmg");
        assert_eq!(pick_asset(&all, "5.0.0", "mac", "x64").unwrap().name, "Orrery_5.0.0_x64.dmg");
    }

    #[test]
    fn native_names_are_rejected_when_wrong() {
        let preview = [a("Orrery_Preview_Setup_5.0.0.exe"), a("Orrery_Preview_5.0.0_arm64.dmg")];
        assert!(pick_asset(&preview, "5.0.0", "nsis", "x64").is_none());
        assert!(pick_asset(&preview, "5.0.0", "mac", "arm64").is_none());
        let bridge_only = [a("Orrery-Setup-4.2.3.exe"), a("Orrery-4.2.3-arm64.dmg")];
        assert!(pick_asset(&bridge_only, "5.0.0", "nsis", "x64").is_none());
        assert!(pick_asset(&bridge_only, "5.0.0", "mac", "arm64").is_none());
        let wrong_version = [a("Orrery_Setup_5.0.1.exe"), a("Orrery_5.0.1_arm64.dmg")];
        assert!(pick_asset(&wrong_version, "5.0.0", "nsis", "x64").is_none());
        assert!(pick_asset(&wrong_version, "5.0.0", "mac", "arm64").is_none());
        let wrong_arch = [a("Orrery_5.0.0_arm64.dmg")];
        assert!(pick_asset(&wrong_arch, "5.0.0", "mac", "x64").is_none());
        assert!(pick_asset(&wrong_arch, "5.0.0", "mac", "ia32").is_none());
    }

    #[test]
    fn native_names_are_ignored_below_version_5() {
        let all = [a("Orrery_Setup_4.2.3.exe"), a("Orrery_4.2.3_arm64.dmg")];
        assert!(pick_asset(&all, "4.2.3", "nsis", "x64").is_none());
        assert!(pick_asset(&all, "4.2.3", "mac", "arm64").is_none());
    }
}
