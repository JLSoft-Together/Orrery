use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::AdbError;

pub mod sync;

pub const DEFAULT_ADB_PORT: u16 = 5037;
pub const PORT_ENV: &str = "ANDROID_ADB_SERVER_PORT";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const QUERY_TIMEOUT: Duration = Duration::from_secs(8);
const RC_MARK: &str = "__orrery_rc=";
const SHELL_OUTPUT_MAX: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellOutput {
    pub stdout: String,
    pub exit_code: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdbServer {
    addr: String,
}

impl Default for AdbServer {
    fn default() -> Self {
        Self::new(port_from(std::env::var(PORT_ENV).ok().as_deref()))
    }
}

pub fn port_from(value: Option<&str>) -> u16 {
    value.and_then(|v| v.trim().parse().ok()).filter(|p| *p != 0).unwrap_or(DEFAULT_ADB_PORT)
}

async fn read_status(s: &mut TcpStream) -> Result<(), AdbError> {
    let mut st = [0u8; 4];
    s.read_exact(&mut st).await?;
    match &st {
        b"OKAY" => Ok(()),
        b"FAIL" => Err(map_fail(read_hex_string(s).await?)),
        other => Err(AdbError::Protocol(format!("unexpected status {:?}", String::from_utf8_lossy(other)))),
    }
}

fn map_fail(msg: String) -> AdbError {
    if msg.starts_with("device '") && msg.ends_with("not found") {
        let serial = msg.trim_start_matches("device '").split('\'').next().unwrap_or("").to_string();
        return AdbError::NoDevice(serial);
    }
    if msg.contains("more than one device") {
        return AdbError::Fail(format!("duplicate serial: two devices share one serial, unplug one ({msg})"));
    }
    AdbError::Fail(msg)
}

async fn read_hex_string(s: &mut TcpStream) -> Result<String, AdbError> {
    let mut len = [0u8; 4];
    s.read_exact(&mut len).await?;
    let text = std::str::from_utf8(&len).map_err(|e| AdbError::Protocol(e.to_string()))?;
    let n = usize::from_str_radix(text, 16).map_err(|e| AdbError::Protocol(format!("bad length {text:?}: {e}")))?;
    let mut buf = vec![0u8; n];
    s.read_exact(&mut buf).await?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

async fn host_request(s: &mut TcpStream, cmd: &str) -> Result<(), AdbError> {
    let len = u16::try_from(cmd.len()).map_err(|_| AdbError::Protocol("request too long".into()))?;
    s.write_all(format!("{len:04x}").as_bytes()).await?;
    s.write_all(cmd.as_bytes()).await?;
    read_status(s).await
}

async fn with_timeout<T>(d: Duration, what: &str, f: impl std::future::Future<Output = Result<T, AdbError>>) -> Result<T, AdbError> {
    match tokio::time::timeout(d, f).await {
        Ok(r) => r,
        Err(_) => Err(AdbError::Timeout(what.to_string())),
    }
}

fn label(service: &str) -> &str {
    service.split(':').next().unwrap_or("service")
}

impl AdbServer {
    pub fn new(port: u16) -> Self {
        Self::at(format!("127.0.0.1:{port}"))
    }

    pub fn at(addr: impl Into<String>) -> Self {
        Self { addr: addr.into() }
    }

    pub fn addr(&self) -> &str {
        &self.addr
    }

    pub async fn connect(&self) -> Result<TcpStream, AdbError> {
        let s = match tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(&self.addr)).await {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => return Err(AdbError::ServerDown(e.to_string())),
            Err(_) => return Err(AdbError::Timeout(format!("connect {}", self.addr))),
        };
        s.set_nodelay(true)?;
        Ok(s)
    }

    pub async fn query(&self, cmd: &str) -> Result<String, AdbError> {
        with_timeout(QUERY_TIMEOUT, label(cmd), async {
            let mut s = self.connect().await?;
            host_request(&mut s, cmd).await?;
            read_hex_string(&mut s).await
        })
        .await
    }

    pub async fn device_service(&self, serial: &str, service: &str) -> Result<TcpStream, AdbError> {
        let mut s = self.connect().await?;
        with_timeout(QUERY_TIMEOUT, label(service), async {
            host_request(&mut s, &format!("host:transport:{serial}")).await?;
            host_request(&mut s, service).await
        })
        .await?;
        Ok(s)
    }

    pub async fn features(&self, serial: &str) -> Result<Vec<String>, AdbError> {
        let r = self.query(&format!("host-serial:{serial}:features")).await?;
        Ok(r.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
    }

    pub async fn shell(&self, serial: &str, cmd: &str, timeout: Duration) -> Result<ShellOutput, AdbError> {
        let v2 = self.features(serial).await?.iter().any(|x| x == "shell_v2");
        with_timeout(timeout, "shell", async {
            if v2 {
                let mut s = self.device_service(serial, &format!("shell,v2,raw:{cmd}")).await?;
                read_shell_v2(&mut s).await
            } else {
                let mut s = self.device_service(serial, &format!("shell:({cmd}); echo {RC_MARK}$?")).await?;
                let mut out = Vec::new();
                (&mut s).take(SHELL_OUTPUT_MAX as u64).read_to_end(&mut out).await?;
                Ok(split_rc(&String::from_utf8_lossy(&out)))
            }
        })
        .await
    }
}

fn split_rc(text: &str) -> ShellOutput {
    match text.rfind(RC_MARK) {
        Some(i) => {
            let exit_code = text[i + RC_MARK.len()..].trim().parse().unwrap_or(-1);
            ShellOutput { stdout: text[..i].to_string(), exit_code }
        }
        None => ShellOutput { stdout: text.to_string(), exit_code: -1 },
    }
}

async fn read_shell_v2(s: &mut TcpStream) -> Result<ShellOutput, AdbError> {
    let mut stdout = Vec::new();
    loop {
        let mut id = [0u8; 1];
        if s.read_exact(&mut id).await.is_err() {
            return Err(AdbError::Io("shell closed without exit".into()));
        }
        let len = s.read_u32_le().await? as usize;
        if len > SHELL_OUTPUT_MAX || stdout.len() + len > SHELL_OUTPUT_MAX {
            return Err(AdbError::Protocol("shell output too large".into()));
        }
        let mut data = vec![0u8; len];
        s.read_exact(&mut data).await?;
        match id[0] {
            1 => stdout.extend_from_slice(&data),
            3 => {
                let exit_code = i32::from(data.first().copied().unwrap_or(0));
                return Ok(ShellOutput { stdout: String::from_utf8_lossy(&stdout).into_owned(), exit_code });
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_rc_parses_marker() {
        assert_eq!(split_rc("hello\n__orrery_rc=0\n"), ShellOutput { stdout: "hello\n".into(), exit_code: 0 });
        assert_eq!(split_rc("__orrery_rc=1\n").exit_code, 1);
        assert_eq!(split_rc("no marker").exit_code, -1);
    }

    #[test]
    fn port_env_is_respected() {
        assert_eq!(port_from(None), 5037);
        assert_eq!(port_from(Some(" 6000 ")), 6000);
        assert_eq!(port_from(Some("0")), 5037);
        assert_eq!(port_from(Some("abc")), 5037);
        assert_eq!(AdbServer::new(6000).addr(), "127.0.0.1:6000");
    }

    #[test]
    fn fail_messages_are_classified() {
        assert_eq!(map_fail("device 'abc' not found".into()), AdbError::NoDevice("abc".into()));
        assert!(matches!(map_fail("more than one device/emulator".into()), AdbError::Fail(m) if m.starts_with("duplicate serial")));
        assert_eq!(label("shell,v2,raw:--token x"), "shell,v2,raw");
    }
}
