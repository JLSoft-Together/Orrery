const SECRET_DIRS: [&str; 3] = [".ssh", ".aws", ".gnupg"];
const SECRET_EXACT: [&str; 7] = [".envrc", ".npmrc", ".netrc", ".pypirc", "key.properties", "local.properties", "google-services.json"];
const SECRET_EXT: [&str; 13] = [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore", ".mobileprovision", ".secret", ".secrets", ".gpg", ".asc", ".kdbx", ".secrets"];

fn parts(path: &str) -> Vec<&str> {
    path.split(['\\', '/']).filter(|s| !s.is_empty()).collect()
}

fn no_end(s: &str) -> bool {
    !s.chars().any(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
}

fn secret_name(name: &str) -> bool {
    let n = name.to_lowercase();
    if n == ".env" || (n.starts_with(".env.") && no_end(&n)) {
        return true;
    }
    if SECRET_EXACT.contains(&n.as_str()) || n == "googleservice-info.plist" {
        return true;
    }
    if ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].iter().any(|p| n == *p || n.strip_prefix(p) == Some(".pub")) {
        return true;
    }
    for base in ["credentials", "secrets", "secret"] {
        if n == base || (n.strip_prefix(base).is_some_and(|r| r.starts_with('.')) && no_end(&n)) {
            return true;
        }
    }
    SECRET_EXT.iter().any(|e| n.ends_with(e)) && no_end(&n)
}

pub fn is_secret_path(path: &str) -> bool {
    let segs = parts(path);
    let name = segs.last().copied().unwrap_or("");
    let template = matches!(name.to_lowercase().strip_prefix(".env.").unwrap_or(""), "example" | "sample" | "template");
    if secret_name(name) && !template {
        return true;
    }
    segs.iter().take(segs.len().saturating_sub(1)).any(|s| SECRET_DIRS.contains(&s.to_lowercase().as_str()))
}
