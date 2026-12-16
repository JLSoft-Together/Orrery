use std::path::Path;

use core_remote_proto::StaticKeypair;
use serde_json::{json, Value};

pub type Devices = Vec<(String, [u8; 32])>;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok()).collect()
}

pub fn load(path: &Path) -> Option<(StaticKeypair, Devices)> {
    let value: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let keys = StaticKeypair::from_private(&unhex(value["private"].as_str()?)?).ok()?;
    let devices = value["devices"]
        .as_array()?
        .iter()
        .filter_map(|d| Some((d[0].as_str()?.to_owned(), unhex(d[1].as_str()?)?.try_into().ok()?)))
        .collect();
    Some((keys, devices))
}

pub fn save(path: &Path, keys: &StaticKeypair, devices: &Devices) {
    let list: Vec<Value> = devices.iter().map(|(id, key)| json!([id, hex(key)])).collect();
    let body = json!({"private": hex(&*keys.export_private()), "devices": list});
    let _ = std::fs::write(path, body.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trips() {
        assert_eq!(unhex(&hex(&[0, 1, 254, 255])).unwrap(), vec![0, 1, 254, 255]);
        assert!(unhex("abc").is_none());
    }

    #[test]
    fn state_round_trips_keys_and_devices() {
        let path = std::env::temp_dir().join("orrery-gw-state-test.json");
        let keys = StaticKeypair::generate().unwrap();
        save(&path, &keys, &vec![("dev1".into(), [7u8; 32])]);
        let (loaded, devices) = load(&path).unwrap();
        assert_eq!(loaded.public(), keys.public());
        assert_eq!(devices, vec![("dev1".to_string(), [7u8; 32])]);
        let _ = std::fs::remove_file(path);
    }
}
