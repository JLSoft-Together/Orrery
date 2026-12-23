use std::io::{Read, Write};
use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use blake2::{Blake2b512, Digest};
use ring::digest::{Context, SHA256};
use ring::signature::{UnparsedPublicKey, ED25519};

use super::error::UpdateError;
use crate::channel::Channel;

pub const MAX_PACKAGE_BYTES: u64 = 512 * 1024 * 1024;
const BOX_MARK: &str = "untrusted comment:";
const TRUSTED_MARK: &str = "trusted comment:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PubKey {
    id: [u8; 8],
    key: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    id: [u8; 8],
    sig: [u8; 64],
    trusted: String,
    global: [u8; 64],
}

impl Signature {
    pub fn trusted_file(&self) -> Option<&str> {
        self.trusted.split('\t').find_map(|f| f.strip_prefix("file:"))
    }
}

fn unbox(input: &str, err: UpdateError) -> Result<String, UpdateError> {
    let t = input.trim();
    if t.starts_with(BOX_MARK) {
        return Ok(t.to_owned());
    }
    let raw = STANDARD.decode(t).map_err(|_| err)?;
    String::from_utf8(raw).map_err(|_| err)
}

fn payload_lines(text: &str) -> Vec<&str> {
    text.split('\n').map(|l| l.trim_end_matches('\r')).filter(|l| !l.trim().is_empty()).collect()
}

pub fn parse_pubkey(input: &str) -> Result<PubKey, UpdateError> {
    let text = unbox(input, UpdateError::BadKey)?;
    let lines = payload_lines(&text);
    let body = lines.iter().find(|l| !l.starts_with(BOX_MARK)).ok_or(UpdateError::BadKey)?;
    let raw = STANDARD.decode(body.trim()).map_err(|_| UpdateError::BadKey)?;
    if raw.len() != 42 || &raw[..2] != b"Ed" {
        return Err(UpdateError::BadKey);
    }
    let mut id = [0u8; 8];
    id.copy_from_slice(&raw[2..10]);
    let mut key = [0u8; 32];
    key.copy_from_slice(&raw[10..42]);
    Ok(PubKey { id, key })
}

pub fn parse_signature(input: &str) -> Result<Signature, UpdateError> {
    if input.trim().is_empty() {
        return Err(UpdateError::SignatureMissing);
    }
    let text = unbox(input, UpdateError::BadSignature)?;
    let lines = payload_lines(&text);
    let [first, body, trusted, global] = lines.as_slice() else { return Err(UpdateError::BadSignature) };
    let rest = trusted.strip_prefix(TRUSTED_MARK).ok_or(UpdateError::BadSignature)?;
    let trusted = rest.strip_prefix(' ').unwrap_or(rest);
    if !first.starts_with(BOX_MARK) {
        return Err(UpdateError::BadSignature);
    }
    let raw = STANDARD.decode(body.trim()).map_err(|_| UpdateError::BadSignature)?;
    let g = STANDARD.decode(global.trim()).map_err(|_| UpdateError::BadSignature)?;
    if raw.len() != 74 || g.len() != 64 || &raw[..2] != b"ED" {
        return Err(UpdateError::BadSignature);
    }
    let mut id = [0u8; 8];
    id.copy_from_slice(&raw[2..10]);
    let mut sig = [0u8; 64];
    sig.copy_from_slice(&raw[10..74]);
    let mut global = [0u8; 64];
    global.copy_from_slice(&g);
    Ok(Signature { id, sig, trusted: trusted.to_owned(), global })
}

fn check(pk: &PubKey, sig: &Signature, signed: &[u8]) -> Result<(), UpdateError> {
    if sig.id != pk.id {
        return Err(UpdateError::KeyMismatch);
    }
    let key = UnparsedPublicKey::new(&ED25519, pk.key);
    key.verify(signed, &sig.sig).map_err(|_| UpdateError::BadSignature)?;
    let mut tail = sig.sig.to_vec();
    tail.extend_from_slice(sig.trusted.as_bytes());
    key.verify(&tail, &sig.global).map_err(|_| UpdateError::BadSignature)
}

pub fn verify_bytes(pk: &PubKey, sig: &Signature, data: &[u8]) -> Result<(), UpdateError> {
    check(pk, sig, &Blake2b512::digest(data))
}

