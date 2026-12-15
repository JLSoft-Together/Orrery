use core_remote_proto::pair::QrPayload;
use core_remote_proto::StaticKeypair;

use crate::RemoteError;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QrInfo {
    pub machine: String,
    pub name: String,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub relay: Option<String>,
    pub mkey: Vec<u8>,
    pub exp: u64,
}

#[uniffi::export]
pub fn decode_qr(text: String) -> Result<QrInfo, RemoteError> {
    let qr = QrPayload::decode(&text)?;
    Ok(QrInfo {
        machine: qr.machine.clone(),
        name: qr.name.clone(),
        host: qr.first_lan().map(|a| a.host.clone()),
        port: qr.first_lan().map(|a| a.port),
        relay: qr.relay.clone(),
        mkey: qr.mkey.to_vec(),
        exp: qr.exp,
    })
}

#[uniffi::export]
pub fn generate_static_key() -> Result<Vec<u8>, RemoteError> {
    let key = StaticKeypair::generate()?;
    Ok(key.export_private().to_vec())
}

#[uniffi::export]
pub fn static_public_key(private: Vec<u8>) -> Result<Vec<u8>, RemoteError> {
    let key = StaticKeypair::from_private(&private)?;
    Ok(key.public().to_vec())
}
