use super::args::{expand_args, quote_for_display, SubstituteVars};
use super::command::cfg_env;
use super::proc::subst_vars;
use super::types::Env;
use serde_json::{json, Value};

const RUN_ONLY_VALUED: [&str; 17] = [
    "-d", "--device-id", "--route", "--host-vmservice-port", "--device-vmservice-port", "--vmservice-out-file", "--observatory-port", "--dds-port", "--pid-file",
    "--use-application-binary", "--web-port", "--web-hostname", "--devtools-server-address", "--device-user", "--device-timeout", "--device-connection", "--web-renderer-port",
];

const RUN_ONLY_FLAGS: [&str; 41] = [
    "--hot", "--no-hot", "--machine", "--start-paused", "--resident", "--no-resident", "--trace-startup", "--trace-skia", "--trace-systrace", "--enable-software-rendering",
    "--skia-deterministic-rendering", "--cache-sksl", "--dump-skp-on-shader-compilation", "--purge-persistent-cache", "--endless-trace-buffer", "--await-first-frame-when-tracing",
    "--no-await-first-frame-when-tracing", "--use-test-fonts", "--fast-start", "--no-fast-start", "--uninstall-first", "--publish-port", "--no-publish-port",
    "--disable-service-auth-codes", "--dds", "--no-dds", "--devtools", "--no-devtools", "--serve-observatory", "--no-serve-observatory", "--print-dtd", "--verbose-system-logs",
    "--enable-impeller", "--no-enable-impeller", "--enable-dart-profiling", "--no-enable-dart-profiling", "--build", "--no-build", "--enable-checked-mode", "--trace-to-file", "--pid",
];

pub fn run_key(pair: String, build_only: bool) -> String {
    if build_only { format!("{pair}#build") } else { pair }
}

pub fn is_flutter_build(cfg: &Value) -> bool {
    cfg["type"] == "flutter" && cfg["buildOnly"] == true
}

struct Plan {
    mode: String,
    flavor: String,
    rest: Vec<String>,
}

fn plan(cfg: &Value, vars: &SubstituteVars) -> Plan {
    let text = |k: &str| cfg[k].as_str().unwrap_or("");
    let mut out = Plan { mode: text("mode").into(), flavor: text("flavor").into(), rest: Vec::new() };
    let mut args = expand_args(text("args"), vars).into_iter().peekable();
    while let Some(a) = args.next() {
        let (name, inline) = a.split_once('=').map_or((a.as_str(), None), |(n, v)| (n, Some(v)));
        match name {
            "--release" | "--profile" | "--debug" => out.mode = name[2..].to_string(),
            "--flavor" => {
                if let Some(v) = inline.map(String::from).or_else(|| args.next()) {
                    out.flavor = v;
                }
            }
            n if RUN_ONLY_VALUED.contains(&n) => {
                if inline.is_none() {
                    args.next_if(|v| !v.starts_with('-'));
                }
            }
            n if RUN_ONLY_FLAGS.contains(&n) => {}
            n if n.starts_with("-d") && !n.starts_with("--") => {}
            _ => out.rest.push(a.clone()),
        }
    }
    out
}

pub fn build_vars(cfg: &Value, root: &str, env: &Env, mask_env: bool) -> SubstituteVars {
    let cwd = cfg["cwd"].as_str().unwrap_or("");
    SubstituteVars { mask_env, ..subst_vars(cwd, root, env, &cfg_env(cfg)) }
}

pub fn flutter_build_argv(cfg: &Value, vars: &SubstituteVars) -> Vec<String> {
    let p = plan(cfg, vars);
    let mut argv = vec!["build".to_string(), "apk".into(), format!("--{}", p.mode), "-t".into(), cfg["entrypoint"].as_str().unwrap_or("").into()];
    if !p.flavor.is_empty() {
        argv.extend(["--flavor".into(), p.flavor]);
    }
    argv.extend(p.rest);
    argv
}

