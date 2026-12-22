use super::commands::ToolCmd;
use super::root::Root;
use crate::features::devices::{AppDataView, CaptureSheet, FilesSheet, DevQrSheet, DeviceTool, PerfSheet, UiTestSheet};
use crate::features::disk::{AgentDataView, AppsSheet, CleanSheet, DiskTool, DupesSheet, MoveSheet, OrganizeView, SnapSheet};
use crate::features::resources::ProcSheet;
use crate::features::run::{ApkCompareSheet, BuildCheckSheet, ImportSheet, ConfigSheet, EnvSheet, HistorySheet, I18nSheet, LibsSheet, ReleaseCheckSheet, ReleaseSheet, RunTool, ShotsSheet, ScriptsSheet, ToolchainSheet};
use crate::features::preview::{FlutterPreviewSheet, LayoutSheet};
use crate::features::settings::PhonePairSheet;
use gpui::{AppContext, Context, Window};

impl Root {
    pub fn run_sheet_tool(&mut self, tool: ToolCmd, window: &mut Window, cx: &mut Context<Self>) {
        let sid = self.workspace.read(cx).active_session().unwrap_or_default();
        match tool {
            ToolCmd::Release => {
                let root = self.workspace.read(cx).active_cwd(cx).unwrap_or_default();
                self.open_sheet("release", ReleaseSheet::new(root), sid, window, cx);
            }
            ToolCmd::PairPhone => {
                self.open_sheet("pairqr", PhonePairSheet::default(), sid, window, cx);
            }
            ToolCmd::DiskClean => self.open_disk_tool(DiskTool::Clean, window, cx),
            ToolCmd::DiskDupes => self.open_disk_tool(DiskTool::Dupes, window, cx),
            ToolCmd::DiskApps => self.open_disk_tool(DiskTool::Apps, window, cx),
            ToolCmd::DiskMove => self.open_disk_tool(DiskTool::Move, window, cx),
            ToolCmd::DiskSnap => self.open_disk_tool(DiskTool::Snapshots, window, cx),
            ToolCmd::Processes => {
                self.open_sheet("procs", ProcSheet::default(), sid, window, cx);
            }
            _ => {}
        }
    }

    pub fn open_disk_tool(&mut self, tool: DiskTool, window: &mut Window, cx: &mut Context<Self>) {
        let sid = String::new();
        match tool {
            DiskTool::Clean => {
                self.open_sheet("clean", CleanSheet::new(), sid, window, cx);
            }
            DiskTool::Dupes => {
                self.open_sheet("dupes", DupesSheet::default(), sid, window, cx);
            }
            DiskTool::Apps => {
                self.open_sheet("apps", AppsSheet::new(), sid, window, cx);
            }
            DiskTool::Move => {
                self.open_sheet("move", MoveSheet::new(), sid, window, cx);
            }
            DiskTool::Organize => {
                let view = cx.new(OrganizeView::new);
                self.open_dialog("organize", view, window, cx);
            }
            DiskTool::AgentData => {
                let view = cx.new(AgentDataView::new);
                self.open_dialog("agentdata", view, window, cx);
            }
            DiskTool::Snapshots => {
                self.open_sheet("snap", SnapSheet::new(), sid, window, cx);
            }
        }
    }