pub fn sha256_file(path: &Path) -> Result<String, UpdateError> {
    let mut file = std::fs::File::open(path).map_err(|_| UpdateError::Io)?;
    let mut ctx = Context::new(&SHA256);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|_| UpdateError::Io)?;
        if n == 0 {
            break;
        }
        ctx.update(&buf[..n]);
    }
    Ok(hex(ctx.finish().as_ref()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn normalize_sha(raw: &str) -> Option<String> {
    let t = raw.trim();
    let hex = t.get(..7).filter(|p| p.eq_ignore_ascii_case("sha256:")).and_then(|_| t.get(7..)).unwrap_or(t);
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

#[cfg(unix)]
fn create_private_new(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)
}

#[cfg(not(unix))]
fn create_private_new(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new().write(true).create_new(true).open(path)
}

fn stage_and_hash(src: &Path, dst: &Path) -> Result<(String, [u8; 64]), UpdateError> {
    let mut input = std::fs::File::open(src).map_err(|_| UpdateError::Io)?;
    let mut out = create_private_new(dst).map_err(|_| UpdateError::Io)?;
    let mut sha = Context::new(&SHA256);
    let mut blake = Blake2b512::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = input.read(&mut buf).map_err(|_| UpdateError::Io)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > MAX_PACKAGE_BYTES {
            return Err(UpdateError::TooLarge);
        }
        sha.update(&buf[..n]);
        blake.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|_| UpdateError::Io)?;
    }
    out.sync_all().map_err(|_| UpdateError::Io)?;
    let mut digest = [0u8; 64];
    digest.copy_from_slice(&blake.finalize());
    Ok((hex(sha.finish().as_ref()), digest))
}

fn stage_checked(sha256: Option<&str>, src: &Path, dst: &Path, then: impl FnOnce(&[u8; 64]) -> Result<(), UpdateError>) -> Result<(), UpdateError> {
    let expected = sha256.and_then(normalize_sha).ok_or(UpdateError::ShaMissing)?;
    if std::fs::symlink_metadata(dst).is_ok() {
        return Err(UpdateError::Io);
    }
    let result = stage_and_hash(src, dst).and_then(|(sha, blake)| if sha == expected { then(&blake) } else { Err(UpdateError::ShaMismatch) });
    if result.is_err() {
        let _ = std::fs::remove_file(dst);
    }
    result
}

pub fn verify_and_stage(pubkey: &str, signature: &str, sha256: Option<&str>, src: &Path, expected_name: &str, dst: &Path) -> Result<(), UpdateError> {
    let pk = parse_pubkey(pubkey)?;
    let sig = parse_signature(signature)?;
    stage_checked(sha256, src, dst, |blake| {
        check(&pk, &sig, blake)?;
        if sig.trusted_file() == Some(expected_name) {
            Ok(())
        } else {
            Err(UpdateError::BadName)
        }
    })
}

pub fn stage_sha_only(sha256: Option<&str>, src: &Path, dst: &Path) -> Result<(), UpdateError> {
    stage_checked(sha256, src, dst, |_| Ok(()))
}

pub fn verify_package(pubkey: Option<&str>, signature: &str, sha256: Option<&str>, src: &Path, expected_name: &str, dst: &Path) -> Result<(), UpdateError> {
    match pubkey {
        Some(key) => verify_and_stage(key, signature, sha256, src, expected_name, dst),
        None => stage_sha_only(sha256, src, dst),
    }
}

pub fn choose_key<'a>(channel: Channel, preview: Option<&'a str>, stable: Option<&'a str>, generic: Option<&'a str>) -> Result<&'a str, UpdateError> {
    let specific = match channel {
        Channel::Preview => preview,
        Channel::Stable => stable,
    };
    let pick = |v: Option<&'a str>| v.map(str::trim).filter(|s| !s.is_empty());
    pick(specific).or_else(|| pick(generic)).ok_or(UpdateError::NoKey)
}

pub fn pubkey_for(channel: Channel) -> Result<String, UpdateError> {
    if cfg!(debug_assertions) {
        let env = |name: &str| std::env::var(name).ok();
        let (p, s, g) = (env("ORRERY_UPDATER_PUBKEY_PREVIEW"), env("ORRERY_UPDATER_PUBKEY_STABLE"), env("ORRERY_UPDATER_PUBKEY"));
        if let Ok(k) = choose_key(channel, p.as_deref(), s.as_deref(), g.as_deref()) {
            return Ok(k.to_owned());
        }
    }
    choose_key(channel, option_env!("ORRERY_UPDATER_PUBKEY_PREVIEW"), option_env!("ORRERY_UPDATER_PUBKEY_STABLE"), None).map(str::to_owned)
}
