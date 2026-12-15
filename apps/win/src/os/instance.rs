pub fn fnv64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

pub fn class_name(key: &str) -> String {
    format!("OrreryWinMsg-{}", core_instance::hash8_of(key, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_name_is_stable_per_key() {
        assert_eq!(class_name("a"), class_name("A"));
        assert_ne!(class_name("a"), class_name("b"));
        assert!(class_name("dev.ccm.monitor|C:\\d").starts_with("OrreryWinMsg-"));
        assert_eq!(class_name("k").len(), "OrreryWinMsg-".len() + 8);
    }
}
