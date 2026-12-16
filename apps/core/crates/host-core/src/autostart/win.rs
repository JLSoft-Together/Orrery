use core_instance::compat::HIDDEN_ARG;

pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const APPROVED_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approval {
    Unset,
    Enabled,
    Disabled,
}

pub fn run_value(exe: &str) -> Option<String> {
    let exe = exe.trim();
    if exe.is_empty() || exe.contains('"') || exe.chars().any(char::is_control) {
        return None;
    }
    Some(format!("\"{exe}\" {HIDDEN_ARG}"))
}

pub fn parse_run_value(value: &str) -> Option<(String, Vec<String>)> {
    let v = value.trim();
    let (exe, rest) = match v.strip_prefix('"') {
        Some(q) => {
            let end = q.find('"')?;
            (&q[..end], &q[end + 1..])
        }
        None => match v.split_once(' ') {
            Some((a, b)) => (a, b),
            None => (v, ""),
        },
    };
    if exe.is_empty() {
        return None;
    }
    Some((exe.to_owned(), rest.split_whitespace().map(str::to_owned).collect()))
}

pub fn approved_state(bytes: Option<&[u8]>) -> Approval {
    match bytes.and_then(|b| b.first()) {
        None => Approval::Unset,
        Some(b) if b & 1 == 1 => Approval::Disabled,
        Some(_) => Approval::Enabled,
    }
}

pub fn approved_bytes(enabled: bool, filetime: u64) -> [u8; 12] {
    let mut out = [0u8; 12];
    if enabled {
        out[0] = 2;
    } else {
        out[0] = 3;
        out[4..].copy_from_slice(&filetime.to_le_bytes());
    }
    out
}

pub fn state_from_registry(run: Option<&str>, approved: Option<&[u8]>, exe: &str) -> super::State {
    let Some(value) = run else { return super::State::Off };
    if approved_state(approved) == Approval::Disabled {
        return super::State::Off;
    }
    match parse_run_value(value) {
        Some((p, _)) if p.eq_ignore_ascii_case(exe) => super::State::On,
        Some((p, _)) => super::State::OnOther(p),
        None => super::State::Off,
    }
}

pub fn installer_may_rewrite(run: Option<&str>, approved: Option<&[u8]>, own_install_dirs: &[&str]) -> bool {
    if approved_state(approved) == Approval::Disabled {
        return false;
    }
    let Some((exe, _)) = run.and_then(parse_run_value) else { return false };
    let exe = exe.replace('/', "\\").to_ascii_lowercase();
    own_install_dirs.iter().any(|d| {
        let d = d.replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
        exe.strip_prefix(&d).is_some_and(|rest| rest.starts_with('\\'))
    })
}