    pub fn open_run_tool(&mut self, tool: RunTool, root: String, config: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let sid = self.workspace.read(cx).active_session().unwrap_or_default();
        match tool {
            RunTool::Config => {
                self.open_sheet("runconfig", ConfigSheet::new(root, config), sid, window, cx);
            }
            RunTool::Env => {
                self.open_sheet("envcheck", EnvSheet::new(root), sid, window, cx);
            }
            RunTool::I18n => {
                self.open_sheet("i18nscan", I18nSheet::new(root), sid, window, cx);
            }
            RunTool::Layout | RunTool::Drawable => {
                let file = format!("{}/", root.trim_end_matches(['/', '\\']));
                self.open_sheet("layoutpreview", LayoutSheet::new(root, file, tool == RunTool::Drawable), sid, window, cx);
            }
            RunTool::Flutter => {
                self.open_sheet("flutterpreview", FlutterPreviewSheet::new(root), sid, window, cx);
            }
            RunTool::History => {
                self.open_sheet("runhistory", HistorySheet::new(root), sid, window, cx);
            }
            RunTool::Toolchain => {
                self.open_sheet("runtoolchain", ToolchainSheet::new(root, config.as_deref().unwrap_or("flutter")), sid, window, cx);
            }
            RunTool::Scripts => {
                self.open_sheet("runscripts", ScriptsSheet::new(root), sid, window, cx);
            }
            RunTool::ReleaseCheck => {
                self.open_sheet("releasecheck", ReleaseCheckSheet::new(root), sid, window, cx);
            }
            RunTool::Shots => {
                let dir = std::env::temp_dir().join("orrery-win-captures");
                self.sweep_variants(cx);
                let agent = !sid.is_empty();
                let sheet = ShotsSheet::new(crate::vm::channels::hub(cx), dir, agent).with_build(root, config);
                self.open_sheet("runshots", sheet, sid, window, cx);
            }
            RunTool::Import => {
                self.open_sheet("runimport", ImportSheet::new(root), sid, window, cx);
            }
            RunTool::BuildCheck => {
                self.open_sheet("buildcheck", BuildCheckSheet::new(root, config), sid, window, cx);
            }
            RunTool::ApkCompare => {
                self.open_sheet("apkcompare", ApkCompareSheet::new(config), sid, window, cx);
            }
            RunTool::Libs => {
                self.open_sheet("libscheck", LibsSheet::new(root, config.as_deref().unwrap_or("flutter")), sid, window, cx);
            }
        }
    }

    pub fn sweep_variants(&mut self, cx: &mut Context<Self>) {
        let hub = crate::vm::channels::hub(cx);
        cx.background_spawn(async move {
            let _ = hub.call("ccm:dev-variant", &[serde_json::json!({ "op": "sweep" })]);
        })
        .detach();
    }

    pub fn open_recap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = jiff::Timestamp::now();
        let offset = jiff::tz::TimeZone::system().to_offset(now).seconds() / 60;
        let buckets: Vec<_> = self.vm.read(cx).state.usage.buckets.values().cloned().collect();
        let ended = self.vm.read(cx).host.history.sessions.clone().unwrap_or_default();
        self.open_sheet("recap", crate::features::history::RecapSheet::new(&buckets, now.as_millisecond(), offset).with_history(ended), String::new(), window, cx);
    }

    pub fn open_device_tool(&mut self, tool: DeviceTool, serial: String, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let sid = self.workspace.read(cx).active_session().unwrap_or_default();
        match tool {
            DeviceTool::Capture => {
                let dir = std::env::temp_dir().join("orrery-win-captures");
                let view = self.open_sheet("capture", CaptureSheet::new(serial, name, dir), sid, window, cx);
                crate::features::devices::release_capture(&view, cx);
            }
            DeviceTool::UiTest => {
                self.open_sheet("uitest", UiTestSheet::new(serial, name, String::new()), sid, window, cx);
            }
            DeviceTool::Perf => {
                self.open_sheet("perf", PerfSheet { serial, name, samples: Vec::new() }, sid, window, cx);
            }
            DeviceTool::Files => {
                self.open_sheet("devfiles", FilesSheet::new(serial, name), sid, window, cx);
            }
            DeviceTool::AppData => {
                let view = cx.new(|cx| AppDataView::new(serial, name, cx));
                self.open_dialog("appdata", view, window, cx);
            }
            DeviceTool::Qr => {
                self.open_sheet("devqr", DevQrSheet::default(), sid, window, cx);
            }
        }
    }
}
