use super::view::DevicesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::Space;
use crate::vm::channels::{self, Reply, bool_of, num_of, str_of};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};

static FLOW_TOKEN: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub serial: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ApkInfo {
    pub path: String,
    pub name: String,
    pub pkg: Option<String>,
    pub version: Option<String>,
    pub size: Option<f64>,
    pub obb: bool,
    pub skipped: Vec<String>,
    pub problem: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Picking,
    Analyzing,
    Confirm,
    Running,
    Done,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InstallFlow {
    pub targets: Vec<Target>,
    pub apk: Option<ApkInfo>,
    pub phase: Phase,
    pub results: Vec<(Target, Option<String>)>,
    pub token: u64,
}

impl InstallFlow {
    pub fn new(targets: Vec<Target>) -> InstallFlow {
        InstallFlow { targets, apk: None, phase: Phase::Picking, results: Vec::new(), token: FLOW_TOKEN.fetch_add(1, Ordering::Relaxed) }
    }

    pub fn failed(&self) -> usize {
        self.results.iter().filter(|(_, e)| e.is_some()).count()
    }
}

pub fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned()
}

pub fn named(path: &str) -> ApkInfo {
    ApkInfo { path: path.to_owned(), name: file_name(path), ..Default::default() }
}

pub fn is_bundle(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| ["xapk", "apks", "apkm"].iter().any(|x| ext.eq_ignore_ascii_case(x)))
}

pub fn parse_apk(path: &str, reply: &Value) -> ApkInfo {
    let mut info = named(path);
    if !bool_of(reply, "ok") {
        return info;
    }
    let report = &reply["report"];
    info.size = num_of(report, "fileSize");
    let manifest = &report["manifest"];
    info.pkg = str_of(manifest, "pkg").map(str::to_owned);
    info.version = str_of(manifest, "versionName").map(str::to_owned);
    info
}

pub fn skipped_of(reply: &Value) -> Vec<String> {
    reply["skipped"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

pub fn parse_bundle(path: &str, reply: &Reply) -> ApkInfo {
    let mut info = named(path);
    match reply {
        Ok(v) if bool_of(v, "ok") => {
            info.pkg = str_of(v, "pkg").map(str::to_owned);
            info.version = str_of(v, "versionName").map(str::to_owned);
            info.size = num_of(v, "fileSize");
            info.obb = bool_of(v, "obb");
            info.skipped = skipped_of(v);
        }
        other => info.problem = error_code(other),
    }
    info
}

pub fn why_key(code: Option<&str>) -> &'static str {
    match code {
        Some("bad-bundle") => "devices.install.why.badBundle",
        Some("unsafe-bundle") => "devices.install.why.unsafeBundle",
        Some("encrypted") => "devices.install.why.encrypted",
        Some("too-large") => "devices.install.why.tooLarge",
        Some("no-split") => "devices.install.why.noSplit",
        Some("asset-pack") => "devices.install.why.assetPack",
        Some("disk-full") => "devices.install.why.diskFull",
        _ => "devices.install.why.noPackage",
    }
}

pub fn can_install(apk: &ApkInfo) -> bool {
    apk.problem.is_none() && apk.pkg.is_some()
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "unauthorized" => "devices.install.err.unauthorized",
        "offline" => "devices.install.err.offline",
        "restricted" => "devices.install.err.restricted",
        "signature" => "devices.install.err.signature",
        "storage" => "devices.install.err.storage",
        "abi" => "devices.install.err.abi",
        "downgrade" => "devices.install.err.downgrade",
        "timeout" => "devices.install.err.timeout",
        "bad-bundle" => "devices.install.err.badBundle",
        "unsafe-bundle" => "devices.install.err.unsafeBundle",
        "encrypted" => "devices.install.err.encrypted",
        "too-large" => "devices.install.err.tooLarge",
        "no-split" => "devices.install.err.noSplit",
        "obb-failed" => "devices.install.err.obbFailed",
        "asset-pack" => "devices.install.err.assetPack",
        "disk-full" => "devices.install.err.diskFull",
        "adb-missing" => "devices.install.err.adbMissing",
        _ => "devices.install.err.other",
    }
}

pub fn error_code(reply: &Reply) -> Option<String> {
    match reply {
        Ok(v) if bool_of(v, "ok") => None,
        Ok(v) => Some(str_of(v, "error").unwrap_or("other").to_owned()),
        Err(_) => Some("other".to_owned()),
    }
}

pub fn size_label(bytes: f64) -> String {
    if bytes >= 1_048_576.0 { format!("{:.1} MB", bytes / 1_048_576.0) } else { format!("{:.0} KB", bytes / 1024.0) }
}

pub fn targets_text(targets: &[Target]) -> String {
    targets.iter().map(|t| format!("{} ({})", t.name, t.serial)).collect::<Vec<_>>().join(", ")
}

impl DevicesView {
    pub fn selected_targets(&self) -> Vec<Target> {
        self.rows()
            .into_iter()
            .filter(|r| self.selection.contains(&r.key) && r.is_online())
            .filter_map(|r| r.adb.map(|a| Target { serial: a.id, name: r.name }))
            .collect()
    }

