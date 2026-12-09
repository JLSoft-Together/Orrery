use crate::os;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Sample {
    pub private_bytes: u64,
    pub ws_bytes: u64,
    pub cpu_ns: u64,
    pub threads: Option<u32>,
    pub handles: Option<u32>,
    pub fds: Option<u32>,
}

impl Sample {
    pub fn private_mb(&self) -> f64 {
        self.private_bytes as f64 / (1024.0 * 1024.0)
    }

    pub fn ws_mb(&self) -> f64 {
        self.ws_bytes as f64 / (1024.0 * 1024.0)
    }
}

pub fn sample_pid(pid: u32) -> Option<Sample> {
    os::sample_pid(pid)
}

pub fn sample_self() -> Option<Sample> {
    sample_pid(std::process::id())
}
