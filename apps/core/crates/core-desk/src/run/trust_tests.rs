use super::*;
use crate::run::android::testutil::tmp_dir;
use crate::run::manager::new_manager;
use crate::run::settings::SettingsStore;
use crate::{Emitter, HostLink};
use std::sync::Mutex;

#[test]
fn build_only_asks_with_the_build_command_and_shares_the_trust_of_the_config() {
    let dir = tmp_dir("trust-build");
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let host = HostLink::default();
    let seen = asked.clone();
    host.set(Arc::new(move |method, params| {
        if method == "run.confirm" {
            seen.lock().unwrap().push(params["detail"].as_str().unwrap_or("").to_string());
        }
        Ok(json!(true))
    }));
    let env = [("KEY".to_string(), "very-secret".to_string())].into();
    let settings = SettingsStore::load(std::path::Path::new(&dir), false);
    let m = new_manager(dir.clone().into(), env, false, dir.clone(), settings, Emitter::default(), host);
    let cfg = json!({ "id": "c1", "name": "main", "type": "flutter", "cwd": dir, "mode": "debug", "entrypoint": "lib/main.dart", "device": "selected",
        "flavor": "", "args": "--dart-define=K=${env:KEY}", "env": {}, "beforeLaunch": ["make gen"] });
    let mut build = cfg.clone();
    build["buildOnly"] = json!(true);
    assert!(m.approve(&dir, &build, None));
    assert!(m.approve(&dir, &cfg, None));
    let asked = asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].contains("flutter build apk") && asked[0].contains("K=***") && !asked[0].contains("very-secret"), "{}", asked[0]);
}
