use super::{AgentService, Timing};
use crate::devices::manager::DeviceManager;
use crate::run::settings::SettingsStore;
use crate::{Emitter, HostLink};
use core_adb::fake::FakeAgentConfig;
use core_adb::fake_adb::FakeAdb;
use core_adb::UiNode;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::runtime::Runtime;

pub const SERIAL: &str = "R58M12345";
pub const FAST: Timing = Timing {
    short_wait: Duration::from_millis(400),
    long_wait: Duration::from_millis(1_500),
    rest: Duration::from_millis(400),
    rest_max: Duration::from_millis(900),
    read: Duration::from_millis(600),
    release: Duration::from_millis(500),
    shot: Duration::from_millis(900),
    shot_slow: Duration::from_millis(600),
};
const XML: &str = r#"<hierarchy rotation="0"><node class="android.widget.FrameLayout" package="com.a" bounds="[0,0][1080,2340]" clickable="false" focusable="false"><node class="android.widget.Button" text="Legacy" resource-id="com.a:id/old" package="com.a" bounds="[0,100][200,300]" clickable="true" focusable="true"/></node></hierarchy>"#;

pub fn png(w: u32, h: u32, mark: u8) -> Vec<u8> {
    let mut v = vec![0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
    v.extend(w.to_be_bytes());
    v.extend(h.to_be_bytes());
    v.push(mark);
    v
}

pub fn node(path: &str, text: &str, id: &str, clickable: bool, bounds: (i32, i32, i32, i32)) -> UiNode {
    UiNode {
        path: path.into(),
        index: 0,
        text: text.into(),
        resource_id: id.into(),
        desc: String::new(),
        class: "android.widget.TextView".into(),
        package: "com.a".into(),
        bounds,
        clickable,
        long_clickable: false,
        checkable: false,
        enabled: true,
        checked: false,
        focused: false,
        scrollable: false,
        selected: false,
        password: false,
        focusable: None,
    }
}

pub struct Rig {
    pub _rt: Runtime,
    pub adb: FakeAdb,
    pub m: Arc<DeviceManager>,
    pub dir: PathBuf,
    pub lines: Arc<Mutex<Vec<String>>>,
    serial: &'static str,
}

pub struct Setup {
    pub push_ms: u64,
    pub agent: bool,
    pub serial: &'static str,
    pub timing: Timing,
}

impl Default for Setup {
    fn default() -> Self {
        Setup { push_ms: 0, agent: true, serial: SERIAL, timing: FAST }
    }
}

impl Rig {
    pub fn new(s: Setup) -> Rig {
        Self::with(s, |_| {})
    }

    pub fn with(s: Setup, preset: impl Fn(&mut FakeAgentConfig) + Send + Sync + 'static) -> Rig {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!("orrery-dev-agent-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
        let _ = std::fs::remove_dir_all(&dir);
        let tools = dir.join("sdk").join("platform-tools");
        std::fs::create_dir_all(&tools).unwrap();
        let d = dir.to_string_lossy().to_string();
        std::fs::write(dir.join("ui.xml"), XML).unwrap();
        std::fs::write(dir.join("shot.png"), png(1080, 2340, 7)).unwrap();
        let script = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{d}/log'\ncase \"$*\" in\n\"devices -l\") /bin/cat '{d}/rows' ;;\n*\"shell uiautomator dump\"*) /bin/sleep 0.2; echo 'UI hierchary dumped to: /sdcard/orrery-ui.xml' ;;\n*\"exec-out cat\"*) /bin/cat '{d}/ui.xml' ;;\n*\"screencap -p\"*) /bin/cat '{d}/shot.png' ;;\n*\"shell input\"*) [ -f '{d}/fail' ] && exit 1 ;;\n*\"wm density\"*) echo 'Physical density: 420' ;;\nesac\nexit 0\n"
        );
        let exe = tools.join("adb");
        std::fs::write(&exe, script).unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        let adb = FakeAdb::new(s.serial, Duration::from_millis(s.push_ms));
        adb.preset(preset);
        let addr = rt.block_on(adb.listen()).unwrap().to_string();
        let lines: Arc<Mutex<Vec<String>>> = Arc::default();
        let sink = lines.clone();
        let service = AgentService::new(s.agent.then_some(addr.as_str()), s.timing, Arc::new(move |l| sink.lock().unwrap().push(l.to_string())));
        let env = [("ANDROID_HOME".to_string(), dir.join("sdk").to_string_lossy().to_string())].into_iter().collect();
        let m = DeviceManager::new(&dir, env, d, SettingsStore::load(&dir, false), Emitter::default(), HostLink::default(), service);
        let rig = Rig { _rt: rt, adb, m, dir, lines, serial: s.serial };
        rig.plug(1);
        rig
    }

    pub fn plug(&self, transport: u32) {
        std::fs::write(self.dir.join("rows"), format!("List of devices attached\n{} device usb:1-1 product:p model:Pixel device:d transport_id:{transport}\n", self.serial)).unwrap();
    }

    pub fn unplug(&self) {
        std::fs::write(self.dir.join("rows"), "List of devices attached\n").unwrap();
        self.adb.unplug();
    }

    pub fn shell(&self) -> Vec<String> {
        let all = std::fs::read_to_string(self.dir.join("log")).unwrap_or_default();
        all.lines().filter(|l| *l != "devices -l").map(str::to_string).collect()
    }

    pub fn fail_shell(&self) {
        std::fs::write(self.dir.join("fail"), "").unwrap();
    }

    pub fn count(&self, tag: u8) -> usize {
        self.adb.agent().map_or(0, |a| a.received().iter().filter(|f| f.tag == tag).count())
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
