use crate::common::{roundtrip, same};
use core_desk::{Ctx, Desk, DeskEnv, DeskError, DeskIo};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

pub struct World {
    pub base: PathBuf,
    pub proj: PathBuf,
    pub android: PathBuf,
    pub bin: PathBuf,
}

pub fn world() -> &'static World {
    static W: OnceLock<World> = OnceLock::new();
    W.get_or_init(|| {
        let base = PathBuf::from(core_desk::claude::strip_verbatim(&std::env::temp_dir().canonicalize().unwrap())).join(format!("ui-api-rd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (proj, android, bin) = (base.join("proj"), base.join("droid"), base.join("bin"));
        for d in [&proj, &android, &bin, &base.join("home"), &base.join("data")] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(base.join("x.apk"), "PK").unwrap();
        for (rel, text) in [("app/src/main/res/layout/a.xml", "<LinearLayout xmlns:android=\"http://schemas.android.com/apk/res/android\"/>"), ("app/src/main/res/drawable/d.xml", "<shape xmlns:android=\"http://schemas.android.com/apk/res/android\"/>")] {
            let f = android.join(rel);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, text).unwrap();
        }
        std::fs::write(proj.join("pubspec.yaml"), "name: demo\nenvironment:\n  sdk: '>=3.0.0 <4.0.0'\ndependencies:\n  flutter:\n    sdk: flutter\n").unwrap();
        std::fs::create_dir_all(proj.join("lib")).unwrap();
        std::fs::write(proj.join("lib/main.dart"), "void main() {}\n").unwrap();
        std::fs::write(android.join("settings.gradle"), "include ':app'\n").unwrap();
        std::fs::create_dir_all(android.join("app/src/main")).unwrap();
        std::fs::write(android.join("app/build.gradle"), "plugins { id 'com.android.application' }\n").unwrap();
        std::fs::write(android.join("app/src/main/AndroidManifest.xml"), "<manifest package=\"com.ex\"><application><activity android:name=\".Main\"><intent-filter><action android:name=\"android.intent.action.MAIN\"/><category android:name=\"android.intent.category.LAUNCHER\"/></intent-filter></activity></application></manifest>\n").unwrap();
        std::env::set_var("HOME", base.join("home"));
        std::env::set_var("USERPROFILE", base.join("home"));
        std::env::set_var("LOCALAPPDATA", base.join("home").join("AppData").join("Local"));
        std::env::set_var("APPDATA", base.join("home").join("AppData").join("Roaming"));
        std::env::set_var("ProgramFiles", base.join("home").join("ProgramFiles"));
        std::env::set_var("PATH", &bin);
        for k in ["ANDROID_HOME", "ANDROID_SDK_ROOT", "ANDROID_AVD_HOME", "FLUTTER_ROOT", "JAVA_HOME", "FLUTTER_HOME", "CLAUDE_CONFIG_DIR", "CODEX_HOME"] {
            std::env::remove_var(k);
        }
        World { base, proj, android, bin }
    })
}

pub fn serial() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    world();
    g
}

pub struct Host {
    pub confirm: bool,
}

fn base_path(name: &str) -> String {
    world().base.join(name).to_string_lossy().to_string()
}

fn inside(v: &Value) -> Option<String> {
    let w = world();
    let p = Path::new(v.as_str()?);
    p.starts_with(&w.base).then(|| p.to_string_lossy().trim_end_matches('/').to_string())
}

impl DeskIo for Host {
    fn emit(&self, _: &str, _: Value) {}