    pub fn install_flow(&self) -> Option<&InstallFlow> {
        self.install.as_ref()
    }

    pub fn start_install(&mut self, targets: Vec<Target>, cx: &mut Context<Self>) {
        if self.install.is_some() || targets.is_empty() {
            return;
        }
        let flow = InstallFlow::new(targets);
        let token = flow.token;
        self.install = Some(flow);
        self.note = None;
        channels::request(cx, "ccm:apk-pick", vec![Value::Null], move |this, r, cx| this.apk_picked(token, r, cx));
        cx.notify();
    }

    fn flow_is(&self, token: u64) -> bool {
        self.install.as_ref().is_some_and(|f| f.token == token)
    }

    fn apk_picked(&mut self, token: u64, reply: Reply, cx: &mut Context<Self>) {
        if !self.flow_is(token) {
            return;
        }
        let path = reply.as_ref().ok().and_then(|v| v.as_str()).map(str::to_owned);
        let Some(path) = path else {
            self.install = None;
            if let Err(e) = &reply {
                self.note = Some(t_args(cx, e.key(), &[("detail", e.detail())]).to_string());
            }
            cx.notify();
            return;
        };
        if let Some(f) = &mut self.install {
            f.apk = Some(named(&path));
            f.phase = Phase::Analyzing;
        }
        if is_bundle(&path) {
            channels::request(cx, "ccm:dev-bundle-info", vec![json!(path)], move |this, r, cx| {
                if !this.flow_is(token) {
                    return;
                }
                if let Some(f) = &mut this.install {
                    f.apk = Some(parse_bundle(&path, &r));
                    f.phase = Phase::Confirm;
                }
                cx.notify();
            });
            cx.notify();
            return;
        }
        let args = vec![json!({ "path": path })];
        channels::request(cx, "ccm:apk-analyze", args, move |this, r, cx| {
            if !this.flow_is(token) {
                return;
            }
            if let Some(f) = &mut this.install {
                if let Ok(v) = &r {
                    f.apk = Some(parse_apk(&path, v));
                }
                f.phase = Phase::Confirm;
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn cancel_install(&mut self, cx: &mut Context<Self>) {
        if self.install.as_ref().is_some_and(|f| f.phase != Phase::Running) {
            self.install = None;
            cx.notify();
        }
    }

    pub fn confirm_install(&mut self, cx: &mut Context<Self>) {
        let Some(f) = &mut self.install else { return };
        if f.phase != Phase::Confirm || !f.apk.as_ref().is_some_and(can_install) {
            return;
        }
        f.phase = Phase::Running;
        f.results.clear();
        self.install_next(cx);
        cx.notify();
    }

    fn install_next(&mut self, cx: &mut Context<Self>) {
        let Some(f) = &mut self.install else { return };
        let Some(apk) = f.apk.as_ref().map(|a| a.path.clone()) else { return };
        let Some(target) = f.targets.get(f.results.len()).cloned() else {
            f.phase = Phase::Done;
            cx.notify();
            self.reload(cx);
            return;
        };
        let token = f.token;
        let args = vec![json!(target.serial), json!(apk)];
        channels::request(cx, "ccm:dev-install", args, move |this, r, cx| {
            if !this.flow_is(token) {
                return;
            }
            if let Some(f) = &mut this.install {
                if let (Some(apk), Ok(v)) = (&mut f.apk, &r) {
                    for name in skipped_of(v) {
                        if !apk.skipped.contains(&name) {
                            apk.skipped.push(name);
                        }
                    }
                }
                f.results.push((target, error_code(&r)));
            }
            this.install_next(cx);
            cx.notify();
        });
    }

    pub fn dismiss_install(&mut self, cx: &mut Context<Self>) {
        if self.install.as_ref().is_some_and(|f| f.phase == Phase::Done) {
            self.install = None;
            cx.notify();
        }
    }

    pub(super) fn install_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.install.as_ref()?;
        let targets = targets_text(&f.targets);
        let apk = f.apk.clone().unwrap_or_default();
        let (icon, status, body): (Icon, Status, SharedString) = match f.phase {
            Phase::Picking => (Icon::Working, Status::Working, t(cx, "devices.install.picking")),
            Phase::Analyzing => (Icon::Working, Status::Working, t_args(cx, "devices.install.analyzing", &[("name", apk.name.clone())])),
            Phase::Confirm if !can_install(&apk) => (Icon::Error, Status::Error, blocked_text(&apk, cx)),
            Phase::Confirm => (Icon::Question, Status::Waiting, confirm_text(&apk, &targets, cx)),
            Phase::Running => (
                Icon::Working,
                Status::Working,
                t_args(cx, "devices.install.running", &[("done", f.results.len().to_string()), ("count", f.targets.len().to_string()), ("name", apk.name.clone())]),
            ),
            Phase::Done => done_text(f, cx),
        };
        let mut col = div().flex().flex_col().gap(Space::MD).child(kit::banner(icon, status, cx).child(body));
        if matches!(f.phase, Phase::Confirm | Phase::Done) && !apk.skipped.is_empty() {
            col = col.child(kit::notice(t_args(cx, "devices.install.skipped", &[("names", apk.skipped.join(", "))]), cx));
        }
        for (tg, e) in &f.results {
            if let Some(code) = e {
                col = col.child(kit::notice(t_args(cx, error_key(code), &[("name", tg.name.clone()), ("serial", tg.serial.clone())]), cx));
            }
        }
        let mut row = div().flex().items_center().gap(Space::MD);
        match f.phase {
            Phase::Confirm if !can_install(&apk) => {
                row = row.child(kit::button("dev-install-no", None, t(cx, "devices.install.close"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_install(cx))));
            }
            Phase::Confirm => {
                row = row
                    .child(kit::button("dev-install-ok", Some(Icon::Download), t(cx, "devices.install.confirm"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.confirm_install(cx))))
                    .child(kit::button("dev-install-no", None, t(cx, "set.cancel"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_install(cx))));
            }
            Phase::Done => {
                row = row.child(kit::button("dev-install-close", None, t(cx, "devices.install.close"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.dismiss_install(cx))));
            }
            _ => {}
        }
        Some(col.child(row).into_any_element())
    }
}

fn blocked_text(apk: &ApkInfo, cx: &gpui::App) -> SharedString {
    let reason = t(cx, why_key(apk.problem.as_deref())).to_string();
    t_args(cx, "devices.install.blocked", &[("file", apk.name.clone()), ("reason", reason)])
}

fn confirm_text(apk: &ApkInfo, targets: &str, cx: &gpui::App) -> SharedString {
    let pkg = apk.pkg.clone().unwrap_or_default();
    let version = apk.version.clone().unwrap_or_default();
    let size = apk.size.map(size_label).unwrap_or_default();
    let mut args = vec![("file", apk.name.clone()), ("pkg", pkg), ("version", version), ("size", size), ("targets", targets.to_owned())];
    if !is_bundle(&apk.path) {
        return t_args(cx, "devices.install.ask", &args);
    }
    args.push(("obb", t(cx, if apk.obb { "devices.install.obbYes" } else { "devices.install.obbNo" }).to_string()));
    t_args(cx, "devices.install.askBundle", &args)
}

fn done_text(f: &InstallFlow, cx: &gpui::App) -> (Icon, Status, SharedString) {
    let failed = f.failed();
    let name = f.apk.as_ref().map(|a| a.name.clone()).unwrap_or_default();
    if failed == 0 {
        (Icon::Done, Status::Done, t_args(cx, "devices.install.ok", &[("count", f.results.len().to_string()), ("name", name)]))
    } else {
        (Icon::Error, Status::Error, t_args(cx, "devices.install.partial", &[("failed", failed.to_string()), ("count", f.results.len().to_string()), ("name", name)]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apk_info_reads_manifest_and_falls_back_to_file_name() {
        let ok = json!({ "ok": true, "report": { "fileSize": 2097152.0, "manifest": { "pkg": "com.ex", "versionName": "1.2" } } });
        let i = parse_apk("/tmp/app/debug.apk", &ok);
        assert_eq!((i.name.as_str(), i.pkg.as_deref(), i.version.as_deref()), ("debug.apk", Some("com.ex"), Some("1.2")));
        assert_eq!(size_label(i.size.unwrap()), "2.0 MB");
        let bad = parse_apk("C:\\x\\a.apk", &json!({ "ok": false, "error": "denied" }));
        assert_eq!((bad.name.as_str(), bad.pkg.as_deref()), ("a.apk", None));
        assert!(!can_install(&bad) && can_install(&i));
    }

    #[test]
    fn bundle_info_fills_the_confirm_card_and_blocks_an_unreadable_one() {
        let found = parse_bundle("/a/g.xapk", &Ok(json!({ "ok": true, "pkg": "com.ex", "versionName": "2", "fileSize": 10.0, "obb": true, "skipped": ["maps"] })));
        assert_eq!((found.pkg.as_deref(), found.obb, found.skipped.clone()), (Some("com.ex"), true, vec!["maps".to_owned()]));
        assert!(can_install(&found));
        let refused = parse_bundle("/a/g.apks", &Ok(json!({ "ok": false, "error": "asset-pack" })));
        assert!(!can_install(&refused));
        assert_eq!(why_key(refused.problem.as_deref()), "devices.install.why.assetPack");
    }

    #[test]
    fn error_codes_map_to_keys() {
        assert_eq!(error_key("signature"), "devices.install.err.signature");
        assert_eq!(error_key("x"), "devices.install.err.other");
        assert_eq!(error_key("no-split"), "devices.install.err.noSplit");
        assert!(is_bundle("/a/b.XAPK") && is_bundle("C:\\x\\b.apks") && !is_bundle("/a/b.apk") && !is_bundle("/a/xapk"));
        assert_eq!(error_code(&Ok(json!({ "ok": true }))), None);
        assert_eq!(error_code(&Ok(json!({ "ok": false, "error": "abi" }))), Some("abi".to_owned()));
        assert_eq!(targets_text(&[Target { serial: "s1".into(), name: "Pixel".into() }]), "Pixel (s1)");
    }
}
