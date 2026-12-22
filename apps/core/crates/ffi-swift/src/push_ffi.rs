use std::io::Read;
use std::path::Path;

use serde_json::{json, Value};

use crate::error::OrreryError;
use crate::handle::CoreHandle;

const FILE_MAX: u64 = 100 * 1024;
const SETUP: &str = "ccm:remote-push-setup";

fn read_push_file(path: &str) -> Result<String, &'static str> {
    let path = Path::new(path);
    if !std::fs::metadata(path).map_err(|_| "file_missing")?.is_file() {
        return Err("file_missing");
    }
    let mut text = String::new();
    std::fs::File::open(path).map_err(|_| "file_missing")?.take(FILE_MAX + 1).read_to_string(&mut text).map_err(|_| "bad_json")?;
    if text.len() as u64 > FILE_MAX {
        return Err("file_too_big");
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(_)) => Ok(text),
        _ => Err("bad_json"),
    }
}

fn setup_args(google_services: &str, service_account: &str) -> Result<Value, &'static str> {
    let google = read_push_file(google_services)?;
    let account = read_push_file(service_account)?;
    Ok(json!([{ "googleServices": google, "serviceAccount": account }]))
}

#[uniffi::export]
impl CoreHandle {
    pub fn push_setup_files(&self, page: String, google_services: String, service_account: String) -> Result<String, OrreryError> {
        match setup_args(&google_services, &service_account) {
            Ok(args) => self.dispatch_checked(&page, SETUP, &args.to_string(), None),
            Err(code) => Ok(json!({ "ok": false, "error": code }).to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temp(std::path::PathBuf);

    impl Temp {
        fn new(name: &str) -> Temp {
            let dir = std::env::temp_dir().join(format!("orrery-push-ffi-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Temp(dir)
        }

        fn file(&self, name: &str, body: &str) -> String {
            let path = self.0.join(name);
            std::fs::write(&path, body).unwrap();
            path.to_string_lossy().into_owned()
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn both_files_become_the_setup_arguments() {
        let t = Temp::new("ok");
        let (a, b) = (t.file("a.json", r#"{"fake":1}"#), t.file("b.json", r#"{"fake":2}"#));
        assert_eq!(setup_args(&a, &b).unwrap(), json!([{ "googleServices": r#"{"fake":1}"#, "serviceAccount": r#"{"fake":2}"# }]));
    }

    #[test]
    fn bad_files_give_a_code_without_their_text() {
        let t = Temp::new("bad");
        let good = t.file("good.json", "{}");
        assert_eq!(setup_args(&t.0.join("none").to_string_lossy(), &good), Err("file_missing"));
        assert_eq!(setup_args(&t.0.to_string_lossy(), &good), Err("file_missing"));
        assert_eq!(setup_args(&good, &t.file("list.json", "[1]")), Err("bad_json"));
        assert_eq!(setup_args(&t.file("text.json", "nope"), &good), Err("bad_json"));
        let big = format!(r#"{{"a":"{}"}}"#, "x".repeat(FILE_MAX as usize));
        assert_eq!(setup_args(&t.file("big.json", &big), &good), Err("file_too_big"));
    }
}