    fn host(&self, _: u64, method: &str, params: Value) -> Result<Value, DeskError> {
        let w = world();
        let base = w.base.to_string_lossy().to_string();
        let opt = |v: Option<String>| v.map(Value::from).unwrap_or(Value::Null);
        Ok(match method {
            "preview.allowed" => match inside(&params["path"]) {
                Some(real) => json!({"real": real, "roots": [base]}),
                None => Value::Null,
            },
            "preview.explorerRoot" => opt(inside(&params["root"])),
            "gate.dir" => opt(inside(&params["dir"])),
            "gate.file" => opt(inside(&params["path"])),
            "preview.sender" => json!(1),
            "preview.confirm" | "devices.confirm" | "layout.confirm" | "run.confirm" => json!(self.confirm),
            "agentData.confirm" | "buildClean.confirm" => json!(if self.confirm { 0 } else { 1 }),
            "deepseek.confirm" | "extensions.confirm" => json!(false),
            "backup.confirmApply" => json!(self.confirm),
            "backup.readLocal" => json!({"ccm.theme": "dark"}),
            "backup.github" | "buildClean.running" | "buildClean.daemons" => json!([]),
            "backup.saveDialog" => json!(base_path("export-out.json")),
            "backup.openDialog" => {
                let f = w.base.join("in-backup.json");
                if f.exists() { json!(f.to_string_lossy()) } else { Value::Null }
            }
            "backup.relaunch" => Value::Null,
            "restore.saveDialog" => json!(base_path("prompts-out.json")),
            "restore.openDialog" => {
                let f = w.base.join("prompts-in.json");
                if f.exists() { json!(f.to_string_lossy()) } else { Value::Null }
            }
            "restore.previous" => json!({"unclean": true}),
            "devices.owner" | "run.owner" => params["key"].clone(),
            "layout.urlFor" => json!({"url": "http://127.0.0.1:1/x.png"}),
            _ => Value::Null,
        })
    }
}

pub fn env_for(sub: &str) -> DeskEnv {
    DeskEnv {
        data_dir: world().base.join("data").join(sub),
        app_version: std::env::var("RD_APP_VERSION").unwrap_or_default(),
        libs_registry: Some(std::env::var("RD_LIBS_REGISTRY").unwrap_or_else(|_| "http://127.0.0.1:1".into())),
        osv_url: Some(std::env::var("RD_OSV_URL").unwrap_or_else(|_| "http://127.0.0.1:1".into())),
        ..DeskEnv::default()
    }
}

pub fn desks(register_new: impl Fn(&mut Desk, &DeskEnv)) -> (Desk, Desk) {
    let (eo, en) = (env_for("old"), env_for("new"));
    let old = Desk::standard(&eo);
    let mut new = Desk::standard(&en);
    register_new(&mut new, &en);
    (old, new)
}

pub fn call(desk: &Desk, confirm: bool, channel: &str, args: Value) -> Value {
    match desk.dispatch_with(&Ctx::new(&Host { confirm }, 1), channel, args) {
        Ok(v) => v,
        Err(e) => json!({"__err": e.to_string()}),
    }
}

pub fn under(text: &str) -> String {
    text.replace(&world().base.to_string_lossy().to_string(), "<BASE>")
}

pub fn with_base(text: &str) -> String {
    let base = serde_json::to_string(&*world().base.to_string_lossy()).unwrap();
    text.replace("<BASE>", &base[1..base.len() - 1])
}

pub fn mask(v: &mut Value) {
    match v {
        Value::Object(m) => {
            for (k, x) in m.iter_mut() {
                if matches!(k.as_str(), "at" | "time" | "ms" | "startedAt" | "endedAt" | "mtime" | "updatedAt" | "analyzedAt" | "prebuiltAt" | "lastSeen" | "renderMs" | "checkedAt") && x.is_number() {
                    *x = json!(0);
                } else if (k == "id" || k == "token") && x.as_str().is_some_and(|s| s.len() >= 16 && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')) {
                    *x = json!("<id>");
                } else if k == "updatedAt" && x.is_string() {
                    *x = json!("<t>");
                } else {
                    mask(x);
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(mask),
        Value::String(s) => *s = under(s),
        _ => {}
    }
}

#[cfg(unix)]
const ADB_NAME: &str = "adb";
#[cfg(windows)]
const ADB_NAME: &str = "adb.cmd";

#[cfg(unix)]
const ADB_SCRIPT: &str = "#!/bin/sh
case \"$1\" in
  version) printf 'Android Debug Bridge version 1.0.41\n';;
  start-server|kill-server) ;;
  devices) printf 'List of devices attached\nFAKE123\tdevice product:fakeprod model:Fake_Model device:fakedev transport_id:1\n\n';;
  mdns) printf 'List of discovered mdns services\n';;
  -s) shift; shift
    case \"$1\" in
      shell) shift
        case \"$*\" in
          *\"dumpsys package\"*) printf 'versionCode=7 minSdk=21\n  versionName=1.2.3\n';;
          *\"wm density\"*) printf 'Physical density: 420\n';;
          *) ;;
        esac;;
      install) printf 'Performing Streamed Install\nSuccess\n';;
      *) ;;
    esac;;
