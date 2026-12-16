pub const TAG: &str = "[win]";

pub fn format(msg: &str) -> String {
    format!("{TAG} {msg}")
}

pub fn line(msg: &str) {
    eprintln!("{}", format(msg));
}

pub fn start(version: &str, channel: &str, pid: u32) {
    line(&format!("start Orrery {version} channel {channel} pid {pid}"));
}
