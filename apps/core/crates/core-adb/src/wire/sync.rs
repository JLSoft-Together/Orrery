use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::AdbError;
use crate::wire::AdbServer;

pub const SYNC_DATA_MAX: usize = 64 * 1024;
const ACK_TIMEOUT: Duration = Duration::from_secs(60);
const FAIL_MAX: usize = 64 * 1024;

async fn fail_message(s: &mut TcpStream) -> Result<String, AdbError> {
    let n = s.read_u32_le().await? as usize;
    if n > FAIL_MAX {
        return Err(AdbError::Protocol(format!("FAIL message too long: {n}")));
    }
    let mut b = vec![0u8; n];
    s.read_exact(&mut b).await?;
    Ok(String::from_utf8_lossy(&b).into_owned())
}

async fn request(s: &mut TcpStream, id: &[u8; 4], arg: &[u8]) -> Result<(), AdbError> {
    let mut b = Vec::with_capacity(8 + arg.len());
    b.extend_from_slice(id);
    b.extend_from_slice(&(arg.len() as u32).to_le_bytes());
    b.extend_from_slice(arg);
    s.write_all(&b).await?;
    Ok(())
}

pub async fn push(server: &AdbServer, serial: &str, data: &[u8], remote: &str, mode: u32, mtime: u32) -> Result<(), AdbError> {
    let mut s = server.device_service(serial, "sync:").await?;
    request(&mut s, b"SEND", format!("{remote},{mode}").as_bytes()).await?;
    for chunk in data.chunks(SYNC_DATA_MAX) {
        request(&mut s, b"DATA", chunk).await?;
    }
    let mut done = [0u8; 8];
    done[..4].copy_from_slice(b"DONE");
    done[4..].copy_from_slice(&mtime.to_le_bytes());
    s.write_all(&done).await?;
    let mut id = [0u8; 4];
    match tokio::time::timeout(ACK_TIMEOUT, s.read_exact(&mut id)).await {
        Ok(r) => r?,
        Err(_) => return Err(AdbError::Timeout("push ack".into())),
    };
    match &id {
        b"OKAY" => Ok(()),
        b"FAIL" => Err(AdbError::Fail(format!("push {remote}: {}", fail_message(&mut s).await?))),
        _ => Err(AdbError::Protocol(format!("SEND reply {id:?}"))),
    }
}
