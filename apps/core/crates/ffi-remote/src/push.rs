use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use core_remote_proto::StaticKeypair;
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

pub const PUSH_SEAL_DOMAIN: &[u8] = b"orrery-push/2";
pub const PUSH_SEAL_MAX: usize = 4096;
const KEY_LEN: usize = 32;
const TAG_LEN: usize = 16;
const AEAD_KEY_LEN: usize = 32;
const OKM_LEN: usize = AEAD_KEY_LEN + 12;

fn info(machine: &str) -> Vec<u8> {
    [PUSH_SEAL_DOMAIN, b"\0", machine.as_bytes()].concat()
}

fn aad(machine: &str, kind: &str) -> Vec<u8> {
    [PUSH_SEAL_DOMAIN, b"\0", machine.as_bytes(), b"\0", kind.as_bytes()].concat()
}

pub(crate) fn okm(private: &[u8], ephemeral: &[u8], desktop: &[u8], machine: &str) -> Option<Zeroizing<[u8; OKM_LEN]>> {
    if desktop.len() != KEY_LEN || ephemeral.len() != KEY_LEN {
        return None;
    }
    let me = StaticKeypair::from_private(private).ok()?;
    let shared = me.agree(ephemeral).ok()?;
    let fixed = me.agree(desktop).ok()?;
    let salt = [ephemeral, &me.public()[..], desktop].concat();
    let ikm = Zeroizing::new([&shared[..], &fixed[..]].concat());
    let mut out = Zeroizing::new([0u8; OKM_LEN]);
    Hkdf::<Sha256>::new(Some(&salt), &ikm).expand(&info(machine), &mut out[..]).ok()?;
    Some(out)
}

#[uniffi::export]
pub fn push_open(private: Vec<u8>, desktop: Vec<u8>, machine: String, kind: String, sealed: String) -> Option<Vec<u8>> {
    if private.len() != KEY_LEN || sealed.len() > PUSH_SEAL_MAX {
        return None;
    }
    let raw = URL_SAFE_NO_PAD.decode(sealed.trim_end_matches('=').as_bytes()).ok()?;
    if raw.len() < KEY_LEN + TAG_LEN {
        return None;
    }
    let (ephemeral, body) = raw.split_at(KEY_LEN);
    let okm = okm(&private, ephemeral, &desktop, &machine)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&okm[..AEAD_KEY_LEN]));
    let aad = aad(&machine, &kind);
    cipher.decrypt(Nonce::from_slice(&okm[AEAD_KEY_LEN..]), Payload { msg: body, aad: &aad }).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
    }

    fn fixture() -> serde_json::Value {
        serde_json::from_str(include_str!("../tests/push_seal_v2.json")).unwrap()
    }

    #[test]
    fn okm_matches_the_shared_fixture() {
        let f = fixture();
        let s = |k: &str| f[k].as_str().unwrap().to_owned();
        let got = okm(&hex(&s("devicePrivate")), &hex(&s("ephemeralPublic")), &hex(&s("desktopPublic")), &s("machine")).unwrap();
        assert_eq!(got.to_vec(), hex(&s("okm")));
    }

    #[test]
    fn push_open_returns_the_fixture_plain_text() {
        let f = fixture();
        let s = |k: &str| f[k].as_str().unwrap().to_owned();
        let plain = push_open(hex(&s("devicePrivate")), hex(&s("desktopPublic")), s("machine"), s("kind"), s("e")).unwrap();
        assert_eq!(String::from_utf8(plain).unwrap().trim_end(), s("plain"));
    }

    #[test]
    fn push_open_rejects_a_wrong_kind() {
        let f = fixture();
        let s = |k: &str| f[k].as_str().unwrap().to_owned();
        assert!(push_open(hex(&s("devicePrivate")), hex(&s("desktopPublic")), s("machine"), "done".into(), s("e")).is_none());
    }
}
