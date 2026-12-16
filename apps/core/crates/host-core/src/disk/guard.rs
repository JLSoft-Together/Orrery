use std::path::Path;

mod path;
pub use path::*;
mod rules;
pub use rules::*;
mod canon;
pub use canon::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plat {
    Win,
    Mac,
    Linux,
}

impl Plat {
    pub fn host() -> Plat {
        if cfg!(windows) {
            Plat::Win
        } else if cfg!(target_os = "macos") {
            Plat::Mac
        } else {
            Plat::Linux
        }
    }

    fn sep(self) -> char {
        if self == Plat::Win {
            '\\'
        } else {
            '/'
        }
    }
}

pub const MAX_PATH_CHARS: usize = 32_000;

const WIN_SUBTREE: [&str; 6] = ["Windows", "$Recycle.Bin", "System Volume Information", "Recovery", "Boot", "$WinREAgent"];
const WIN_SELF: [&str; 5] = ["Program Files", "Program Files (x86)", "ProgramData", "Users", "PerfLogs"];
const MAC_SUBTREE: [&str; 9] = ["/System", "/usr", "/bin", "/sbin", "/etc", "/private", "/dev", "/cores", "/Library/Apple"];
const MAC_SELF: [&str; 7] = ["/Library", "/Applications", "/Users", "/Volumes", "/opt", "/var", "/tmp"];
const UNIX_SUBTREE: [&str; 14] = ["/usr", "/bin", "/sbin", "/etc", "/boot", "/proc", "/sys", "/dev", "/lib", "/lib32", "/lib64", "/libx32", "/run", "/snap"];
const UNIX_SELF: [&str; 8] = ["/home", "/root", "/opt", "/var", "/tmp", "/srv", "/mnt", "/media"];
const HOME_SELF_WIN: [&str; 5] = ["AppData", "AppData\\Roaming", "AppData\\Local", "AppData\\LocalLow", ".config"];
const HOME_SELF_MAC: [&str; 2] = ["Library", ".config"];
const HOME_SELF_UNIX: [&str; 3] = [".config", ".local", ".local/share"];
const HOME_TREE_WIN: [&str; 2] = [".ssh", ".gnupg"];
const HOME_TREE_MAC: [&str; 5] = [".ssh", ".gnupg", "Library/Mobile Documents", "Library/CloudStorage", "Library/Keychains"];
const HOME_TREE_UNIX: [&str; 2] = [".ssh", ".gnupg"];

#[derive(Clone, Debug, Default)]
pub struct GuardContext {
    pub home: String,
    pub keep: Vec<String>,
    pub roots: Vec<String>,
    pub volumes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canonical {
    pub path: String,
    pub link: bool,
    pub missing: bool,
}

fn is_sep(c: char) -> bool {
    c == '\\' || c == '/'
}

fn drive_at(b: &[u8]) -> bool {
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

pub fn is_absolute(p: &str, plat: Plat) -> bool {
    if p.is_empty() || p.chars().count() > MAX_PATH_CHARS || p.contains('\0') {
        return false;
    }
    if plat != Plat::Win {
        return p.starts_with('/');
    }
    let b = p.as_bytes();
    if drive_at(b) && b.len() >= 3 && (b[2] == b'\\' || b[2] == b'/') {
        return true;
    }
    let chars: Vec<char> = p.chars().collect();
    if chars.len() < 2 || !is_sep(chars[0]) || !is_sep(chars[1]) {
        return false;
    }
    let rest = &chars[2..];
    let Some(&first) = rest.first() else { return false };
    if is_sep(first) || first == '?' || first == '.' {
        return false;
    }
    let Some(i) = rest.iter().position(|c| is_sep(*c)) else { return false };
    rest.get(i + 1).is_some_and(|c| !is_sep(*c))
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
