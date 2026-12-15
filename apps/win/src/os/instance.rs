pub const COPYDATA_ID: usize = 0x4f52_5257;
const COPYDATA_MAX_BYTES: usize = 8 * 1024;
const ARG_PREFIXES: [&str; 2] = ["agent-monitor://", "orrery://"];
const HIDDEN: &str = "--hidden";

pub fn fnv64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

pub fn hash8(key: &str) -> String {
    format!("{:016x}", fnv64(key.as_bytes()))[..8].to_owned()
}

pub fn mutex_name(key: &str) -> String {
    format!("Local\\orrery-win-{}", hash8(key))
}

pub fn class_name(key: &str) -> String {
    format!("OrreryWinMsg-{}", hash8(key))
}

pub fn filter_args(args: &[String]) -> Vec<String> {
    args.iter().filter(|a| !a.contains('\0') && (a.as_str() == HIDDEN || ARG_PREFIXES.iter().any(|p| a.starts_with(p)))).cloned().collect()
}

pub fn encode_copydata(cwd: &str, args: &[String]) -> Vec<u16> {
    let mut out: Vec<u16> = cwd.replace('\0', "").encode_utf16().collect();
    for a in args.iter().filter(|a| !a.contains('\0')) {
        out.push(0);
        out.extend(a.encode_utf16());
    }
    out
}

pub fn decode_copydata(data: &[u16]) -> Option<(String, Vec<String>)> {
    if data.is_empty() || data.len() * 2 > COPYDATA_MAX_BYTES {
        return None;
    }
    let mut parts = data.split(|u| *u == 0).map(String::from_utf16);
    let cwd = parts.next()?.ok()?;
    if cwd.chars().any(char::is_control) {
        return None;
    }
    let args = parts.collect::<Result<Vec<_>, _>>().ok()?;
    if args.iter().any(|a| a.is_empty() || a.chars().any(char::is_control)) {
        return None;
    }
    Some((cwd, args))
}

pub enum Instance {
    Primary(InstanceGuard),
    Secondary,
}

#[cfg(windows)]
pub struct InstanceGuard {
    _mutex: super::win::single::MutexHandle,
}

#[cfg(not(windows))]
pub struct InstanceGuard;

#[cfg(windows)]
pub fn acquire_instance(key: &str, args: &[String]) -> Instance {
    match super::win::single::acquire(key, args) {
        Some(mutex) => Instance::Primary(InstanceGuard { _mutex: mutex }),
        None => Instance::Secondary,
    }
}

#[cfg(not(windows))]
pub fn acquire_instance(_key: &str, _args: &[String]) -> Instance {
    Instance::Primary(InstanceGuard)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn names_are_stable() {
        assert_eq!(hash8("dev.ccm.monitor").len(), 8);
        assert_eq!(hash8("a"), hash8("a"));
        assert_ne!(hash8("a"), hash8("b"));
        assert!(hash8("x").chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(mutex_name("k"), format!("Local\\orrery-win-{}", hash8("k")));
        assert_eq!(class_name("k"), format!("OrreryWinMsg-{}", hash8("k")));
    }

    #[test]
    fn filter_keeps_links_and_hidden_only() {
        let args = s(&["C:\\orrery.exe", "--hidden", "orrery://session/m/1", "agent-monitor://focus?k=1", "--evil", "http://x", "orrery://a\0b"]);
        assert_eq!(filter_args(&args), s(&["--hidden", "orrery://session/m/1", "agent-monitor://focus?k=1"]));
    }

    #[test]
    fn copydata_round_trip() {
        let args = s(&["orrery://session/m/1", "--hidden"]);
        let data = encode_copydata("C:\\Users\\a", &args);
        assert_eq!(decode_copydata(&data), Some(("C:\\Users\\a".into(), args)));
        assert_eq!(decode_copydata(&encode_copydata("C:\\", &[])), Some(("C:\\".into(), vec![])));
        let wide = encode_copydata("D:\\đường", &s(&["orrery://session/máy/1"]));
        assert_eq!(decode_copydata(&wide).map(|d| d.1), Some(s(&["orrery://session/máy/1"])));
    }

    #[test]
    fn copydata_rejects_malformed() {
        assert_eq!(decode_copydata(&[]), None);
        assert_eq!(decode_copydata(&[0xd800]), None);
        assert_eq!(decode_copydata(&[b'a' as u16, 0, 0, b'b' as u16]), None);
        assert_eq!(decode_copydata(&[b'a' as u16, 0]), None);
        assert_eq!(decode_copydata(&[b'a' as u16, 0, 7]), None);
        let big = vec![b'a' as u16; COPYDATA_MAX_BYTES / 2 + 1];
        assert_eq!(decode_copydata(&big), None);
        let ok = vec![b'a' as u16; COPYDATA_MAX_BYTES / 2];
        assert!(decode_copydata(&ok).is_some());
    }
}