esac
exit 0
";

#[cfg(windows)]
const ADB_SCRIPT: &str = "@echo off
setlocal
if \"%1\"==\"version\" goto version
if \"%1\"==\"devices\" goto devices
if \"%1\"==\"mdns\" goto mdns
if \"%1\"==\"-s\" goto serial
exit /b 0
:version
echo Android Debug Bridge version 1.0.41
exit /b 0
:devices
echo List of devices attached
echo FAKE123	device product:fakeprod model:Fake_Model device:fakedev transport_id:1
echo.
exit /b 0
:mdns
echo List of discovered mdns services
exit /b 0
:serial
if \"%3\"==\"install\" goto install
if \"%3\"==\"shell\" goto shell
exit /b 0
:install
echo Performing Streamed Install
echo Success
exit /b 0
:shell
echo %* | findstr /C:\"dumpsys package\" >nul && goto pkg
echo %* | findstr /C:\"wm density\" >nul && goto density
exit /b 0
:pkg
echo versionCode=7 minSdk=21
echo   versionName=1.2.3
exit /b 0
:density
echo Physical density: 420
exit /b 0
";

pub fn fake_adb(on: bool) {
    let file = world().bin.join(ADB_NAME);
    if !on {
        let _ = std::fs::remove_file(&file);
        return;
    }
    #[cfg(windows)]
    let script = ADB_SCRIPT.replace("\n", "\r\n");
    #[cfg(unix)]
    let script = ADB_SCRIPT;
    std::fs::write(&file, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

pub struct Step {
    pub channel: &'static str,
    pub args: Value,
    pub record: bool,
    pub confirm: bool,
}

pub fn s(channel: &'static str, args: Value) -> Step {
    Step { channel, args, record: true, confirm: true }
}

pub fn sn(channel: &'static str, args: Value) -> Step {
    Step { channel, args, record: false, confirm: true }
}

pub fn sd(channel: &'static str, args: Value) -> Step {
    Step { channel, args, record: true, confirm: false }
}

pub struct Out {
    pub channel: &'static str,
    pub args: Value,
    pub old: Value,
    pub new: Value,
    pub record: bool,
}

pub fn run_pairs(steps: &[Step], fake: bool, register_new: impl Fn(&mut Desk, &DeskEnv)) -> Vec<Out> {
    run_pairs_host(steps, fake, None, register_new)
}

pub fn run_pairs_host(steps: &[Step], fake: bool, host: Option<core_desk::HostFn>, register_new: impl Fn(&mut Desk, &DeskEnv)) -> Vec<Out> {
    let _g = serial();
    fake_adb(fake);
    let (old, new) = desks(register_new);
    if let Some(h) = host {
        old.set_host(h.clone());
        new.set_host(h);
    }
    let mut outs = Vec::new();
    for st in steps {
        let args: Value = serde_json::from_str(&with_base(&st.args.to_string())).unwrap();
        let mut o = call(&old, st.confirm, st.channel, args.clone());
        let mut n = call(&new, st.confirm, st.channel, args.clone());
        mask(&mut o);
        mask(&mut n);
        let mut shown = args.clone();
        mask(&mut shown);
        outs.push(Out { channel: st.channel, args: shown, old: o, new: n, record: st.record });
    }
    old.close();
    new.close();
    fake_adb(false);
    outs
}

pub fn assert_same(outs: &[Out]) {
    let mut bad = Vec::new();
    for o in outs {
        let mut diffs = Vec::new();
        same(&o.old, &o.new, "$", &mut diffs);
        if !diffs.is_empty() {
            bad.push(format!("{} {}: {diffs:?}", o.channel, o.args));
        }
        assert!(o.new.get("__err").is_none() || o.old.get("__err").is_some(), "{}: typed errored: {}", o.channel, o.new);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

pub fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contract").join(name)
}

pub fn record(outs: &[Out]) {
    if std::env::var("UI_API_RECORD").is_err() {
        return;
    }
    let mut seen = std::collections::BTreeSet::new();
    for o in outs.iter().filter(|o| o.record) {
        let failed = o.old.get("ok") == Some(&Value::Bool(false)) || o.old.get("__err").is_some();
        let base = o.channel.replace(':', "_");
        let file = if failed { format!("{base}.fail.json") } else { format!("{base}.json") };
        if o.old.get("__err").is_some() || !seen.insert(file.clone()) {
            continue;
        }
        let body = json!({"args": o.args, "output": o.old});
        std::fs::write(fixture_path(&file), serde_json::to_string_pretty(&body).unwrap() + "\n").unwrap();
    }
}

pub fn req_rt<R: ui_api::args::FromArgs + ui_api::wire::ToArgs>(args: &Value) -> Vec<String> {
    let list = args.as_array().cloned().unwrap_or_default();
    let req = R::from_args(&list).unwrap();
    let mut back = req.to_args();
    while back.len() > list.len() && back.last() == Some(&Value::Null) {
        back.pop();
    }
    let mut out = Vec::new();
    same(args, &Value::Array(back), "$", &mut out);
    out
}

pub fn resp_rt<T: DeserializeOwned + Serialize>(output: &Value) -> Vec<String> {
    roundtrip::<T>(output)
}

pub struct Row {
    pub channel: &'static str,
    pub req: fn(&Value) -> Vec<String>,
    pub resp: fn(&Value) -> Vec<String>,
}

#[macro_export]
macro_rules! row {
    ($c:literal, $q:ty, $p:ty) => {
        $crate::rd::Row { channel: $c, req: $crate::rd::req_rt::<$q>, resp: $crate::rd::resp_rt::<$p> }
    };
}

pub fn check_fixtures(rows: &[Row], inline: &[(&'static str, Value, Value)]) -> usize {
    let mut checked = 0;
    for row in rows {
        let base = row.channel.replace(':', "_");
        for name in [format!("{base}.json"), format!("{base}.fail.json")] {
            let Ok(bytes) = std::fs::read(fixture_path(&name)) else { continue };
            let v: Value = serde_json::from_slice(&bytes).unwrap();
            assert!((row.req)(&v["args"]).is_empty(), "{name} args: {:?}", (row.req)(&v["args"]));
            assert!((row.resp)(&v["output"]).is_empty(), "{name} output: {:?}", (row.resp)(&v["output"]));
            checked += 1;
        }
        for (c, args, output) in inline.iter().filter(|i| i.0 == row.channel) {
            assert!((row.req)(args).is_empty(), "{c} inline args: {:?}", (row.req)(args));
            assert!((row.resp)(output).is_empty(), "{c} inline output: {:?}", (row.resp)(output));
            checked += 1;
        }
    }
    checked
}

pub fn assert_rows(declared: Vec<&'static str>, rows: &[Row], expect: usize) {
    let d: std::collections::BTreeSet<&str> = declared.into_iter().collect();
    let r: std::collections::BTreeSet<&str> = rows.iter().map(|r| r.channel).collect();
    assert_eq!(d, r);
    assert_eq!(d.len(), expect);
}
