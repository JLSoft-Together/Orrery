use super::shots::{Shot, ShotsSheet};
use crate::ui::i18n::{base_args, t, t_args};
use crate::ui::kit::{Step, confirm};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, str_of};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::time::Duration;

pub const BUILD_SETTLE: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Source {
    pub(super) root: String,
    pub(super) config: String,
    pub(super) name: Option<String>,
    pub(super) asked: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Stage {
    Starting,
    Building(String),
    Installing(usize),
    Opening(usize),
    Settle,
}

#[derive(Clone, Debug, PartialEq)]
enum Built {
    Apk { path: String, package: String },
    Failed(String),
}

#[derive(Clone, Debug)]
pub(super) struct Build {
    ids: Vec<String>,
    stage: Stage,
    early: Vec<(String, Built)>,
    apk: String,
    package: String,
    installed: Vec<String>,
}

pub(super) enum Next {
    Step(Step),
    Shoot(Vec<String>),
}

fn outcome(payload: &Value) -> Option<(String, Built)> {
    let session = payload.get("session").filter(|_| str_of(payload, "type") == Some("session"))?;
    let id = str_of(session, "id")?.to_owned();
    let failure = || {
        let f = session.get("failure");
        let code = f.and_then(|f| str_of(f, "code")).unwrap_or("cancelled");
        f.and_then(|f| str_of(f, "detail")).map_or_else(|| code.to_owned(), |d| format!("{code} {d}"))
    };
    let built = match str_of(session, "state")? {
        "failed" | "cancelled" => Built::Failed(failure()),
        "stopped" => match session.get("apk").and_then(|a| Some((str_of(a, "path")?, str_of(a, "applicationId")?))) {
            Some((path, package)) if !path.is_empty() && !package.is_empty() => Built::Apk { path: path.to_owned(), package: package.to_owned() },
            _ => Built::Failed(failure()),
        },
        _ => return None,
    };
    Some((id, built))
}

fn device_error(reply: &Reply, cx: &App) -> Option<String> {
    match reply {
        Ok(v) if bool_of(v, "ok") => None,
        Ok(v) => Some(match str_of(v, "error").unwrap_or("") {
            code @ ("signature" | "storage" | "abi" | "downgrade" | "restricted") => t(cx, &format!("run.shots.build.{code}")).to_string(),
            code @ ("adb-missing" | "not-connected" | "offline" | "unauthorized" | "denied" | "invalid" | "timeout" | "launch-failed") => base_args(cx, &format!("devices.error.{code}"), &[]).to_string(),
            _ => t(cx, "run.shots.err.unknown").to_string(),
        }),
        Err(e) => Some(t_args(cx, e.key(), &[("detail", e.detail())]).to_string()),
    }
}

impl ShotsSheet {
    pub fn with_build(mut self, root: String, config: Option<String>) -> ShotsSheet {
        self.source = config.filter(|c| !c.is_empty()).map(|config| Source { root, config, name: None, asked: false });
        self
    }

    pub(super) fn source_load(&self) -> Option<(&'static str, Vec<Value>)> {
        self.source.as_ref().filter(|s| !s.asked).map(|s| ("ccm:run-configs", vec![json!(s.root)]))
    }

    pub(super) fn parse_source(&mut self, v: &Value) -> bool {
        let Some(source) = self.source.as_mut().filter(|s| !s.asked) else { return false };
        source.asked = true;
        source.name = v
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| str_of(c, "id") == Some(source.config.as_str()))
            .filter(|c| matches!(str_of(c, "type"), Some("android" | "flutter")))
            .and_then(|c| str_of(c, "name"))
            .map(str::to_owned);
        true
    }

    pub(super) fn build_name(&self) -> Option<&str> {
        self.source.as_ref().and_then(|s| s.name.as_deref())
    }

    pub(super) fn ask_build(&mut self, sel: &[String], cx: &App) -> Step {
        let Some(name) = self.build_name().map(str::to_owned) else { return Step::Nothing };
        self.plan = sel.to_vec();
        let devices = sel.iter().map(|s| self.name_of(s)).collect::<Vec<_>>().join(", ");
        let mut body = t_args(cx, "run.shots.build.body", &[("config", name), ("devices", devices)]).to_string();
        if let Some(variant) = self.variant_name(cx) {
            body = format!("{body} {}", t_args(cx, "run.shots.confirmBody", &[("variant", variant)]));
        }
        confirm(
            t_args(cx, "run.shots.build.title", &[("count", sel.len().to_string())]),
            body.into(),
            t(cx, "run.shots.build.ok"),
            t(cx, "set.cancel"),
            Step::Delay { tag: "build", wait: Duration::ZERO },
        )
    }

    pub(super) fn begin_build(&mut self, cx: &App) -> Step {
        let ids = std::mem::take(&mut self.plan);
        let (Some(source), Some(first)) = (self.source.as_ref(), ids.first()) else { return Step::Nothing };
        let args = vec![json!({ "root": source.root, "configId": source.config, "deviceId": first, "buildOnly": true })];
        self.shots.clear();
        self.stuck.clear();
        self.shown = None;
        self.build = Some(Build { ids, stage: Stage::Starting, early: Vec::new(), apk: String::new(), package: String::new(), installed: Vec::new() });
        Step::Seq(vec![Step::Progress(None, t(cx, "run.shots.build.building")), Step::Call { channel: "ccm:run-start", args }])
    }

    pub(super) fn build_replied(&mut self, reply: &Reply, cx: &App) -> Next {
        let Some(mut build) = self.build.take() else { return Next::Step(Step::Nothing) };
        match build.stage.clone() {
            Stage::Starting => {
                let session = reply.as_ref().ok().filter(|v| bool_of(v, "ok")).and_then(|v| str_of(v, "sessionId"));
                let Some(session) = session.map(str::to_owned) else {
                    let code = match reply {
                        Ok(v) => v.get("error").and_then(|e| str_of(e, "code").or_else(|| e.as_str())).unwrap_or("unknown").to_owned(),
                        Err(e) => e.detail(),
                    };
                    return Next::Step(self.build_failed(code, cx));
                };
                let early = build.early.iter().find(|(id, _)| *id == session).map(|(_, b)| b.clone());
                build.stage = Stage::Building(session);
                self.build = Some(build);
                Next::Step(early.map_or(Step::Nothing, |b| self.built(b, cx)))
            }
            Stage::Installing(at) => {
                let serial = build.ids[at].clone();
                if let Some(e) = device_error(reply, cx) {
                    self.shots.insert(serial, Shot::Failed(e));
                    return self.install_at(build, at + 1, cx);
                }
                let args = vec![json!(serial), json!(build.package)];
                build.stage = Stage::Opening(at);
                self.build = Some(build);
                Next::Step(Step::Call { channel: "ccm:dev-open-app", args })
            }
            Stage::Opening(at) => {
                let serial = build.ids[at].clone();
                match device_error(reply, cx) {
                    Some(e) => {
                        self.shots.insert(serial, Shot::Failed(e));
                    }
                    None => build.installed.push(serial),
                }
                self.install_at(build, at + 1, cx)
            }
            Stage::Settle => {
                let installed = build.installed;
                Next::Shoot(installed)
            }
            Stage::Building(_) => {
                self.build = Some(build);
                Next::Step(Step::Nothing)
            }
        }
    }

    pub(super) fn build_event(&mut self, event: &ChannelEvent, cx: &App) -> Step {
        let Some(build) = self.build.as_mut() else { return Step::Nothing };
        let Some((id, built)) = outcome(&event.payload) else { return Step::Nothing };
        match &build.stage {
            Stage::Starting => {
                build.early.push((id, built));
                Step::Nothing
            }
            Stage::Building(session) if *session == id => self.built(built, cx),
            _ => Step::Nothing,
        }
    }

    fn built(&mut self, built: Built, cx: &App) -> Step {
        match built {
            Built::Failed(code) => self.build_failed(code, cx),
            Built::Apk { path, package } => {
                let Some(mut build) = self.build.take() else { return Step::Nothing };
                build.apk = path;
                build.package = package;
                match self.install_at(build, 0, cx) {
                    Next::Step(step) => step,
                    Next::Shoot(_) => Step::Nothing,
                }
            }
        }
    }

    fn build_failed(&mut self, code: String, cx: &App) -> Step {
        self.build = None;
        Step::Seq(vec![Step::Progress(None, SharedString::default()), Step::Note(t_args(cx, "run.shots.build.failed", &[("code", code)]))])
    }

    fn install_at(&mut self, mut build: Build, at: usize, cx: &App) -> Next {
        if let Some(serial) = build.ids.get(at) {
            let args = vec![json!(serial), json!(build.apk)];
            let label = t_args(cx, "run.shots.build.installing", &[("name", self.name_of(serial))]);
            build.stage = Stage::Installing(at);
            self.build = Some(build);
            return Next::Step(Step::Seq(vec![Step::Progress(None, label), Step::Call { channel: "ccm:dev-install", args }]));
        }
        let clear = Step::Progress(None, SharedString::default());
        if build.installed.is_empty() {
            let total = build.ids.len().to_string();
            return Next::Step(Step::Seq(vec![clear, Step::Note(t_args(cx, "run.shots.summary", &[("done", "0".to_owned()), ("total", total)]))]));
        }
        build.stage = Stage::Settle;
        self.build = Some(build);
        Next::Step(Step::Seq(vec![Step::Progress(None, t(cx, "run.shots.build.opening")), Step::Delay { tag: "built", wait: BUILD_SETTLE }]))
    }

    pub(super) fn build_status(&self, serial: &str, cx: &App) -> Option<(Status, SharedString)> {
        let build = self.build.as_ref()?;
        let at = build.ids.iter().position(|s| s == serial)?;
        match build.stage {
            Stage::Starting | Stage::Building(_) => Some((Status::Working, t(cx, "run.shots.build.building"))),
            Stage::Installing(i) | Stage::Opening(i) if i == at => Some((Status::Working, t(cx, "run.shots.build.busy"))),
            Stage::Installing(i) | Stage::Opening(i) if at > i => Some((Status::Idle, t(cx, "run.shots.waiting"))),
            _ => None,
        }
    }

    pub(super) fn building_session(&self) -> Option<String> {
        match &self.build.as_ref()?.stage {
            Stage::Building(session) => Some(session.clone()),
            _ => None,
        }
    }
}
