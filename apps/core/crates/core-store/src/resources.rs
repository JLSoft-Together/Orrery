use crate::num::JsNum;

string_enum! {
    pub enum ResKind { Shell = "shell", DevServer = "dev-server", Daemon = "daemon", Emulator = "emulator", Other = "other" }
}

string_enum! {
    pub enum DaemonType { Gradle = "gradle", Kotlin = "kotlin", Dart = "dart", Flutter = "flutter", Emulator = "emulator" }
}

record! {
    pub struct DaemonInfo {
        req { r#type: DaemonType }
        opt { version: String, jdk: String, avd: String, serial: String }
    }
}

record! {
    pub struct ResPort {
        req { port: u64, address: String, established: u64 }
        opt {}
    }
}

record! {
    pub struct SessionRes {
        req {
            session_id: String,
            pid: u64,
            ram_bytes: Option<u64>,
            cpu_pct: Option<JsNum>,
            idle_since_ms: Option<u64>,
            forgotten: bool,
        }
        opt { start: String, name: String }
    }
}

record! {
    pub struct ServerRes {
        req {
            pid: u64,
            start: String,
            kind: ResKind,
            name: String,
            cmd: String,
            ports: Vec<ResPort>,
            ram_bytes: Option<u64>,
            cpu_pct: Option<JsNum>,
            idle_since_ms: Option<u64>,
            last_busy_at: Option<u64>,
            forgotten: bool,
            session_id: Option<String>,
            orphan: bool,
        }
        opt { cwd: String, daemon: DaemonInfo }
    }
}

record! {
    pub struct ResourceTotals {
        req { ram_bytes: u64, cpu_pct: JsNum, forgotten: u64, forgotten_ram_bytes: u64 }
        opt {}
    }
}

record! {
    pub struct OutsidePort {
        req { pid: u64, name: String, ports: Vec<ResPort> }
        opt {}
    }
}

record! {
    pub struct PortHolder {
        req { pid: u64, name: String, session_id: Option<String> }
        opt {}
    }
}

record! {
    pub struct PortConflict {
        req { port: u64, session_id: String, at: u64, holder: Option<PortHolder> }
        opt {}
    }
}

record! {
    pub struct ResourceReport {
        req {
            at: String,
            idle_minutes: JsNum,
            cores: u64,
            sessions: Vec<SessionRes>,
            servers: Vec<ServerRes>,
            totals: ResourceTotals,
        }
        opt { outside: Vec<OutsidePort>, conflicts: Vec<PortConflict> }
    }
}
