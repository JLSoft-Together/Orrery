use core_http::origin::is_local_request;
use subtle::ConstantTimeEq;

pub const SUBPROTOCOL_PREFIX: &str = "orrery.e2e.";
pub const PATH: &str = "/e2e";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reject {
    pub status: u16,
    pub reason: &'static str,
}

fn reject(status: u16, reason: &'static str) -> Result<String, Reject> {
    Err(Reject { status, reason })
}

pub fn check_upgrade(path: &str, host: Option<&str>, origin: Option<&str>, protocols: Option<&str>, token: &str) -> Result<String, Reject> {
    if path != PATH {
        return reject(404, "not found");
    }
    if origin.is_some() {
        return reject(403, "origin not allowed");
    }
    if !is_local_request(host, None, &[]) {
        return reject(403, "host not loopback");
    }
    let want = format!("{SUBPROTOCOL_PREFIX}{token}");
    let offered = protocols.unwrap_or("").split(',').map(str::trim);
    for p in offered {
        if p.len() == want.len() && bool::from(p.as_bytes().ct_eq(want.as_bytes())) {
            return Ok(p.to_owned());
        }
    }
    reject(401, "bad token")
}