pub fn preview_text(cfg: &Value, root: &str, env: &Env) -> String {
    let mut argv = vec!["flutter".to_string()];
    argv.extend(flutter_build_argv(cfg, &build_vars(cfg, root, env, true)));
    quote_for_display(&argv)
}

pub fn flutter_build_config(cfg: &Value, root: &str, env: &Env) -> Value {
    let cwd = cfg["cwd"].as_str().unwrap_or("");
    let p = plan(cfg, &build_vars(cfg, root, env, false));
    let mut chars = p.mode.chars();
    let capital = chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default();
    let variant = if p.flavor.is_empty() { p.mode.clone() } else { format!("{}{capital}", p.flavor) };
    let mut out = cfg.clone();
    out["projectKind"] = json!("flutter");
    out["artifact"] = json!("apk");
    out["variant"] = json!(variant);
    out["buildDir"] = json!(format!("{}/build/app", cwd.trim_end_matches(['/', '\\'])));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(cfg: &Value, env: &Env) -> Vec<String> {
        flutter_build_argv(cfg, &build_vars(cfg, "/root", env, false))
    }

    #[test]
    fn a_flutter_config_becomes_a_build_that_never_runs_on_a_device() {
        let cfg = json!({ "type": "flutter", "cwd": "/p/", "mode": "debug", "entrypoint": "lib/main.dart", "flavor": "free", "args": "--dart-define=A=1" });
        let env = Env::new();
        let out = flutter_build_config(&cfg, "/root", &env);
        assert_eq!(argv(&cfg, &env), ["build", "apk", "--debug", "-t", "lib/main.dart", "--flavor", "free", "--dart-define=A=1"]);
        assert_eq!((out["variant"].as_str(), out["buildDir"].as_str()), (Some("freeDebug"), Some("/p/build/app")));
        let plain = flutter_build_config(&json!({ "cwd": "/p", "mode": "profile", "entrypoint": "lib/main.dart" }), "/root", &env);
        assert_eq!(plain["variant"], "profile");
        assert_eq!((run_key("a|d".into(), false), run_key("a|d".into(), true)), ("a|d".to_string(), "a|d#build".to_string()));
    }

    #[test]
    fn run_only_flags_go_and_mode_or_flavor_in_args_pick_the_variant() {
        let args = "-d emulator-1 -dpixel --route /x --hot --host-vmservice-port=1 --device-vmservice-port 2 --no-dds --release --flavor=paid --split-per-abi --build-number 7";
        let cfg = json!({ "type": "flutter", "cwd": "/p", "mode": "debug", "entrypoint": "lib/main.dart", "flavor": "free", "args": args });
        let env = Env::new();
        assert_eq!(argv(&cfg, &env), ["build", "apk", "--release", "-t", "lib/main.dart", "--flavor", "paid", "--split-per-abi", "--build-number", "7"]);
        assert_eq!(flutter_build_config(&cfg, "/root", &env)["variant"], "paidRelease");
    }

    #[test]
    fn variables_expand_like_a_run_and_the_shown_command_hides_env_values() {
        let cfg = json!({ "type": "flutter", "cwd": "/p", "mode": "debug", "entrypoint": "lib/main.dart", "env": { "OWN": "own-secret" },
            "args": "--dart-define=W=${workspaceDir} --dart-define=H=${env:HOST_KEY} --dart-define=O=${env:OWN}" });
        let env = Env::from([("HOST_KEY".to_string(), "host-secret".to_string())]);
        let real = argv(&cfg, &env).join(" ");
        assert!(real.contains("W=/root") && real.contains("H=host-secret") && real.contains("O=own-secret"), "{real}");
        let shown = preview_text(&cfg, "/root", &env);
        assert!(shown.starts_with("flutter build apk") && shown.contains("H=***") && shown.contains("O=***") && !shown.contains("secret"), "{shown}");
    }
}
