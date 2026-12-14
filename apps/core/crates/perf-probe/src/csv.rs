pub const COLUMNS: [&str; 18] = [
    "t_s",
    "iso",
    "app_private_mb",
    "app_ws_mb",
    "children_private_mb",
    "host_core_mb",
    "webview_private_mb",
    "core_private_mb",
    "cpu_app_pct",
    "cpu_children_pct",
    "cpu_core_pct",
    "threads",
    "handles",
    "fds",
    "gpu_mb",
    "frames_p95_ms",
    "frames_n",
    "window_state",
];

#[derive(Debug, Default, Clone)]
pub struct Row {
    pub t_s: Option<f64>,
    pub iso: Option<String>,
    pub app_private_mb: Option<f64>,
    pub app_ws_mb: Option<f64>,
    pub host_core_mb: Option<f64>,
    pub cpu_app_pct: Option<f64>,
    pub threads: Option<u32>,
    pub handles: Option<u32>,
    pub fds: Option<u32>,
    pub window_state: Option<String>,
}

pub fn header() -> String {
    COLUMNS.join(",")
}

fn num(v: Option<f64>, digits: i32) -> String {
    match v {
        Some(x) if x.is_finite() => {
            let k = 10f64.powi(digits);
            let r = (x * k).round() / k;
            if r.fract() == 0.0 {
                format!("{}", r as i64)
            } else {
                format!("{r}")
            }
        }
        _ => String::new(),
    }
}

fn int(v: Option<u32>) -> String {
    v.map(|x| x.to_string()).unwrap_or_default()
}

impl Row {
    pub fn to_csv(&self) -> String {
        let cells = [
            num(self.t_s, 1),
            self.iso.clone().unwrap_or_default(),
            num(self.app_private_mb, 1),
            num(self.app_ws_mb, 1),
            String::new(),
            num(self.host_core_mb, 1),
            String::new(),
            String::new(),
            num(self.cpu_app_pct, 1),
            String::new(),
            String::new(),
            int(self.threads),
            int(self.handles),
            int(self.fds),
            String::new(),
            String::new(),
            String::new(),
            self.window_state.clone().unwrap_or_default(),
        ];
        cells.join(",")
    }
}

pub fn iso_utc(unix_ms: u64) -> String {
    let secs = unix_ms / 1000;
    let ms = unix_ms % 1000;
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{ms:03}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}
