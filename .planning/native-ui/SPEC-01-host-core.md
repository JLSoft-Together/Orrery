# SPEC-01: Tách `apps/shell` thành `host-core` + vỏ Tauri

Bản 2 (sau R1), 09/12/2026. Phase P1, cổng G1; thêm P4.0 (dịch vụ nền, mục 13) và P5 (`WorkspaceService` thành bên thực thi) (`PLAN-native-ui.md` mục 4, 6). Kiến trúc chung và bảng phụ thuộc chuẩn: `SPEC-00-architecture.md` mục 3.1. Chốt R1: `reviews/RESOLUTIONS-R1.md`. Dẫn chứng `file:line` tương đối gốc repo; `shell/` = `apps/shell/src/`, `desk/` = `apps/core/crates/core-desk/src/`. "Chưa kiểm" = chưa đọc code xác nhận.

## 1. Mục tiêu và điều kiện xong

Mục tiêu: mọi logic Rust của `apps/shell` không cần Tauri dời sang crate `apps/core/crates/host-core`; Tauri chỉ còn là 1 cài đặt `HostUi` + `WorkspaceHost` bọc page Vue. Bản Tauri phát hành bình thường sau mỗi WP (4.2.x), user không thấy khác.

Xong (phần G1 của SPEC này) khi:
1. `host-core` không có dependency `tauri*` (test `layer-rules`, SPEC-00 mục 3.2).
2. `cargo test --locked -j 4` xanh ở `apps/core` và `apps/shell`; số test không giảm (hôm nay `shell/` có 786 `#[test]`, trong đó `remote/` 393; `desk/mcp/` 53; đếm bằng `rg -c "#\[test\]"`).
3. `npm test`, `npm run typecheck` xanh; E2E CDP hiện có xanh (danh sách theo WP ở mục 8).
4. Test headless (WP-01.13): `HostCore` + `FakeUi` + `FakeWorkspace`, không có Tauri, không có page: MCP server lên, agent gọi được tool phía Desk (`list_servers`, `todo_*`, `disk_*`, `telegram_*`, `preview_layout`), tool phía workspace trả đúng mã lỗi của `FakeWorkspace`.
5. `apps/shell` còn ≤ ~6 000 dòng (hôm nay ~55 000 kể cả test, `R0-digest.md` mục 1), toàn bộ là loại (b).
6. Vault không bao giờ tạo master key mới khi đọc Keychain lỗi (WP-01.V, X12), phát hành trong 4.2.0 trước mọi thay đổi chữ ký mac.
7. Chế độ giữ session PTY chạy trên bản Tauri 4.2.x: kill process shell, mở lại trong `CCM_PTY_GRACE`, pane gắn lại (WP-01.17, X1) `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`.

Ngoài phạm vi: typed API (`ui-api`, SPEC-02), prefs store (SPEC-02 / SPEC-10), app native (SPEC-05 / 06), `core-instance` (SPEC-10).

## 2. Đường nối Tauri hôm nay

### 2.1 State dùng chung

- `Shell` (`shell/state.rs:18-34`): port, key, origin, data_dir, webview_dir, init_script, `PtyHost`, `Serve`, appearance store, bảng ask/reply, rate deep link, cờ quitting / stopped, hook `before_stop`.
- Tauri `manage`: `Shell`, `DeskState`, `Guests`, `LinkGate` (`shell/main.rs:192-195`); thêm trong setup: `Vault`, `PreviewWatch` / `Gate` (`shell/desk.rs:34-35`), `Remote` (`shell/remote/host.rs:162`), `DiskState` (`shell/disk_map.rs:876`), `OrganizeState`, `DiskCleanState`, `DiskRamState`, `DiskMoveState`, `DiskAppsState`, `MenuToasts`, `Notes`.
- Lời gọi đếm được (bỏ file test): `state::<Shell>` 66, `try_state` 54 (Guests 11, Remote 9, DiskState 9, preview Gate 6, DeskState 6, MenuToasts 5, PreviewWatch 4, DiskCleanState 4, OrganizeState 3, Notes 3, LinkGate 3, còn lại 1-2).

### 2.2 Dịch vụ Tauri đang dùng và thay thế

| Dịch vụ Tauri | Số lần (`rg`, bỏ test) | Thay bằng |
|---|---|---|
| `app.state` / `try_state` | 74 / 54 | Field của `HostCore` (mục 6) |
| `get_webview_window` | 38 | `HostUi::main_visible`, `show_main`, `has_main` |
| `app.path()` (home, download, document, video, picture, resource) | 15 | `HostUi::user_dir(UserDir)`, `HostUi::resource(&str)` |
| `app.dialog()` (confirm 2 / 3 / N nút, picker, save) | 15 | `HostUi::confirm`, `pick`, `save_as` |
| `app.opener()` | 14 | `HostUi::open_url`, `open_path`, `reveal` |
| `app.get_webview` (eval JS đọc `localStorage`, nhãn caller) | 11 | `HostUi::read_page_storage`; nhãn caller thành `&str` |
| `emit_to` | 9 | `HostUi::emit(Target, ..)` |
| `notification()` | 6 | `HostUi::notify` |
| `run_on_main_thread` | 3 | Bên trong cài đặt `HostUi` |
| `autolaunch()` | 3 | `HostUi::login_item` |
| `package_info` | 2 | `HostConfig::version` |
| `exit` / `restart` | 2 / 1 | `HostUi::quit(restart)` |

### 2.3 Ba kênh nối ngược tới UI

| Kênh | Chỗ | Đích |
|---|---|---|
| Desk sink (event) | `desk.set_sink` (`shell/desk.rs:38`) → `emit_app` (`shell/desk.rs:56-68`) | `HostCore::emit` |
| Desk host (gọi ngược) | `desk.set_host` (`shell/desk.rs:40`) → `hosts::call` (`shell/hosts.rs:324-369`) → `update_host`, `host_run`, `host_devices`, `host_extra` (gồm telegram), `preview_host`... | `host_core::hosts::call(&HostCore, caller, method, params)` |
| Ask / reply page | `Shell::ask` (`shell/state.rs:56-67`) emit `ccm:orrery` / `ccm:focus`, reply qua `ccm:orrery-reply` / `ccm:focus-reply` (`shell/ccm.rs:195-200`, `:221-226`); `ccm:editor-save-all` (`shell/lifecycle.rs:225`) | `WorkspaceHost` |

## 3. Bảng module chuyển

Loại theo `R0-digest.md` mục 3: (a) Rust thuần, dời nguyên; (b) keo Tauri, ở lại vỏ, sau này viết lại theo OS; (c) trộn, tách logic sang `host-core`, phần OS đi qua `HostUi`. Cột "Tauri" = số dòng chứa `AppHandle` / `tauri` (bỏ test). Đích `hc::x` = `host_core::x`.

### 3.1 Loại (a): dời nguyên

| File | Dòng | Tauri | Phụ thuộc trong crate | Đích | WP |
|---|---|---|---|---|---|
| `account_env.rs` | 67 | 0 | (mod con của `pty.rs`, `shell/pty.rs:19-20`) | `hc::pty::account_env` | 01.5 |
| `appearance.rs` | 176 | 0 | không | `hc::appearance` | 01.1 |
| `capture.rs` | 165 | 0 | không | `hc::capture` | 01.1 |
| `config.rs` | 253 | 0 | `resources` | `hc::config` (đổi `APP_VERSION = env!("ORRERY_VERSION")`, `shell/config.rs:6`, thành tham số `HostConfig::version`) | 01.1 |
| `desk_text.rs` | 353 | 0 | không | `hc::text::desk` | 01.1 |
| `host_extra_text.rs` | 235 | 0 | không | `hc::text::host_extra` | 01.1 |
| `preview_text.rs` | 341 | 0 | không | `hc::text::preview` | 01.1 |
| `disk_text.rs`, `disk_move_text.rs` | 108, 27 | 0 | không | `hc::text::disk*` | 01.1 |
| `legacy.rs` | 109 | 0 | không | `hc::legacy` | 01.1 |
| `log.rs`, `mem_log.rs`, `stdio.rs` | 111, 57, 71 | 0 | không | `hc::log`, `hc::mem_log`, `hc::stdio` | 01.1 |
| `mac_env.rs` | 83 | 0 | không | `hc::mac_env` | 01.1 |
| `resources.rs` | 98 | 0 | không | `hc::resources` | 01.1 |
| `strings.rs` | 95 | 0 | không | `hc::strings` | 01.1 |
| `shell_init.rs`, `shim.rs`, `presets.rs` | 207, 262, 400 | 0 (chỉ chuỗi `shell-init-tauri`, `shell/shim.rs:207`) | `config`, nhau | `hc::agent_env::{shell_init, shim, presets}` | 01.1 |
| `worktree.rs`, `wtcopy.rs`, `pty_branch.rs` | 231, 142, 178 | 0 | `presets` | `hc::worktree`, `hc::pty::branch` | 01.1 |
| `tray_state.rs`, `tray_theme.rs` | 205, 35 | 0 | không | `hc::tray_state` | 01.1 |
| `sys_sample.rs` | 122 | 0 | `disk_ram` (hàm thuần) | `hc::sys_sample` (dời cùng 01.9 nếu phụ thuộc lớp `Service`) | 01.9 |
| `vault.rs` | 362 | 0 | `state::lock`, `legacy`, `config` | `hc::vault` (đổi `state::lock` sang `hc::sync::lock`); sửa bug master key ở WP-01.V **trước** khi dời | 01.V, 01.1 |
| `preview_access.rs`, `preview_files.rs`, `preview_grants.rs`, `preview_watch.rs` | 202, 132, 161, 292 | 0 | không | `hc::preview::*` | 01.8 |
| `preview_serve.rs` | 422 | 1 (`tauri::Url`, `shell/preview_serve.rs:11`) | `config`, `state` | `hc::preview::serve` (đổi sang crate `url`) | 01.8 |
| `disk_apps_left.rs`, `disk_apps_reg.rs`, `disk_clean_dev.rs`, `disk_clean_sys.rs`, `disk_guard.rs`, `disk_host.rs`, `disk_move_tree.rs`, `disk_organize_fs.rs`, `disk_organize_log.rs`, `disk_organize_rules.rs`, `disk_pick.rs` | 428, 557, 1087, 679, 483, 300, 400, 170, 242, 188, 82 | 0 | nhau | `hc::disk::*` | 01.9 |
| `pty.rs` | 597 | 0 | `mcp::McpLink` (`shell/pty.rs:13`), `remote::pty_bridge::ORIGIN` (`:311`), `presets`, `shim`, `worktree` | `hc::pty` (origin thành `HostConfig::pty_origins`, MCP link qua `Arc<OnceLock<McpLink>>`) | 01.5 |
| `serve.rs` | 139 | 0 | `episodes::sink`, `folder_pick::picker` (`shell/serve.rs:71`) | `hc::serve` (picker lấy từ `HostUi`) | 01.5 |
| `webstorage.rs` | 301 | 1 (`loaded(&WebviewWindow)`, `shell/webstorage.rs:141`) | không | logic đọc LevelDB sang `hc::webstorage`; `loaded` ở vỏ | 01.1 |
| `remote/*` (78 file không phải test) | 13 644 | 4 file (`mod.rs`, `host.rs`, `awake.rs`, `pane_link.rs`) | `desk`, `preview_ipc`, `state` | `hc::remote` (xem 3.3) | 01.7 |

### 3.2 Loại (c): tách

| File | Dòng | Tauri | Dùng Tauri để làm gì | Đích logic | Phần ở vỏ | WP |
|---|---|---|---|---|---|---|
| `state.rs` | 110 | 2 | `ask` emit tới `main` (`:56-67`) | `hc::HostCore` (field, `shutdown`, `take_link_slot`) + `hc::ask::AskTable` | `TauriShell` giữ `webview_dir`, `init_script` | 01.2 |
| `desk.rs` | 188 | 8 | `manage`, sink, host link, `emit_to` | `hc::desk_wire` (boot, wire, `call_inside`, `allow_answer`, `error_text`) | `desk::dispatch` cho page (`:122-133`) | 01.3 |
| `hosts.rs` | 418 | 21 | dialog confirm (`:102-126`), mac NSAlert (`:128-155`), picker, notification, eval JS (`:33-50`), restart (`:301-306`) | `hc::hosts` (switch `call`, `confirm` gồm `remote::scope::confirm` + `e2e_answer` `:103-107`) | `mac_confirm` vào `TauriUi::confirm` | 01.6 |
| `host_run.rs` | 174 | 7 | nhãn webview caller (`:155`, `:165`) | `hc::hosts::run` (caller thành `Option<&str>`) | không | 01.6 |
| `host_devices.rs` | 377 | 14 | `path()` video / download / picture (`:217`, `:277`, `:316`), dialog, nhãn caller (`:341`) | `hc::hosts::devices` | không | 01.6 |
| `host_extra.rs` | 206 | 10 | `path().document_dir` (`:84`), dialog, gọi `telegram::listen` (`:180`) | `hc::hosts::extra` | không | 01.6 |
| `host_telegram.rs` | 252 | 9 | `Shell::ask` với action `session.*` (`:44-53`) | `hc::hosts::telegram` (ask qua `WorkspaceHost`) | không | 01.6 |
| `update_host.rs` | 416 | 4 | `opener` (`:262`, `:279`), restart (`:228-255`) | `hc::update` | không | 01.6 |
| `preview_host.rs` | 254 | 5 | state `Gate`, `hosts::confirm` | `hc::preview::host` | không | 01.8 |
| `preview_ipc.rs` | 182 | 7 | `emit_to(owner)` (`:45`, `:60`) | `hc::preview::ipc` (emit `Target::Owner`) | không | 01.8 |
| `files_ipc.rs` | 256 | 12 | save dialog + download dir (`:135-141`, `:167`) | `hc::ipc::files` | không | 01.8 |
| `chat_ipc.rs` | 596 | 4 | download dir (`:72`), dialog | `hc::ipc::chat` | không | 01.8 |
| `bug_report.rs` | 495 | 5 | `reveal_item_in_dir` (`:358`), state Shell (`:306-307`) | `hc::bug_report` | không | 01.8 |
| `mcp.rs` | 101 | 3 | `Shell::ask` (`:33-38`), `package_info` (`:82`) | `hc::mcp` + `WorkspaceBridge` | không | 01.4 |
| `notice.rs` | 42 | 2 | notification | `hc::notice` | không | 01.6 |
| `collector.rs` | 35 | 3 | state | `hc::collector` | không | 01.6 |
| `disk_agent.rs` | 209 | 3 | `ask_buttons` | `hc::disk::agent` | không | 01.9 |
| `disk_map.rs`, `disk_snap.rs`, `disk_snap_report.rs` | 927, 691, 305 | 11, 10, 4 | state `DiskState`, `path()` (`disk_map.rs:803-807`), `emit_app` (`:842-851`) | `hc::disk::{map, snap}` | không | 01.9 |
| `disk_clean.rs`, `disk_clean_text.rs` | 1 352, 177 | 8, 2 | `Service<AppDeps>` giữ `AppHandle`, `ask_buttons` dialog N nút (`disk_clean_text.rs:148-170`) | `hc::disk::clean` (`AppDeps` giữ `Weak<HostCore>`) | không | 01.9 |
| `disk_move.rs`, `disk_ram.rs`, `disk_apps.rs`, `disk_organize.rs`, `disk_organize_junk.rs` | 1 276, 429, 468, 995, 243 | 4, 4, 4, 6, 2 | như trên, `path()` (`disk_organize.rs:892`, `:911`; `disk_move.rs:1130`) | `hc::disk::*` | không | 01.9 |
| `episodes.rs` | 303 | 4 | state, gọi toast / disk / remote | `hc::episodes` | không | 01.5 |
| `lifecycle.rs` | 516 | 12 | dialog unsaved / quit, `emit_to` save-all (`:225`) | `hc::lifecycle` (quit prompt `:116-153`, census, migrate bridge `:349-370`) | không | 01.10 |
| `power.rs` | 88 | 7 | state, gọi Desk | `hc::power` | không | 01.10 |
| `toast.rs` | 340 | 7 | hiện toast OS (`:147-160`) | `hc::toast` (parse, xml `:52-108`, health) | `TauriUi::notify` hiện toast | 01.10 |
| `menu_toast.rs` | 541 | 7 | toast có nút, `emit_to(MAIN)` (`:392`) | `hc::menu_toast` (parse sync `:98`, tag, action json) | `TauriUi` hiện / rút toast | 01.10 |
| `tray_waiting.rs` | 228 | 2 | `ask focus` (`:127`), `emit_to ccm:select` (`:129`) | `hc::tray_waiting` (parse, entries `:35-120`) | menu tray ở `tray.rs` | 01.10 |
| `links.rs` | 282 | 9 | `ask session.open` (`:130-131`), focus (`:139-157`), single instance (`:198`) | `hc::links` (parse `:71`, rate, open, focus qua `WorkspaceHost`) | `second_instance`, deep link plugin | 01.10 |

### 3.3 Remote (`shell/remote/`)

- Đã có trait `Host` (`shell/remote/ctx.rs:70-95`): `confirm_pair`, `notify`, `telegram`, `tap`, `welcome`, `changed`, `event`, `awake`, `ask`, `pty`, `viewer`, `viewer_release`, `pick_apk`, `bundled_apk`, `save_apk`. Chỉ `AppHost` (`shell/remote/host.rs:15-142`) chạm Tauri.
- Đích: cả thư mục dời sang `hc::remote`; `AppHost` viết lại thành `hc::remote::CoreHost { core: Weak<HostCore> }`:
  - `confirm_pair`, `save_apk`, `pick_apk` → `HostUi::confirm` / `save_as` / `pick`.
  - `notify` → `HostUi::notify`.
  - `ask(action, args)` (`shell/remote/host.rs:74-84`) → `WorkspaceHost::ask(.., Caller::Phone)`.
  - `bundled_apk` → `HostUi::resource("apk/orrery-remote.apk")` (`shell/remote/host.rs:121-127`).
  - `viewer` gọi `preview_ipc` / `call_inside` (`:91-106`) → hàm `HostCore` tương ứng.
- `awake.rs` (`browser_args(app)`, `shell/remote/awake.rs:16-19`) chỉ dùng cho tham số WebView2: giữ `args_for` ở `hc::remote::awake`, `browser_args` ở vỏ.
- `pane_link.rs::call(app, p)` (`shell/remote/pane_link.rs:50-54`) → `hc::remote::pane_link::call(&HostCore, p)`.
- `remote::dispatch_with(app, ..)` (`shell/remote/mod.rs:464-466`) → `hc::remote::dispatch_with(&HostCore, ..)`.

### 3.4 Loại (b): ở lại `apps/shell`

| File | Dòng | Vai trò | Sau P12 |
|---|---|---|---|
| `main.rs` | 253 | Builder Tauri, plugin, setup | Gỡ |
| `ccm.rs` | 368 | Lệnh `ccm` của page; còn kênh cửa sổ, guest, capture, zoom (mục 7) | Thay bằng bridge webview (SPEC-07) |
| `window.rs` | 401 | Cửa sổ main / compact, zoom, nền, `open_external` | `apps/win`, `apps/mac` |
| `tray.rs`, `tray_icons.rs` | 187, 91 | Tray, menu app mac, login item | như trên |
| `badge.rs`, `attention.rs` | 136, 104 | Badge dock / taskbar, nháy cửa sổ | như trên |
| `guest.rs`, `guest_ipc.rs` | 391, 123 | Browser pane (child webview) | `WebHost` (SPEC-07) |
| `native.rs`, `shot.rs` | 172, 71 | Chụp webview | như trên |
| `drop_paths.rs` | 192 | Đường dẫn file kéo thả vào webview | như trên |
| `folder_pick.rs` | 62 | Picker cho serve (`picker()` `:45`) | `HostUi::pick` |
| `mac_menu.rs`, `mac_note.rs`, `mac_move.rs` | 129, 100, 106 | Menu mac, notification mac, đề nghị chuyển vào Applications | `apps/mac` |
| `e2e_cdp.rs` | 492 | CDP giả cho E2E mac | Thay bằng E2E bridge (SPEC-09) |
| `tauri_ui.rs` (mới) | ~350 | `TauriUi: HostUi` | Gỡ |
| `page_workspace.rs` (mới, WP-01.4) | ~40 | Chỉ nối `PageWorkspace` (ở `host-core/src/workspace/page.rs`, dùng chung với instance fallback của app native) vào `TauriUi` | Gỡ |

## 4. Trait `HostUi`

### 4.1 Chữ ký

```rust
use std::path::{Path, PathBuf};
use std::time::Duration;
use serde_json::{Map, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Pages,
    Main,
    Owner(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogKind {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct Confirm {
    pub title: String,
    pub detail: String,
    pub buttons: Vec<String>,
    pub cancel: usize,
    pub kind: DialogKind,
}

#[derive(Clone, Debug)]
pub struct Pick {
    pub title: Option<String>,
    pub folder: bool,
    pub multiple: bool,
    pub start: Option<PathBuf>,
    pub filters: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug)]
pub struct SaveAs {
    pub title: Option<String>,
    pub start: Option<PathBuf>,
    pub name: Option<String>,
    pub filters: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug)]
pub struct ToastAction {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct NoticeReply {
    pub pane_key: String,
    pub item_id: String,
    pub stamp: String,
    pub placeholder: String,
    pub send_label: String,
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub tag: Option<String>,
    pub title: String,
    pub body: String,
    pub actions: Vec<ToastAction>,
    pub reply: Option<NoticeReply>,
    pub link: Option<String>,
    pub silent: bool,
}

#[derive(Clone, Debug)]
pub struct NoticeReplyEvent {
    pub pane_key: String,
    pub item_id: String,
    pub stamp: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attention {
    Informational,
    Critical,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserDir {
    Home,
    Download,
    Document,
    Picture,
    Video,
}

#[derive(Clone, Debug)]
pub enum Capture {
    MainWindow,
    Rect { owner: String, x: f64, y: f64, w: f64, h: f64 },
    Guest { owner: String, id: String },
}

pub trait HostUi: Send + Sync + 'static {
    fn emit(&self, target: Target, event: &str, payload: Value);
    fn is_ui_thread(&self) -> bool;
    fn has_main(&self) -> bool;
    fn main_visible(&self) -> bool;
    fn show_main(&self);
    fn confirm(&self, req: &Confirm) -> Option<usize>;
    fn pick(&self, req: &Pick) -> Option<Vec<PathBuf>>;
    fn save_as(&self, req: &SaveAs) -> Option<PathBuf>;
    fn notify(&self, notice: &Notice);
    fn withdraw(&self, tag: &str);
    fn badge(&self, count: u32, attention: bool);
    fn attention(&self, kind: Attention);
    fn tray_refresh(&self);
    fn clipboard_text(&self) -> Option<String>;
    fn set_clipboard_text(&self, text: &str) -> bool;
    fn clipboard_image_png(&self) -> Option<Vec<u8>>;
    fn open_url(&self, url: &str) -> bool;
    fn open_path(&self, path: &Path) -> bool;
    fn reveal(&self, path: &Path) -> bool;
    fn capture(&self, what: &Capture) -> Option<Vec<u8>>;
    fn user_dir(&self, dir: UserDir) -> Option<PathBuf>;
    fn resource(&self, rel: &str) -> Option<PathBuf>;
    fn login_item(&self, set: Option<bool>) -> Option<bool>;
    fn read_page_storage(&self, deadline: Duration) -> Option<Map<String, Value>>;
    fn quit(&self, restart: bool);
    fn font_installed(&self, family: &str) -> bool;
    fn window_focused(&self) -> bool;
}

#[derive(Clone, Debug)]
pub enum NativeDialog {
    Settings { page: Option<String> },
    Confirm(Confirm),
    About,
}

pub trait UiEffects: Send + Sync + 'static {
    fn focus_window(&self);
    fn reveal_pane(&self, pane_key: &str, focus: bool);
    fn open_dialog(&self, dialog: NativeDialog);
    fn workspace_changed(&self, rev: u64);
}
```

`HostUi` là nguồn duy nhất của mọi hàm vỏ phải cài (R1A-31); spec khác cần thêm hàm thì sửa ở đây trước WP-01.0. Trạng thái tray đọc theo kiểu kéo qua `HostCore::tray_state() -> TrayState` (không phải hàm của `HostUi`), vỏ gọi khi `tray_refresh` báo.

`UiEffects` (X4) là trait nhỏ UI cài từ P5, dùng bởi `WorkspaceService`: chỉ hiệu ứng thuần UI (focus cửa sổ, reveal / focus pane, mở dialog native, báo model đổi để vẽ). Mọi đọc / sửa workspace nằm trong `WorkspaceService`, không trong UI. Gọi từ `host-rt`; cài đặt tự hop sang UI thread (T3, T5, T6) và **không chặn** chờ UI.

### 4.2 Lý do từng nhóm

| Phương thức | Thay chỗ nào | Ghi chú |
|---|---|---|
| `emit` | `emit_app` (`shell/desk.rs:63-67`), `emit_to(owner)` (`shell/preview_ipc.rs:45`, `:60`), `emit_to(MAIN)` (`shell/menu_toast.rs:392`, `shell/links.rs:156`) | `Pages` = main + compact như `desk.rs:63` |
| `confirm` | `hosts::confirm` 2 nút (`shell/hosts.rs:102-126`), `agent_confirm` 3 nút (`:212-240`), `ask_buttons` N nút (`shell/disk_clean_text.rs:148`) | Trả index nút; `None` = đóng hộp, coi như `cancel`. Bọc bởi `HostCore::confirm` để giữ thứ tự: `remote::scope::confirm` → `e2e_answer` → `show_main` khi ẩn → `ui.confirm` (`hosts.rs:103-111`) |
| `pick`, `save_as` | `ccm:pick-folder` (`shell/ccm.rs:141-157`), backup (`shell/hosts.rs:56-89`), `agent_pick` (`:242-256`), APK (`shell/remote/host.rs:112-141`), devices, files | Biến `CCM_E2E_*` xử lý trong `host-core` trước khi gọi UI (`hosts.rs:52-54`, `:247-249`) |
| `notify`, `withdraw` | `notification().show()` (`shell/hosts.rs:317`, `shell/remote/host.rs:37`), toast Windows (`shell/toast.rs:147-160`), `menu_toast` | Toast có nút: `actions` + `link` deep link như hôm nay. Từ P4.0: `reply` (ô gõ chữ, ngoại lệ #10, R3 C6) chỉ đặt cho notification của pane Claude / Codex đang chờ câu trả lời dạng text; vỏ trả chữ về qua `HostCore::notice_reply` (mục 13.1). Tauri 4.2.x không có ô này |
| `badge`, `attention`, `tray_refresh` | `ccm:badge` (`shell/ccm.rs:208-214`), `attention.rs`, `ccm:tray-waiting` / `ccm:locale` gọi `tray::refresh` (`ccm.rs:183`, `:217`) | Vỏ tự đọc `hc::tray_state` để vẽ |
| clipboard | `ccm:clipboard-image*` (`shell/ccm.rs:260-267`), remote clip (`shell/remote/clip.rs`, chưa kiểm cách gọi arboard) | Mặc định cài bằng `arboard` dùng chung được; trait để mac dùng `NSPasteboard` nếu cần |
| `open_url`, `open_path`, `reveal` | `window::open_external` (`shell/window.rs:30`), `opener` (`shell/update_host.rs:262`, `:279`; `shell/bug_report.rs:358`) | |
| `capture` | `ccm:capture-guest`, `ccm:capture-rect` (`shell/ccm.rs:251-259`) | Native: chụp view; ở P1 vẫn do `ccm.rs` gọi trực tiếp `shot.rs`, trait để sẵn cho P3 |
| `user_dir`, `resource` | `app.path()` 15 chỗ (mục 2.2) | |
| `login_item` | `ccm:login-item` (`shell/ccm.rs:186-194`) | `None` khi nền tảng không hỗ trợ |
| `read_page_storage` | `backup.readLocal` (`shell/hosts.rs:48-50`, `:335`) | Native: trả từ prefs store (SPEC-02); Tauri: từ khi có `core-prefs` (WP-02.5) cũng đọc `Prefs::snapshot()` thay eval JS |
| `quit` | `relaunch` (`shell/hosts.rs:301-306`), `update.restart` (`shell/update_host.rs:228-255`), `tray::quit` | `HostCore::shutdown()` chạy trước (gồm `Prefs::flush`), vỏ chỉ thoát process. Khôi phục backup: ghi thẳng `Prefs::import` mode thay thế ở Rust rồi `flush` **trước** `relaunch`, không dựa vào page ghi localStorage (R1A-20, `core-desk/src/backup/service.rs:144`) |
| `font_installed` | `isInstalled` đo bằng canvas (`apps/web/src/core/lib/fonts.ts:91`) | SPEC-04 mục 2.5; Tauri trả `false` (web tự đo) |
| `window_focused` | menu toast chỉ hiện khi cửa sổ không focus (`useMenuToast.ts`) | dùng bởi `hc::menu_toast` khi quyết định hiện toast có nút (SPEC-05) |

Không đưa vào `HostUi`: cửa sổ (zoom, nền, maximize), guest webview, drop paths. Đó là việc riêng của vỏ, không phải logic dùng chung.

### 4.3 Ask / reply

`AskTable` (dời từ `Shell::replies` + `ask` + `reply`, `shell/state.rs:29`, `:49-67`) nằm ở `hc::ask` nhưng **chỉ** `PageWorkspace` (Tauri và webview fallback tới P5) dùng. `host-core` không gọi `ask` trực tiếp ở đâu nữa: mọi chỗ đang gọi (`mcp.rs:37`, `links.rs:131`, `:144`, `tray_waiting.rs:127`, `remote/host.rs:80`, `host_telegram.rs:53`, `lifecycle.rs:225`) đổi sang `WorkspaceHost`.

## 5. Trait `WorkspaceHost`

### 5.1 Danh sách action thật

Nguồn: `tool_action` (`desk/mcp/pane_host.rs:12-36`), `Registry::open_from` (`desk/mcp/open.rs:90`), `orrery_action` telegram (`shell/host_telegram.rs:19-33`), deep link (`shell/links.rs:130`), remote (`shell/remote/phone_pty.rs:9`, `shell/remote/dashboard.rs:318`, `shell/remote/viewer_map.rs:213`, `shell/remote/phone_ws.rs:220`), và page đăng ký `handleOrrery` (38 action, `rg "handleOrrery\('" apps/web/src`).

| Nhóm | Action (chuỗi giữ nguyên) | Caller | Tool MCP / nguồn |
|---|---|---|---|
| Mở pane | `session.open` | MCP, URL | `open_session`; deep link `agent-monitor://` |
| Note | `owner.notify` | MCP | `notify_owner` |
| File | `workspace.show`, `file.editors` | MCP | `open_in_workspace`, `who_is_editing` |
| Session | `session.handBack`, `session.list`, `session.sendTo`, `session.close` | MCP | `hand_back`, `list_sessions` (cả `wait_session`, `desk/mcp/t_sessions.rs:167`), `send_to_session`, `close_session` |
| Run | `run.app`, `run.status`, `run.log` | MCP | `run_app`, `run_status`, `run_log` |
| Telegram | `session.status`, `session.send`, `session.sendAll`, `session.keys`, `session.tail`, `session.compact`, `session.closeOwner`, `session.focus`, `session.create`, `session.resumeList`, `session.resume`, `session.answer` | Telegram | `host_telegram.rs:19-33` |
| Phone | `ws.open`, `ws.close`, `ws.compact`, `ws.keys`, `ws.menu`, `ws.move`, `ws.rename`, `ws.reopen`, `ws.reply`, `ws.send`, `ws.snooze`, `remote.logged`, `remote.summary.get`, `remote.typed`, `checklist.run` | Phone | `remote/*` |
| Focus | `focus` (sự kiện `ccm:focus`) | Tray, deep link | `tray_waiting.rs:127`, `links.rs:144` |
| Editor | save-all (sự kiện `ccm:editor-save-all`) | Lifecycle khi thoát | `lifecycle.rs:215-230` |

Tool không đi qua `WorkspaceHost` (đã chạy trong Rust, qua `desk:mcp-desk` / `desk:mcp-screenshot`, `desk/mcp_desk/mod.rs:70-74`): `preview_layout`, `list_servers`, `free_port`, `telegram_notify`, `telegram_send`, `telegram_receive`, `disk_search`, `disk_usage`, `disk_propose_delete`, `device_screenshot` (`desk/mcp/pane_host.rs:90-93`), `todo_add`, `todo_done`, `todo_list` (`desk/mcp/t_todo.rs`).

Đếm chuẩn (R2A-18, Y10): **25 tool** trong `core-desk/src/mcp/tools.json` = **12 tool phía workspace** đi qua `WorkspaceHost` (bảng dưới, đã gồm 3 `run_*`) + **13 tool Desk** ở đoạn trên. `mcp-tools-matrix` (SPEC-09 mục 4.9) gọi đủ 25 tool ở mọi cổng **từ G3**, đánh dấu riêng tool nào phải trả lời khi page offline theo phase (cột "Bật bản Rust" bên dưới); spec khác trỏ về đây, không tự ghi số.

**Chuỗi action Rust không qua `WorkspaceHost`** (X25, R1C S6): 27 chuỗi đi thẳng kênh Desk hoặc board trong `remote`, không hỏi page. Liệt kê để bảng "action thật" đủ; test inventory (WP-01.0) đối chiếu `viewer_map.rs`, `host_telegram.rs`, `phone_ws.rs`.

| Nhóm | Chuỗi | Nguồn | Đi tới |
|---|---|---|---|
| Viewer map (phone) | `run.configs`, `run.start`, `run.stop`, `run.reload`, `run.sessions`, `run.devices`, `run.watch`, `run.unwatch`, `checklist.get`, `checklist.toggle` | `shell/remote/viewer_map.rs:116-126` | kênh `ccm:*` của Desk run / checklist |
| Viewer event (phone) | `run.event`, `run.reinstall` | `shell/remote/viewer_events.rs`, `viewer_map.rs` (chưa kiểm dòng `run.reinstall`) | event run của Desk |
| Phiên phone | `remote.off`, `device.revoked` | `shell/remote/dashboard.rs:168-171` | đóng phiên phone |
| Board workspace (phone) | `ws.get`, `ws.snapshot`, `ws.patch` | `shell/remote/phone_ws.rs:160-164`; `remote/workspace.rs:44-56` (`rev_of`, `snapshot_event`, `patch_event`) | `remote::Board` phục vụ từ summary mới nhất (`Board::publish`, `workspace.rs:98`); nguồn summary là `remote.summary.get` (page tới P5, `core-vm::derive::remote_summary` từ P5) |
| Telegram run / ảnh | `telegram.locale`, `telegram.ask`, `telegram.focus`, `telegram.screenshot`, `telegram.runConfigs`, `telegram.runStart`, `telegram.runLog`, `telegram.confirmCommand`, `telegram.bigUpload`, `telegram.user` | `shell/host_telegram.rs:236-248` | `hc::hosts::telegram` (Desk run, capture, dialog) |

**12 tool MCP phía workspace: nguồn dữ liệu và phase** (R1A-22, R1B-04). Hôm nay đều trả lời bởi page qua `installMcpCalls` (`apps/web/src/app/composables/useMcpCalls.ts:23`, gắn ở `features/workspace/composables/view/useWorkspaceView.ts:48`).

| Tool | Action | Nguồn dữ liệu Rust | Bật bản Rust |
|---|---|---|---|
| `run_app`, `run_status`, `run_log` | `run.app`, `run.status`, `run.log` | Desk run manager (`core-desk/src/run/sessions.rs`, kênh `ccm:run-sessions` `run/ipc.rs:165`); hôm nay page đọc `useRunStore` (`features/run/lib/mcpRun.ts`) | P4.0 |
| `notify_owner` | `owner.notify` | ghi chú Inbox trong `host-core` (toast + Inbox qua `core-vm::derive::inbox`) | P4.0 |
| `who_is_editing` | `file.editors` | `overlapFiles` từ git của `core-desk` + danh sách pane của `WorkspaceService` | P4.0 (phần git), đủ ở P5 |
| `open_in_workspace` | `workspace.show` | `WorkspaceService` + `UiEffects::reveal_pane` | P5 |
| `open_session` | `session.open` | `WorkspaceService` (tạo pane, spawn qua `term-core`) | P5 |
| `list_sessions`, `wait_session` | `session.list` | chỉ mục pane của `WorkspaceService` | P5 |
| `send_to_session`, `close_session`, `hand_back` | `session.sendTo`, `session.close`, `session.handBack` | `WorkspaceService` + `term-core` gõ phím (ngoại lệ 2, 5) | P5 |

### 5.2 Chữ ký

```rust
use std::time::Duration;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Caller {
    Mcp { pane: String },
    Url,
    Telegram,
    Phone,
    Tray,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkspaceAction {
    SessionOpen,
    OwnerNotify,
    WorkspaceShow,
    FileEditors,
    SessionHandBack,
    SessionList,
    SessionSendTo,
    SessionClose,
    RunApp,
    RunStatus,
    RunLog,
    SessionStatus,
    SessionSend,
    SessionSendAll,
    SessionKeys,
    SessionTail,
    SessionCompact,
    SessionCloseOwner,
    SessionFocus,
    SessionCreate,
    SessionResumeList,
    SessionResume,
    SessionAnswer,
    WsOpen,
    WsClose,
    WsCompact,
    WsKeys,
    WsMenu,
    WsMove,
    WsRename,
    WsReopen,
    WsReply,
    WsSend,
    WsSnooze,
    RemoteLogged,
    RemoteSummaryGet,
    RemoteTyped,
    ChecklistRun,
}

impl WorkspaceAction {
    pub const ALL: &'static [WorkspaceAction] = &[];
    pub fn as_str(self) -> &'static str {
        match self {
            WorkspaceAction::SessionOpen => "session.open",
            WorkspaceAction::WsMenu => "ws.menu",
            _ => "",
        }
    }
    pub fn parse(s: &str) -> Option<WorkspaceAction> {
        WorkspaceAction::ALL.iter().copied().find(|a| a.as_str() == s)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    Reply(Value),
    Offline,
}

pub trait WorkspaceHost: Send + Sync + 'static {
    fn ready(&self) -> bool;
    fn ask(&self, action: WorkspaceAction, args: Value, caller: &Caller, deadline: Duration) -> Asked;
    fn focus_terminal(&self, terminal: &str, deadline: Duration) -> bool;
    fn save_all_editors(&self, deadline: Duration) -> bool;
}
```

(`ALL` và `as_str` trong spec viết rút gọn; bản thật liệt kê đủ 38 biến thể, test 5.4 bắt thiếu.)

Quyết định:
- Giữ `args: Value` + chuỗi action ở P1: page Vue hiện nhận đúng JSON này (`{id, action, args, caller}`, `shell/mcp.rs:35`, `shell/remote/host.rs:79`, `shell/host_telegram.rs:46`). Typed args (`McpPageCall` của `packages/shared`) chuyển sang `ui-api` ở SPEC-02. Lý do: P1 không đổi hành vi, chỉ đổi chỗ đứng.
- `Asked::Offline` thay `None` / `{"ok":false,"error":"unavailable"}`; người gọi tự đổi sang mã lỗi cũ (`mcp.rs:37`, `remote/host.rs:81-82`) để giữ y nguyên chuỗi trả về.
- `deadline` do caller truyền, giữ hằng hiện có: MCP `PAGE_REPLY_MS` / `OPEN_REPLY_MS` 8 s (`desk/mcp/registry.rs:12`, `:17`), phone 4 s (`shell/remote/host.rs:13`), focus 1,5 s (`shell/tray_waiting.rs:15`).
- `caller` gửi sang page dạng `{"source": "mcp", "pane": ..}` như `shell/mcp.rs:35`; web kiểm `source` (`apps/web/src/core/composables/useOrreryApi.test.ts:25-27`).

### 5.3 Ai cài `WorkspaceHost`

| Cài đặt | Phase | Cách làm |
|---|---|---|
| `PageWorkspace` (`hc::workspace::page`, file `apps/core/crates/host-core/src/workspace/page.rs`; vỏ Tauri và webview fallback trong app native) | P1 đến P5 | `ask` = `AskTable::ask(ui, "ccm:orrery", {id, action, args, caller})` tới `Target::Main`; `ready` = `ui.has_main()` (giống `state.rs:57`); `focus_terminal` = ask `ccm:focus`; `save_all_editors` = logic `lifecycle::save_all` (`lifecycle.rs:215-240`), hỏi **mọi** slot có editor dirty (SPEC-07) |
| `FakeWorkspace` (`hc::testing`) | P1 | Bảng action → `Value` cố định + ghi lại lời gọi; mặc định `Offline` |
| `WorkspaceService` (`hc::workspace::service`, thư mục `apps/core/crates/host-core/src/workspace/service/`; chủ duy nhất WP-01.14, bật bên thực thi WP-01.18) | P4.0 khung + action không cần pane; P5 bên thực thi đủ 38 action | **Một bản cài Rust cho cả Windows và macOS** (X4). Giữ instance sống `core_vm::workspace::WorkspaceModel` (layout, tab, pane, chỉ mục session), ghi chú Inbox, cache run; chạy trên `host-rt`, không chờ UI thread nên UI bận (modal) không làm MCP `unavailable`. Gõ phím qua `term-core`. Hiệu ứng UI qua `UiEffects`. Persist layout vào `ccm.workspace.panes` qua `core-prefs` cùng JSON với web. Từng ngoại lệ core principle có test riêng một lần (không nhân 2 nền tảng) |
| `RoutedWorkspace` (`hc::workspace::routed`, file `host-core/src/workspace/routed.rs`) | P3 đến P5 | Cài `WorkspaceHost` cho app native trong giai đoạn lai; `HostCore` tự dựng khi vỏ gọi `attach(ui, ShellKind::Native(fx))` (SPEC-00 mục 5.2, R2A-09). Bảng `action -> Route { Native, Page }` theo phase (sinh từ cột "Nhóm, bật lúc" của mục 13 và bảng 12 tool ở 5.1); `Native` gọi `WorkspaceService`, `Page` gọi `PageWorkspace` nói với instance Vue fallback. Khung có từ P3 (WP-01.14a, mọi action `Route::Page`); P4.0 thêm route `Native` cho nhóm A. Trang đang là bên thực thi `Page` được ghim, không bị pool huỷ (SPEC-07). Test `workspace_routing_matrix` cho từng phase P3 đến P11 (R1B-04) |

Trước P5 page Vue vẫn là bên thực thi các action cần pane (như hôm nay); `WorkspaceService` đã có code + golden (ghi phản hồi của `PageWorkspace` cho từng action từ fixture `seed workspace`, so với `WorkspaceService` cùng input), chỉ đổi `Route` khi workspace native xong ở P5.

### 5.4 `WorkspaceBridge` cho MCP

```rust
pub struct WorkspaceBridge {
    core: std::sync::Weak<HostCore>,
}

impl core_desk::mcp::registry::Bridge for WorkspaceBridge {
    fn ask(&self, action: &str, args: serde_json::Value, pane: &str, timeout_ms: u64) -> serde_json::Value {
        let Some(core) = self.core.upgrade() else { return unavailable() };
        let Some(action) = WorkspaceAction::parse(action) else { return failed() };
        let caller = Caller::Mcp { pane: pane.to_owned() };
        match core.workspace().ask(action, args, &caller, std::time::Duration::from_millis(timeout_ms)) {
            Asked::Reply(v) => v,
            Asked::Offline => unavailable(),
        }
    }

    fn desk(&self, channel: &str, call: serde_json::Value) -> serde_json::Value {
        let Some(core) = self.core.upgrade() else { return failed() };
        core.call_inside(channel, serde_json::json!([call, { "deps": "native" }])).unwrap_or_else(|_| failed())
    }

    fn note(&self, note: serde_json::Value) {
        if let Some(core) = self.core.upgrade() {
            core.post_to_serve(&note);
        }
    }
}
```

Giữ đúng hành vi `ShellBridge` (`shell/mcp.rs:32-49`): desk gọi với `{"deps":"native"}`, note gửi vào serve qua control pipe (`shell/serve.rs:92-96`). `McpLink` hiện là `static OnceLock` (`shell/mcp.rs:22`); đổi thành field `HostCore::mcp: OnceLock<McpLink>` để test chạy nhiều `HostCore` song song.

## 6. `HostCore`

```rust
pub struct HostCore {
    cfg: HostConfig,
    ui: std::sync::OnceLock<std::sync::Arc<dyn HostUi>>,
    workspace: std::sync::OnceLock<std::sync::Arc<dyn WorkspaceHost>>,
    desk: core_desk::Desk,
    serve: std::sync::Mutex<Option<serve::Serve>>,
    pty: pty::PtyHost,
    look: std::sync::Mutex<appearance::Store>,
    asks: ask::AskTable,
    mcp: std::sync::OnceLock<mcp::McpLink>,
    vault: std::sync::OnceLock<vault::Vault>,
    prefs: core_prefs::Prefs,
    effects: std::sync::OnceLock<std::sync::Arc<dyn UiEffects>>,
    monitor: std::sync::OnceLock<monitor::Pump>,
    remote: std::sync::OnceLock<remote::Remote>,
    disk: std::sync::OnceLock<disk::DiskServices>,
    preview: std::sync::OnceLock<preview::PreviewState>,
    links: links::LinkRate,
    quitting: std::sync::atomic::AtomicBool,
    stopped: std::sync::atomic::AtomicBool,
    before_stop: std::sync::Mutex<Vec<Box<dyn FnOnce() + Send>>>,
}
```

- `prepare` / `attach` / `shutdown`: SPEC-00 mục 5.2. Chữ ký duy nhất `attach(ui: Arc<dyn HostUi>, shell: ShellKind)`; `ShellKind::Page(w)` đặt `workspace = w`, `ShellKind::Native(fx)` đặt `effects = fx` và `workspace = RoutedWorkspace` (Y7, R2A-09).
- `ui()` / `workspace()` trước `attach` trả `NullUi` / `NullWorkspace` (mọi hỏi trả `None` / `Offline`), để code chạy được trong cửa sổ khởi động.
- Module (c) nhận `&HostCore` thay `&AppHandle`. Module có thread nền (disk, remote, episodes) giữ `Weak<HostCore>` để `shutdown` không bị vòng tham chiếu giữ lại.
- Trong Tauri: `struct Shell { core: Arc<HostCore>, webview_dir, init_script }` + `impl Deref for Shell { type Target = HostCore; }`. Lý do: 66 chỗ `app.state::<Shell>()` vẫn biên dịch trong lúc dời dần, mỗi WP sửa ít file.
- Chiến thuật giữ đường dẫn: sau khi dời `x.rs`, vỏ khai báo `use host_core::x;` ở gốc crate (`shell/main.rs`) thay `mod x;`, nên mọi `crate::x::...` cũ vẫn trỏ đúng. Xoá các `use` này dần ở WP-01.11.

## 7. Giữ `ccm.rs` dispatch cho webview

Hiện `ccm::dispatch` (`shell/ccm.rs:123-324`) có 3 tầng: kênh cục bộ (46 kênh, `LOCAL` `:15-62`), module shell (`files_ipc`, `remote`, `disk_*`, `chat_ipc`, `sys_sample`, `preview_ipc`, `:273-321`), còn lại vào Desk (`:322`).

Đích sau WP-01.11:

```rust
pub enum CallerPage<'a> {
    Main,
    Compact,
    Other(&'a str),
}

pub fn dispatch(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[serde_json::Value]) -> Result<serde_json::Value, HostError>;
pub fn handles(channel: &str) -> bool;
```

- `host_core::ipc::dispatch` gom tầng 2 + tầng 3 + các kênh cục bộ không cần cửa sổ: `ccm:pty-endpoint`, `ccm:editor-dirty`, `ccm:editor-save-reply`, `ccm:pick-folder`, `ccm:open-external`, `ccm:appearance`, `ccm:locale`, `ccm:login-item`, `ccm:orrery-reply`, `ccm:focus-reply`, `ccm:menu-toast-sync`, `ccm:badge`, `ccm:tray-waiting`, `ccm:clipboard-image*`, `ccm:remote-*`.
- `apps/shell/src/ccm.rs` chỉ còn: kiểm trust (`:328`), kênh cửa sổ (`shell:window`, `ccm:window`, `ccm:zoom`, `ccm:window-bg`), guest (`shell:guest`, `ccm:capture-guest`), `ccm:capture-rect`, `ccm:drop-paths`; mọi kênh khác chuyển `host_core::ipc::dispatch` trong `spawn_blocking`.
- Quy tắc chỉ cửa sổ `main` trả lời ask (`answers_asks`, `shell/ccm.rs:119-121`) giữ qua `CallerPage::Main`.
- Chuỗi lỗi giữ y hệt (`"not ported: <c>"`, `"denied"`, `"no window"`) để `apps/web` không đổi.
- Test giữ: `the_local_channels_exist_in_the_generated_shim` (`shell/ccm.rs:361-367`), `the_desk_channels_exist_in_the_generated_shim` (`shell/desk.rs:179-187`). Thêm: mọi kênh trong `apps/shell/src/shim.js` có người nhận (vỏ hoặc `host_core::ipc::handles` hoặc `Desk::channels`).
- Bridge webview của app native (SPEC-07) gọi cùng `host_core::ipc::dispatch`, nên kênh `ccm:*` chỉ có 1 bản cài.

## 8. Gói việc WP-01.x

Quy tắc chung mỗi WP:
- Không comment trong code (rule chủ nhân). Lý do / bất biến ghi vào `.code_index/` hoặc file này.
- Test cũ của module dời đi theo module, không sửa assertion; chỉ đổi đường `use`.
- Cột "xong khi" tách 2 phần (Z2). **Agent:** việc agent code tự chạy và tự đóng được trong WP: `cargo test --locked -j 4 -p <crate>` ở `apps/core`, `cargo test --locked -j 4` ở `apps/shell`, `npm run qa -- --no-e2e`, `node scripts/index-check.mjs`; agent tự build debug / QA và chạy E2E nhóm của WP (CDP ở P1, native từ P3) trong giới hạn 90% CPU / RAM (R3 C31, cho phép riêng dự án này). **Cổng:** phần chạy ở cổng bằng `node scripts/gate.mjs G<n> --os <win|mac>` (SPEC-09, Z7), kết quả lưu `docs/qa/native/gates/`. Không chạy test nặng ngoài lệnh ghi trong WP. Không build bản phát hành.
- Cột "máy": `any` = Rust dùng chung, agent chạy trên máy nào cũng được (mặc định máy Mac); WP chạm code riêng Windows (`jobs/windows.rs`, mutex, `pty_win.rs`) thì phần cổng chạy `cargo test` trên cả máy Windows. `win` / `mac` = chỉ máy đó build được.
- `Cargo.lock` của `apps/core` và `apps/shell` cập nhật trong cùng WP.
- Cỡ: S ≤ 2 ngày, M 3 đến 6 ngày, L > 6 ngày (thang chung ở `EXECUTION.md`).

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| 01.S8 | P0 | any | Spike giữ session PTY (X1, Z1) `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` | `spikes/native/s8-pty-keep/*` (bản sao tối thiểu `core-pty` + host giả, không chạm `apps/`), `spikes/native/s8-pty-keep/REPORT.md` | 1. stdin EOF sau `init` có `keep` thì hub giữ session tối đa `CCM_PTY_GRACE` (10 phút, câu `grace` `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`). 2. Ghi `pty-session.json` quyền 0600, ghi nguyên tử (tệp tạm + rename). 3. Host giả `adopt` bằng token, nhận replay từ ring. 4. Giết host (`kill -9` trên mac, End task trên Windows), mở lại host trong 30 s, gắn lại đủ 6 pane. 5. Hết hạn không ai gắn thì `orrery-core` thoát, không còn process con mồ côi | Kịch bản PLAN mục 5 hàng S8: 6 pane (shell + Claude Code đang chạy); `cargo test -j 4` trong thư mục spike cho bước 1, 2, 5; đếm process con sau hạn bằng `ps` / `tasklist` ghi vào REPORT | **Agent:** `cargo test -j 4` của spike xanh trên máy đang chạy; `REPORT.md` ghi số đo đủ 4 điều kiện S8 (đủ 6 pane, replay, không mồ côi, file 0600) cho nền tảng đó. **Cổng:** G0 chạy lại kịch bản trên máy còn lại (Windows + mac); chủ nhân ghi "duyệt" trong `REPORT.md`; hỏng thì theo PLAN mục 5 (phương án `--resume`) | không | M |
| 01.V | P1 | any | Sửa vault không tạo master key khi đọc Keychain lỗi (X12, R1B-01). **Trạng thái kiểm 09/12/2026** (commit `41545980`, `apps/shell/src/vault.rs`): bước 1, 2, 5 **đã có** (`Secrets::get` trả `Result<Option<String>, SecretsError>`, `master()` trả `None` khi lỗi nên `available()` = false, key legacy không bị ghi đè, 10 test L0 xanh); bước 3 (dấu vân tay) và bước 4 (notification + Diagnostics) **chưa có**, commit chỉ log 1 lần qua `log_read_failure` | `apps/shell/src/vault.rs`, `apps/shell/src/hosts.rs` (`keychain.available`, `:312`), Diagnostics (`apps/shell/src/hosts.rs` mục `diagnostics`) | 1. (đã có) `Secrets::get` trả `Result`; `Keyring::get` map `NoEntry` thành `Ok(None)`. 2. (đã có) `Vault::master(create)` chỉ sinh key mới khi `Ok(None)`. 3. Lưu dấu vân tay key (8 byte đầu SHA-256) ở `ccm/vault.id`; key đọc được khác dấu vân tay thì không seal gì mới, báo cảnh báo. 4. Lỗi đọc: báo user 1 lần (notification + dòng Diagnostics) và thử lại ở lần gọi sau, không cache trạng thái lỗi vĩnh viễn. 5. (đã có) `available()` trả `false` khi lỗi | L0 với `Secrets` giả: `Err(Denied)` thì `available() == false` và không có lời gọi `set`; `Err` rồi `Ok(Some)` vẫn giải được giá trị `o1:` cũ; `Ok(None)` mới tạo key; dấu vân tay lệch thì không seal; lỗi đọc gửi đúng 1 notification | **Agent:** `cargo test --locked -j 4` ở `apps/shell` xanh (10 test cũ + test bước 3, 4). **Cổng:** G1 test máy thật Keychain theo SPEC-09 mục 7.3 (4.1 ad-hoc, rồi bản ký khác, bấm Deny và Always Allow); không đường nào ghi đè `safe-storage-key`; có trong bản theo câu `vault` | không | S |
| 01.0 | P1 | any | Khung crate + quy tắc tầng | `apps/core/Cargo.toml`, `crates/host-core/{Cargo.toml,src/lib.rs,src/ui.rs,src/effects.rs,src/workspace/mod.rs,src/facade.rs,src/testing.rs}`, `crates/layer-rules/*`, `apps/shell/Cargo.toml`, `scripts/qa-fast.mjs` | 1. Thêm member. 2. Viết trait `HostUi`, `UiEffects`, `WorkspaceHost`, `WorkspaceAction` đủ 38 biến thể (trong `workspace/mod.rs`), `NullUi`, `FakeUi`, `FakeEffects`, `FakeWorkspace`; module `facade` rỗng. 3. Shell thêm path dep. 4. `layer-rules` với bảng chuẩn SPEC-00 mục 3.1 (gồm quét thread / IO crate thuần, quét `ffi-swift` chỉ dùng `facade`). 5. Map `Cargo.toml` → `layer-rules` trong `qa-fast` | `layer-rules`; test object-safe (`Arc<dyn HostUi>`, `Arc<dyn UiEffects>`); test `WorkspaceAction::parse(as_str(a)) == a` cho mọi biến thể; test so `WorkspaceAction::ALL` với danh sách `handleOrrery('..')` quét từ `apps/web/src` + action từ `pane_host.rs`, `host_telegram.rs`, `remote/`; test inventory 27 chuỗi không qua `WorkspaceHost` (mục 5.1) | **Agent:** `cargo test --locked -j 4` ở `apps/core` và `apps/shell` xanh; `cargo test --locked -j 4 -p layer-rules` xanh; bản Tauri không đổi hành vi (không file nào ngoài danh sách bị sửa). **Cổng:** G1 | không | S |
| 01.1 | P1 | any | Dời module (a) lá | ~25 file mục 3.1 có WP 01.1 | 1. `git mv` sang `host-core/src/`. 2. Sửa `crate::` nội bộ. 3. `state::lock` → `hc::sync::lock`. 4. `APP_VERSION` thành tham số; giữ `env!` ở vỏ. 5. `webstorage::loaded` ở lại vỏ. 6. Vỏ `use host_core::{appearance, config, log, ...};` | Test của các file dời (vd `config.rs` uuid, `presets.rs`, `vault.rs`, `worktree/tests.rs`) chạy trong `host-core`; `the_app_version_is_the_shell_package_version` (`shell/config.rs:191-195`) ở lại vỏ; số `#[test]` trước / sau không giảm | **Agent:** `cargo test --locked -j 4 -p host-core` và `cargo test --locked -j 4` ở `apps/shell` xanh; E2E `t1.cjs`, `window-restore.cjs` (R3 C31). **Cổng:** G1 bộ CDP so mốc 4.1 | 01.0 | M |
| 01.2 | P1 | any | `HostCore` + `TauriUi` | `host-core/src/{core.rs,ask.rs,sync.rs}`, `shell/{state.rs,main.rs,tauri_ui.rs}` | 1. `HostCore::prepare` nhận `HostConfig`; chuyển `Serve`, `PtyHost`, appearance, ask table, cờ, hook `before_stop` (`state.rs:18-34`). 2. `Shell` thành wrapper `Deref`. 3. `TauriUi` cài đủ `HostUi` bằng plugin dialog / notification / opener / autostart, `mac_confirm` dời vào đây. 4. `main.rs` gọi `prepare` rồi `attach(TauriUi, ShellKind::Page(NullWorkspace))` trong `setup` (WP-01.4 đổi sang `PageWorkspace`) | `link_slots_allow_ten_a_minute` (`state.rs:100-109`) dời theo; test mới `HostCore::shutdown` idempotent với `FakeUi` (hook chạy 1 lần, theo thứ tự) | **Agent:** test trên xanh; E2E `t1.cjs`, `window-restore.cjs` (app mở, thoát sạch; theo `agentBuild`). **Cổng:** G1 | 01.1 | M |
| 01.3 | P1 | any | Đường event + Desk wiring | `host-core/src/desk_wire.rs`, `shell/desk.rs`, `shell/ccm.rs` | 1. `boot`, `env_for`, `wire`, `call_inside*`, `allow_answer`, `error_text` (`desk.rs:16-120`) sang `hc::desk_wire`. 2. `HostCore::emit` = hiệu ứng phụ remote (`desk.rs:57-62`) rồi `ui.emit(Target::Pages, ..)`. 3. `DeskIo` cài trên `HostCore` với caller `Option<String>`. 4. Vỏ giữ `desk::dispatch` cho page | Test cũ `desk.rs:139-177` dời; `the_desk_channels_exist_in_the_generated_shim` ở lại vỏ; test mới: emit qua `FakeUi` ghi đúng `Target::Pages` và gọi remote hook với `prompts::CHANGED` | **Agent:** test trên xanh; E2E `v109-notify.cjs`, `v114-prompts.cjs` (R3 C31). **Cổng:** G1 | 01.2 | S |
| 01.4 | P1 | any | `WorkspaceHost` + MCP + `PageWorkspace` | `host-core/src/{mcp.rs,workspace/page.rs}`, `shell/{mcp.rs,page_workspace.rs,ccm.rs,links.rs,tray_waiting.rs,host_telegram.rs,remote/host.rs}` | 1. `mcp.rs` sang `hc::mcp` với `WorkspaceBridge` (mục 5.4); `LINK` static thành field. 2. `PageWorkspace` viết ở `host-core/src/workspace/page.rs` (dùng chung với instance fallback của app native), dùng `AskTable`; vỏ `page_workspace.rs` chỉ nối vào `TauriUi`. 3. Đổi 6 chỗ gọi `Shell::ask` sang `core.workspace().ask(..)` (mục 4.3). 4. `ccm:orrery-reply`, `ccm:focus-reply` gọi `core.asks().reply` | `the_config_names_the_env_not_the_token` (`shell/mcp.rs:95-100`) dời; test mới: `WorkspaceBridge` + `FakeWorkspace` trả `Offline` → `{"ok":false,"error":"unavailable"}` đúng như `mcp.rs:37`; `Caller` sinh đúng JSON `{"source":"mcp","pane":..}`; test `desk/mcp/tests_rpc.rs` vẫn xanh | **Agent:** test trên xanh; E2E `v80-mcp.cjs`, `agent-api.cjs`, `links.cjs`, `v49-open.cjs` (R3 C31). **Cổng:** G1 | 01.3 | M |
| 01.5 | P1 | any | PTY + serve + episodes | `host-core/src/{pty/*,serve.rs,episodes.rs}`, `shell/{pty.rs,serve.rs,episodes.rs,folder_pick.rs}` | 1. `PtyHost::new` nhận `origins: Vec<String>` (thêm sẵn `orrery-native://app`, SPEC-00 mục 2.4) và `mcp: Weak<HostCore>`. 2. `Serve::start` nhận `picker: Option<Picker>` do vỏ đưa (`folder_pick::picker`). 3. `episodes::sink` dùng `Weak<HostCore>` | Test `pty.rs` (resolve, live_roots), `serve.rs:115-138`, `episodes` dời; test mới: `init` gửi đủ 3 origin; `core-pty` test origin `orrery-native://app` được chấp nhận khi có trong danh sách | **Agent:** `cargo test --locked -j 4 -p host-core -p core-pty` xanh; E2E `core-pty.cjs`, `term-ime.cjs`, `project-panes.cjs`, `v51-compact.cjs` (R3 C31). **Cổng:** G1 (cả máy Windows: `pty_win`) | 01.4 | M |
| 01.6 | P1 | any | Host methods của Desk | `host-core/src/hosts/{mod,run,devices,extra,telegram}.rs`, `update.rs`, `notice.rs`, `collector.rs`; vỏ `hosts.rs`, `host_*.rs`, `update_host.rs`, `notice.rs`, `collector.rs` | 1. `hosts::call(core, caller: Option<&str>, method, p)` (`shell/hosts.rs:324-369`). 2. `confirm` 2 / 3 nút thành `HostCore::confirm(Confirm)`. 3. `path()` → `ui.user_dir`. 4. `backup.readLocal` → `ui.read_page_storage(3 s)` (`hosts.rs:19`). 5. `relaunch` → `core.shutdown(); ui.quit(true)` | Toàn bộ test `hosts.rs:371-418`, `host_*_tests.rs`, `update_host` dời; test mới với `FakeUi`: `keychain.unseal` lỗi legacy hiện đúng 1 notification; `buildClean.confirm` trả 0 / 1 theo index nút; `CCM_E2E_CONFIRM` thắng UI | **Agent:** test trên xanh; E2E `v111-export.cjs`, `run.cjs`, `devices.cjs`, `v97-device.cjs`, `extensions.cjs`, `github-accounts.cjs` (R3 C31). **Cổng:** G1 | 01.5 | L |
| 01.7 | P1 | any | Remote | `host-core/src/remote/**` (118 file), vỏ `remote/host.rs`, `remote/awake.rs`, `ccm.rs`, `scripts/qa-remote.mjs`, `scripts/jin-scripts.json` (mục `qa-remote`) | 0. `rg "tauri" apps/shell/src/remote` ghi số file vào báo cáo WP. 1. `git mv shell/src/remote host-core/src/remote` (commit riêng). 2. `AppHost` → `CoreHost` (mục 3.3). 3. `dispatch_with`, `pane_link::call`, `host::{install, shutdown, run_event, prompts_changed, viewer_event, ask_device}` đổi `&AppHandle` → `&HostCore`. 4. `browser_args` ở vỏ. 5. Sửa `scripts/qa-remote.mjs` phần `rust` cùng commit `git mv` (Y8, R2B-01): đổi thành `cargo test --locked -j 4 -p host-core remote::` với `cwd: apps/core`, đọc dòng tổng kết của cargo, **tổng test pass = 0 là FAIL**, in số test chạy. 6. Sửa mô tả `qa-remote` trong `scripts/jin-scripts.json` theo lệnh mới (R3-19) | 393 test `remote/` chạy trong `host-core`; `remote/test_util.rs` không cần Tauri; test mới: `CoreHost::ask` khi `FakeWorkspace` offline trả `Asked::Offline`; `confirm_pair` bị chặn khi `CCM_E2E_CONFIRM` ở bản release (`remote/host.rs:29-31`); chạy `qa-remote.mjs` với bộ lọc cố tình sai phải ra FAIL | **Agent:** `cargo test --locked -j 4 -p host-core remote::` báo 393 test; `node scripts/qa-remote.mjs` báo đúng 393 (không 0); E2E `v97-remote.cjs`, `v98-remote-next.cjs`, `push.cjs`, `v113-connect.cjs` (R3 C31). **Cổng:** G1; E2E host thật `remote-host-real` thuộc SPEC-09 WP-09.11 ở G3 | 01.6 | L |
| 01.8 | P1 | any | Files, chat, preview, bug report | `host-core/src/{ipc/files.rs,ipc/chat.rs,preview/*,bug_report.rs}`; vỏ tương ứng | 1. Dời `preview_access/files/grants/watch/serve/text` (a). 2. `preview_host`, `preview_ipc` đổi emit sang `Target::Owner`. 3. `files_ipc`, `chat_ipc`, `bug_report` đổi dialog / download dir / reveal sang `HostUi` | Test `preview_host_tests.rs`, `preview_serve_tests.rs`, `chat_ipc`, `bug_report` dời; test mới: `preview_ipc` watch đẩy `ccm:preview-changed` tới đúng owner qua `FakeUi` | **Agent:** test trên xanh; E2E `v111-preview.cjs`, `flutter-preview.cjs`, `drawable-preview.cjs`, `v90-bug-report.cjs`, `v109-chat-view.cjs`, `v111-commit-chat.cjs`, `file-editor.cjs` (R3 C31). **Cổng:** G1 | 01.6 | M |
| 01.9 | P1 | any | Disk | `host-core/src/disk/**` (24 file `disk_*`, `sys_sample.rs`), vỏ `ccm.rs`, `main.rs` | 1. Dời 11 file (a). 2. `AppDeps` của `Service` giữ `Weak<HostCore>`. 3. `ask_buttons` → `HostCore::confirm` N nút. 4. `manage`, `start`, `stop` (`disk_map.rs:821`, `:882`; `disk_organize.rs:931-936`; `disk_clean.rs:1336`; `disk_snap.rs:673`) đổi sang `HostCore`. 5. 6 cặp `handles`/`dispatch` gom vào `hc::disk::dispatch` | Test `disk_*_tests.rs` (≈ 1 500 dòng) dời; test mới: `disk_clean` xoá chỉ khi `FakeUi::confirm` trả nút OK; `disk_propose_delete` qua MCP + `FakeUi` | **Agent:** test trên xanh; E2E `v101-*.cjs` (14 script, R3 C31). **Cổng:** G1 (cả máy Windows: đường dẫn ổ đĩa) | 01.6 | L |
| 01.10 | P1 | any | Lifecycle, power, toast, menu toast, tray waiting, links | `host-core/src/{lifecycle.rs,power.rs,toast.rs,menu_toast.rs,tray_waiting.rs,links.rs}`; vỏ giữ phần hiện toast / tray / single instance | 1. Logic thuần dời. 2. Hiện toast và toast có nút qua `HostUi::notify` / `withdraw`. 3. `confirm_quit` thành `async fn HostCore::confirm_quit()` chạy trên `host-rt`, vỏ nhận kết quả qua job / callback, không gọi từ UI thread (R1A-16, SPEC-00 T4); `save_all` qua `WorkspaceHost::save_all_editors`. 4. `links::handle` dùng `WorkspaceHost` | Test `lifecycle.rs:374-516`, `toast`, `menu_toast`, `tray_waiting`, `links` dời; test mới: `confirm_quit` hỏi đúng khi `FakeWorkspace::save_all_editors` trả false; gọi `confirm_quit` từ thread đánh dấu UI không deadlock (`FakeUi::is_ui_thread`); deep link mở khi `ready()` false thì xếp hàng như `LinkGate` | **Agent:** test trên xanh; E2E `v100-menu-toast.cjs`, `v80-toasts.cjs`, `wp112e-notify.cjs`, `links.cjs` (R3 C31). **Cổng:** G1 | 01.4, 01.6 | M |
| 01.11 | P1 | any | `host_core::ipc::dispatch`, `ccm.rs` mỏng | `host-core/src/ipc/mod.rs`, `shell/ccm.rs`, `shell/main.rs` | 1. Gom tầng 2 + 3 + kênh cục bộ không cần cửa sổ (mục 7). 2. Xoá các `use host_core::x` tạm ở gốc vỏ, sửa đường dẫn thật. 3. Xoá `Deref` của `Shell`. 4. Test liệt kê kênh | `ccm.rs:339-367` giữ; test mới: mọi kênh trong `shim.js` có người nhận; `CallerPage::Compact` không trả lời ask | **Agent:** test trên xanh; `apps/shell` chỉ còn file loại (b) mục 3.4; E2E smoke `p2.cjs` đến `p6.cjs`, `tier2.cjs` (R3 C31). **Cổng:** G1 chạy đủ bộ CDP so mốc 4.1 | 01.7, 01.8, 01.9, 01.10 | M |
| 01.12 | P1 | any | Tap monitor có quyền đủ | `apps/core/crates/core-http/src/tap.rs`, `core-serve/src/lib.rs` (`TapSink`), `host-core/src/monitor.rs` | 1. Kiểu năng lực `TrustedTap` (không dùng cargo feature, R1A-28): `TapSink` của `run_embedded` trao `TrustedTap` đúng 1 lần; `TrustedTap::filtered()` sinh `StoreTap` bản lọc cho remote; không có constructor công khai khác. 2. `HostCore::monitor()` trả `attach` (snapshot + đăng ký) và `send` đủ `ClientMessage`. Pump đặt ở WP-02.7 (SPEC-02) | `core-http` test: bản lọc vẫn từ chối loại ngoài `TAP_ALLOWED` (`tap.rs:11`); `TrustedTap` nhận; remote chỉ cầm bản lọc; doc test `compile_fail` không tạo được `TrustedTap` ngoài `core-http` | **Agent:** `cargo test --locked -j 4 -p core-http -p core-serve -p host-core` xanh. **Cổng:** G1 | 01.5 | S |
| 01.13 | P1 | any | Headless G1 | `host-core/tests/headless.rs` | 1. `HostCore::prepare` với data dir tạm, `CCM_PORT=0`. 2. `attach(FakeUi, ShellKind::Page(FakeWorkspace))`. 3. Lấy token qua `Registry` (mô phỏng pane spawn). 4. Gọi `/mcp` bằng HTTP: `tools/list`, `list_servers`, `todo_add` / `todo_list`, `list_sessions` (FakeWorkspace trả danh sách), `open_session` (FakeWorkspace offline → `unavailable`). 5. Đếm `Arc::strong_count == 1` sau `shutdown` | Như bước 4, 5; kiểm không có request nào tới `FakeUi` ngoài `emit` | **Agent:** `cargo test --locked -j 4 -p host-core --test headless` xanh (điều kiện 4 mục 1). **Cổng:** G1 | 01.11, 01.12 | M |
| 01.14a | P1 | any | Khung `RoutedWorkspace` (cuối P1, dùng từ P3; R3-17) | `apps/core/crates/host-core/src/workspace/routed.rs`, `host-core/src/core.rs` (`ShellKind`) | 1. `ShellKind::{Page, Native}`, `attach` theo SPEC-00 mục 5.2. 2. `RoutedWorkspace` với bảng `action -> Route`, khung chỉ có `Route::Page` tới `PageWorkspace` (của instance Vue fallback ở app native). 3. `NullEffects` cho `ShellKind::Page` | `workspace_routing_matrix` dòng P3 (38 action đều `Page`); headless `attach(FakeUi, ShellKind::Native(FakeEffects))` trả `Offline` khi chưa có page | **Agent:** `cargo test --locked -j 4 -p host-core` xanh, gồm 2 test trên; bản Tauri không đổi (vẫn `ShellKind::Page`). **Cổng:** G3 app native P3 trả lời MCP qua page như bản Tauri (R2A-09) | 01.13 | S |
| 01.14 | P4.0 | any | `WorkspaceService` + route P4.0 + bảng action. **Chủ duy nhất** của `WorkspaceService` (Z3); SPEC-08a WP-08.P5.5 chỉ còn phần `ui-api` workspace + test MCP và trỏ về đây | `apps/core/crates/host-core/src/workspace/service/{mod,route,model,index}.rs`, `host-core/src/workspace/actions.rs`, `host-core/src/workspace/routed.rs` | 1. `WorkspaceService` giữ `core_vm::workspace::WorkspaceModel` (WP-02.11), cài `WorkspaceHost`. 2. Bảng route theo phase sinh từ mục 13 (cột "Nhóm, bật lúc") và 12 tool ở 5.1. 3. Bảng action D24 (38 action + 27 chuỗi mục 5.1, phần SVC-007 của 08a). 4. D16 (`run_*`, `notify_owner`, git của `who_is_editing`). 5. Golden phản hồi: ghi phản hồi `PageWorkspace` cho từng action trên fixture `seed workspace` (Tauri, 4.2.x), test so với `WorkspaceService` | `workspace_routing_matrix` (P3 đến P11); golden phản hồi 38 action (`host-core/tests/routing.rs`); test inventory đối chiếu `viewer_map.rs`, `host_telegram.rs`, `phone_ws.rs`; headless: MCP `run_*` / `notify_owner` trả lời khi `PageWorkspace` offline | **Agent:** `cargo test --locked -j 4 -p host-core` xanh (3 nhóm test trên); nhóm action "P4.0" ở bảng 5.1 và mục 13 trả lời không cần page. **Cổng:** G4 `mcp-tools-matrix` (25 tool) trên app native cả 2 nền tảng | 01.14a, WP-02.11 | M |
| 01.15a | P4.0 | any | Dịch vụ nền nhóm A: chuỗi notify + push | `host-core/src/services/{notify,badge,toast,inbox,push}.rs`, `hc::menu_toast`, `hc::tray_waiting` | Dòng D1 đến D7, D10, D23 mục 13. Mỗi dịch vụ: bản Rust + cờ `__ccmShell.native.<id>` (cột `id` mục 13) tắt composable trùng trong instance `embed=app` (SPEC-07 `nativeOwns(id)`) | Theo cột Test mục 13; E2E `v109-notify.cjs`, `v100-menu-toast.cjs` (bản Tauri), kịch bản native SPEC-09; đếm 1 nguồn badge / tray / notification | **Agent:** `cargo test --locked -j 4 -p host-core -p core-vm` xanh cho mọi dòng của gói; mỗi dòng đặt cờ. **Cổng:** G4 `services-always-on` + đếm 1 nguồn badge / notification trên cả 2 nền tảng; instance không còn chạy bản trùng | 01.14, WP-02.8, WP-02.18 | L |
| 01.15b | P4.0 | any | Dịch vụ nền nhóm A: còn lại | `host-core/src/services/{ci,checkpoints,break,away}.rs`, `hc::bug_report`, `hc::update`, `hc::remote::install`, `hc::links`, `hc::crash` | Dòng D8, D9, D11 đến D15, D25 mục 13; cờ như 01.15a | Theo cột Test mục 13; `qa-remote` khi chưa mở cửa sổ (D15) | **Agent:** `cargo test --locked -j 4 -p host-core -p core-vm` xanh; `node scripts/qa-remote.mjs` xanh. **Cổng:** G4 `services-always-on`, `remote-host-real` khi chưa mở cửa sổ | 01.14, WP-02.18 | M |
| 01.16 | P4.0 | any | Dịch vụ nền nhóm B, cần pane (code P4.0, bật ở WP-01.18) | `host-core/src/services/*`, `hc::hosts::telegram`, `core-vm::derive::{remote_summary,status}` (SPEC-02) | Dòng D17 đến D22 mục 13. Bản Rust đủ, đặt `Route::Page` tới P5 (WP-01.18 đổi `Route::Native`) | Golden từ test gốc (`remoteSummary.test.ts`, `useRemoteSummary.test.ts`, `useRemotePhone.test.ts`, `telegramInbound.test.ts`); golden phản hồi WP-01.14 | **Agent:** `cargo test --locked -j 4 -p host-core -p core-vm` xanh, golden xanh với `Route::Page`. **Cổng:** G4 `remote-host-real` + `qa-remote` xanh với `Route::Page` | 01.14, WP-02.11, WP-02.18 | L |
| 01.17 | P1 | any | Chế độ giữ session PTY (X1, Y2) `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` | `apps/core/crates/core-pty/src/{server.rs,hub/mod.rs,jobs/windows.rs,jobs/unix.rs,session_file.rs}`, `host-core/src/pty/*`, `term-proto` | 1. `init` thêm `keep {grace_ms, token_file}`. 2. Stdin EOF sau `init` có `keep`: hub chuyển `detached` thay `shutdown` (`hub/mod.rs:245`), đếm ngược `CCM_PTY_GRACE`. 3. `orrery-core` ghi **`pty-session.json`** (0600, ghi nguyên tử; `{pid, port, token, graceUntil, proto, channel, version}`), chỉ nó ghi / xoá; message `adopt {proto_version, channel}` qua WS control. `instance.json` thuộc `core-instance` (SPEC-10), không có mục PTY. 4. Job object giữ bởi chính `orrery-core`. 5. `PtyHost::prepare` theo thứ tự SPEC-00 mục 2.4 bước 3: sau khi `core-instance` lấy khoá, đọc `pty-session.json`, kiểm `proto` + `channel` (R3 C23: `channel` khác thì **không gắn chéo**, xử lý như `proto` lệch), `adopt` hoặc spawn mới; `proto` hoặc `channel` lệch thì `stop` session cũ, đóng hết terminal cũ, khôi phục pane bằng `--resume` và báo user. 6. `stop` rõ ràng khi Quit; End task / Force Quit không gửi `stop` nên giữ session (`forceQuit` `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`, đang ghi: giữ) | L0 `core-pty`: `stdin_eof_keeps_sessions_when_detached`, `adopt_with_wrong_token_is_refused`, `adopt_rejects_other_proto`, `grace_expiry_shuts_down`, `expiry_does_not_touch_instance_json`, `stop_then_eof_exits_now`, file 0600; L0 host: `prepare` adopt khi file còn hạn, spawn mới khi pid chết, `channel` khác thì không adopt (`adopt_refuses_other_channel`, R3 C23) | **Agent:** `cargo test --locked -j 4 -p core-pty -p host-core` xanh (mọi test L0 trên). **Cổng:** G1: E2E (SPEC-09) kill app rồi mở lại thấy đủ pane, cả khi `ORRERY_E2E_NO_SINGLE`; `cargo test -p core-pty` trên máy Windows (job object); G3: hàng "crash Preview rồi mở 4.2 / 5.0" trong `instance-matrix.mjs`; kết quả S8 lặp lại trên bản Tauri 4.2.x; không còn `orrery-core` sau hạn | 01.5, 01.S8 | M |
| 01.18 | P5 | any | `WorkspaceService` thành bên thực thi đủ 38 action (R3-03) | `apps/core/crates/host-core/src/workspace/{routed.rs,service/route.rs}`, `host-core/tests/routing.rs` | 1. Bảng route P5: mọi action cần pane và nhóm B (D17 đến D22) đổi `Route::Native`. 2. `PageWorkspace` chỉ còn cho instance fallback chưa port (không còn action nào route tới nó ở P5). 3. Bỏ ghim trang workspace web (SPEC-07). 4. Chạy lại golden phản hồi WP-01.14 với `Route::Native` | `workspace_routing_matrix` dòng P5 đến P11 (0 action `Page`); golden phản hồi 38 action xanh với `Route::Native`; test ngoại lệ core principle 1 đến 7 mỗi cái 1 lần | **Agent:** `cargo test --locked -j 4 -p host-core` xanh. **Cổng:** G5 `qa-remote`, `remote-host-real`, `mcp-tools-matrix`, `telegram-paired-submit`, `v80-mcp` bản native xanh trên cả 2 nền tảng | 01.16, WP-02.20 | M |
| 01.19 | P4.0 | any | Ô trả lời trên notification (ngoại lệ #10, R3 C6) | `host-core/src/services/{notify,inbox}.rs`, `host-core/src/facade.rs` (`notice_reply`), `host-core/src/ui.rs` (`Notice.reply`, `NoticeReply`, `NoticeReplyEvent`), `core-vm::derive::inbox_answer` (SPEC-02), `apps/web/src/features/click-menu/composables/useNoticeReply.ts` (mới, nghe `ccm:inbox-send-text`), `host-core/tests/notice_reply.rs` | 1. `hc::services::notify` đặt `Notice.reply` chỉ khi item Inbox của pane Claude / Codex có `inbox_answer` kind `text` (cùng điều kiện hiện ô gõ trong Inbox). 2. `HostCore::notice_reply(ev)` (vỏ Windows / mac gọi khi user bấm Send trong notification) gọi `hc::services::inbox::send_text(item_id, stamp, text)`, cùng hàm nút Send của Inbox native gọi. 3. `send_text`: kiểm item còn, `stamp` khớp, chưa gửi; `clean_answer_text`; pane còn và không `prefill` / `compact`; rồi ghi chữ + Enter vào pane: tới P5 qua page (`ccm:inbox-send-text` → `useInboxAnswerStore.sendText`, đúng hàm nút Send của Inbox web), từ P5 qua `WorkspaceService` + `term-core` (prefill, submit ngay). 4. Kết quả `sent` / `changed` / `gone` / `busy` / `empty` như `InboxAnswerResult`; khác `sent` thì toast báo không gửi, không thử lại. 5. Không log chữ user gõ, không áp secret-mask lên chữ đó; không gửi khi app chưa nhận đúng 1 lần bấm Send | L0 `notice_reply`: `sends_text_plus_enter_once`, `refuses_when_stamp_changed`, `refuses_when_pane_gone`, `refuses_when_pane_closed`, `refuses_when_busy`, `empty_text_is_refused`, `text_never_logged` (bắt log qua `FakeUi`), `reply_only_for_text_answer`; `send_text` của Inbox và notification cùng 1 hàm (test gọi cả 2 lối ra cùng plan); vitest `useNoticeReply.test.ts` (gọi đúng `sendText`) | **Agent:** `cargo test --locked -j 4 -p host-core -p core-vm` xanh; `npm test -w @ccm/web -- src/features/click-menu/composables/useNoticeReply.test.ts` xanh; build debug + E2E `notice-reply` (SPEC-09, bridge giả lập bấm Send trên notification) xanh trên máy của WP. **Cổng:** G4 E2E `notice-reply` trên cả 2 nền tảng (pane fixture, không gõ vào Claude / Codex thật, R3 C25); QA tay gõ trả lời từ toast WinRT / `UNTextInputNotificationAction` thật | 01.15a, 01.14 | M |

Thứ tự và song song: 01.S8 (P0, độc lập); 01.V (độc lập, làm ngay); 01.0 → 01.1 → 01.2 → 01.3 → 01.4 → 01.5 → 01.6 → {01.7, 01.8, 01.9, 01.10 song song tối đa 3 gói} → 01.11 → 01.13 → 01.14a (cuối P1, để SPEC-02 WP-02.0f đầu P2 dùng được); 01.12 sau 01.5, chạy song song nhóm giữa; 01.17 sau 01.5 và 01.S8. P4.0: 01.14 → {01.15a, 01.15b, 01.16}; 01.19 sau 01.15a. P5: 01.18 sau 01.16 và WP-02.20. Tổng 24 WP: S 5, M 14, L 5. Mỗi việc chỉ 1 WP (Y11, R2A-11, Z3): sửa vault là WP-01.V (SPEC-10 WP-10.0, SPEC-09 WP-09.16 chỉ tham chiếu); dịch vụ nền P4.0 là WP-01.14 đến 01.16 (các WP P4.0 cũ của SPEC-08a đã gộp vào đây, 08a chỉ còn phần UI); `WorkspaceService` là WP-01.14 (code) + WP-01.18 (bật ở P5), thư mục `apps/core/crates/host-core/src/workspace/`.

## 9. Chiến lược test

| Lớp | Cái gì | Ở đâu |
|---|---|---|
| Test cũ | Dời theo module, không sửa assertion. Đếm `#[test]` trước / sau mỗi WP, tổng `apps/shell` + `host-core` không giảm | `scripts/` đếm bằng `rg -c "#\[test\]"`, ghi số vào PR |
| Fake host | `FakeUi`: ghi mọi lời gọi (`emit`, `confirm`, `notify`...), trả lời theo kịch bản (`confirm` → index định sẵn, `pick` → path định sẵn). `FakeWorkspace`: bảng action → `Asked`, ghi lời gọi kèm `Caller` và deadline | `host-core/src/testing.rs` (feature `testing`) |
| Hợp đồng action | `WorkspaceAction::ALL` khớp `handleOrrery` trong `apps/web/src` và các chuỗi action trong Rust | `host-core/tests/actions.rs` |
| Hợp đồng kênh | Mọi kênh `shim.js` có người nhận; không kênh nào có 2 người nhận | `apps/shell` test |
| Tầng | `layer-rules` | `apps/core/crates/layer-rules` |
| Headless | MCP không page | WP-01.13 |
| E2E | Script CDP hiện có theo từng WP (cột Xong khi) | `node apps/shell/e2e/<name>.cjs` sau khi build web + shim + `cargo build -j 4` (CLAUDE.md mục Commands) |
| Ngoại lệ core principle | Hành vi gõ phím vào pane không đổi: `v51-compact.cjs` (ngoại lệ 1), `v80-mcp.cjs` (`open_session` submit, ngoại lệ 5), `v100-menu-*.cjs` (ngoại lệ 6), `v97-remote.cjs` (ngoại lệ 7); ô trả lời notification (ngoại lệ #10) theo mục 13.1 từ P4.0 | E2E |
| Vault | `Secrets` giả trả lỗi (WP-01.V) | `host-core` (sau dời), `apps/shell` (trước dời) |
| Giữ session PTY | L0 `core-pty` + host (WP-01.17); E2E crash + mở lại (SPEC-09) | `core-pty`, `host-core`, E2E |
| Định tuyến workspace | `workspace_routing_matrix`, golden phản hồi 38 action (WP-01.14) | `host-core/tests/routing.rs` |
| Dịch vụ nền | Mỗi dịch vụ mục 13 có test riêng; `qa-remote` (0 test khớp = FAIL) + `remote-host-real` + `mcp-tools-matrix` (25 tool) mọi cổng từ G3 (X3, Y8, Y10; lịch chuẩn SPEC-09 mục 7) | `host-core`, `scripts/qa-remote.mjs`, SPEC-09 |

## 10. Rủi ro

| Rủi ro | Mức | Giảm |
|---|---|---|
| WP-01.7 (remote, 118 file) và 01.9 (disk, ~13 000 dòng) diff lớn, xung đột với việc khác đang làm trên `apps/shell` | Cao | Làm `git mv` thuần trong 1 commit riêng, sửa đường dẫn ở commit kế; báo chủ nhân dừng sửa `apps/shell/src/remote` / `disk_*` trong lúc chạy WP |
| `Deref` của `Shell` che lỗi gọi nhầm field đã dời | TB | WP-01.11 xoá `Deref`, buộc mọi chỗ gọi `core()` rõ ràng |
| Thread nền giữ `Arc<HostCore>` làm `shutdown` không giải phóng | TB | Quy tắc `Weak` (mục 6); test đếm `Arc::strong_count == 1` sau `shutdown` trong headless |
| `confirm` từ thread khác trên Tauri macOS phải hop main thread (`hosts.rs:144-154`) | TB | Giữ nguyên cách hop trong `TauriUi::confirm`; E2E `v101-diskclean.cjs` |
| `remote/test_util.rs` hoặc test khác ngầm cần Tauri | TB | Chưa kiểm; WP-01.7 bước 0 chạy `rg "tauri" apps/shell/src/remote` (hôm nay chỉ 4 file không phải test) |
| Thêm dependency vào `apps/core/Cargo.lock` làm `cargo test --locked` của core fail trên CI | TB | Cập nhật lock trong WP-01.0; CI chỉ build (DECISIONS C16) nhưng vẫn cần lock đúng |
| E2E CDP chậm, chạy đủ mỗi WP tốn thời gian | Thấp | Chỉ chạy script map theo WP; chạy đủ bộ ở WP-01.11 và trước release 4.2.x; so với mốc 4.1 (WP-09.0) |
| Sửa vault đổi chữ ký trait `Secrets` làm hỏng test cũ / legacy Electron | TB | WP-01.V nhỏ, chỉ đổi kiểu trả của `get`; test legacy (`vault.rs` mục test) chạy lại; phát hành 4.2.0 riêng |
| Chế độ giữ session làm `orrery-core` sống khi user muốn thoát `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` | TB | Quit bình thường gửi `stop` trước; chỉ EOF không có `stop` mới vào `detached`; `CCM_PTY_GRACE=0` tắt |
| Dịch vụ nền chạy 2 bản (webview + Rust) cùng lúc: 2 badge, toast lặp | Cao | Mỗi dịch vụ 1 cờ `__ccmShell.native.<id>` (cột `id` mục 13) tắt composable trong instance khi bản Rust nhận (WP-01.15a, 01.15b, SPEC-07); E2E đếm số notification |
| Golden phản hồi `PageWorkspace` không phủ hết nhánh lỗi | TB | Fixture có pane offline, pane ngủ, project lạ; so cả mã lỗi `unavailable`, `caller`, `target`, `busy` |

## 11. Câu hỏi mở

1. `capture` (chụp webview) có nên vào `HostUi` ngay P1 không? Đề xuất: khai báo trong trait nhưng `ccm.rs` vẫn gọi `shot.rs` trực tiếp tới P3.
2. ~~`read_page_storage`: `backup.readLocal` đọc từ store thay page?~~ Đã chốt: có, từ WP-02.5 (mục 4.2).
3. Kênh `ccm:clipboard-image*` dùng `arboard` trong `shot.rs` (chưa kiểm chi tiết): giữ ở vỏ (b) hay dời `host-core` bằng `arboard`? Đề xuất dời, `HostUi::clipboard_image_png` có cài mặc định.
4. Có giữ tag log `[shell]` cho module đã dời tới P12 (SPEC-00 mục 7) hay đổi ngay sang `[host]`?
5. `WorkspaceAction` typed args làm ở SPEC-02 hay ngay WP-01.4? Đề xuất SPEC-02 để P1 không đổi JSON với page.

## 12. Điểm lệch so với PLAN

| PLAN | Spec này | Lý do |
|---|---|---|
| G1: "MCP `orrery` chạy được khi chưa có page" (`PLAN-native-ui.md` mục 6) | Ở P1: MCP server, registry và mọi tool phía Desk chạy không cần page; 12 tool phía workspace (`open_session`, `notify_owner`, `open_in_workspace`, `who_is_editing`, `hand_back`, `list_sessions`, `wait_session`, `send_to_session`, `close_session`, `run_*`) trả `unavailable` khi không có page, như hôm nay | Dữ liệu các tool này (danh sách pane, session, run của pane) đang nằm trong store Vue (`apps/web/src/app/composables/useMcpCalls.ts:24-115`). `run_*`, `notify_owner`, phần git của `who_is_editing` chuyển sang Rust ở P4.0; phần còn lại khi `WorkspaceService` là bên thực thi (P5). Bảng chi tiết mục 5.1 |
| P1 gồm `ui-api` và prefs store | Không thuộc SPEC-01 | Thuộc SPEC-02 / SPEC-10; SPEC-01 chỉ chuẩn bị `HostCore` + `StoreTap::trusted` cho chúng |
| R0 xếp `lifecycle.rs`, `state.rs`, `power.rs`, `toast.rs`, `menu_toast.rs`, `links.rs`, `notice.rs` vào (b) | Spec xếp (c): tách logic sang `host-core`, chỉ phần hiện OS ở vỏ | Các file này chứa logic cần cho mọi vỏ (quit prompt, rate deep link, toast xml, menu toast parse); để ở vỏ thì phải viết 3 lần |

## 13. P4.0: dịch vụ nền trong Rust (X3, X23)

Vấn đề: `App.vue` (`apps/web/src/App.vue:70-117`) và trang workspace (`features/workspace/composables/view/useWorkspaceView.ts:48-49`: `installMcpCalls`, `installTelegramInbound`) chạy các dịch vụ always-on không gắn view nào. Khi instance fallback thôi mount `App.vue` (P5, `EmbedRoot`) mà chưa có bản Rust thì Telegram, điện thoại, MCP, badge mất im lặng (R1A-03, R1B-04, R1C S1 / S2). Chốt: nhóm **P4.0** làm đầu P4, xong trước khi bỏ `embed=app` ở P5; **không** dùng webview ẩn `embed=services`.

**Mục này là nguồn duy nhất của P4.0** (Y1, R2A-01, R2B-03): danh sách dịch vụ, `id`, chủ module, nhóm, WP, test. SPEC-08a P4.0 chỉ còn bảng parity hiển thị, **25 dịch vụ D1 đến D25 ứng 1-1 với SVC-001 đến SVC-025 của 08a** (cột "SVC 08a"), mỗi dòng SVC trỏ đúng 1 `D<n>`; SPEC-07 lấy khoá cờ từ cột `id`; PLAN trỏ về đây.

Quy tắc chung:
- Mỗi dịch vụ có 1 chủ module Rust, 1 test, và 1 cờ **`__ccmShell.native.<id>` = true** (`<id>` camelCase lấy đúng cột `id` dưới đây; cũng là khoá trong file `native-services.json` của SPEC-07) do host đặt trong init script của instance fallback khi bản Rust đã nhận; composable web kiểm `nativeOwns(id)` (SPEC-07 mục 4.3) và không chạy, để không có 2 nguồn badge / toast. Chỉ có tên cờ này; không có cờ chung kiểu `hostGlobals`.
- Suốt P4 instance fallback vẫn là **`embed=app`** (mount `App.vue` đầy đủ, chỉ ẩn chrome web bằng `chrome=none`), nên dịch vụ chưa có bản Rust vẫn chạy trong page; từng dịch vụ tắt riêng bằng cờ khi Rust nhận. `EmbedRoot` (không chạy dịch vụ) chỉ dùng từ P5, khi mọi dòng nhóm A + B đã native (Y3).
- **Nhóm A** (mức **R** ở 08a, không cần pane): bật bản Rust ngay ở P4.0. **Nhóm B** (mức **Rd**, cần workspace model hoặc pane): code + golden ở P4.0, `RoutedWorkspace` giữ `Route::Page` tới P5 rồi đổi `Route::Native`; trong lúc đó trang workspace được ghim (không bị pool huỷ, X5).
- Mọi cổng **từ G3** chạy `node scripts/qa-remote.mjs` (phần Rust lọc `-p host-core remote::`, 0 test khớp = FAIL, WP-01.7), E2E `remote-host-real` (host thật + điện thoại giả, SPEC-09) và `mcp-tools-matrix` (đủ 25 tool, mục 5.1); cách kích hoạt điều kiện "ẩn cửa sổ lâu" và lịch theo cổng ở SPEC-09 mục 4.9, 7 (Y8, Y10).
- Logic thuần (quyết định khi nào báo, đếm, dựng summary) nằm ở `core-vm`; timer, IO, OS ở `host-core`.
- Toast CI (D8) chuyển Rust ở P4.0, không giữ trong webview tới P7 (R2A-02).

| # | `id` (cờ) | Dịch vụ | Nguồn web hôm nay | Chủ module đích | Nhóm (mức 08a), bật lúc | SVC 08a | WP | Test |
|---|---|---|---|---|---|---|---|---|
| D1 | `notify` | Notification OS (9 kind: waiting, done, reminder, context, stuck, job, limit, loop, clash); từ P4.0 notification chờ trả lời dạng text có ô gõ chữ (ngoại lệ #10, mục 13.1, WP-01.19) | `app/composables/useNotifications.ts` | `core-vm::notify::rules` (quyết định) + `hc::services::notify` (`HostUi::notify`) | A (R), P4.0 | SVC-011 | 01.15a | golden từ `features/notify/notify.test.ts`, `projectNotify.test.ts`; fixture monitor 9 kind; E2E `v109-notify.cjs` |
| D2 | `badge` | Badge taskbar / dock | `features/notify/useTaskbarBadge.ts` | `core-vm::derive::counts` + `hc::services::badge` (`HostUi::badge`) | A (R), P4.0 | SVC-009 | 01.15a | L0 đếm theo fixture qua `FakeUi::badge`; E2E đếm số nguồn badge qua bridge `status-item` (R2B-22) |
| D3 | `trayWaiting` | Tray waiting | `features/notify/useTrayWaiting.ts` + `shell/tray_waiting.rs` | `hc::tray_waiting` (đã dời WP-01.10) cấp dữ liệu từ snapshot monitor thay page | A (R), P4.0 | SVC-010 | 01.15a | test `tray_waiting` dời + fixture |
| D4 | `toasts` | Toast trong app (hàng đợi: undo 5 s, lỗi gửi phone / Telegram, toast MCP) | `app/composables/useAppToasts.ts` | `core-vm::toasts` (hàng đợi, max 3) + `hc::services::toast` đẩy vào; UI vẽ (webview tới P4, native từ P4) | A (R), P4.0 | SVC-018 | 01.15a | L0 hàng đợi, dedupe; golden `toasts` |
| D5 | `menuToast` | Menu toast sync + push choice (ngoại lệ 6, 8) | `click-menu/composables/useMenuToast.ts` (gắn qua `useInboxGlobal.ts:26`), `shell/menu_toast.rs` | `hc::menu_toast` giữ hàng đợi menu; nguồn menu: bridge `menu.queue` / `ccm:menu-toast-sync` từ renderer terminal (page tới P5, `term-core` từ P5); quyết định hiện toast dùng `HostUi::window_focused` | A (R), P4.0 | SVC-012 | 01.15a | golden `useMenuToast.test.ts`; L0 "0 byte khi chưa có `answer` khớp `menu_sig`"; E2E `v100-menu-toast.cjs`; push choice 3 nhãn masked (`remote/push_extra.rs:192-227`) |
| D6 | `inbox` | Inbox (menu chờ + ghi chú `notify_owner`) | `click-menu/composables/useInboxGlobal.ts`, `click-menu/lib/inbox.ts` | `core-vm::derive::inbox` (SPEC-02) + `hc::services::inbox` giữ ghi chú | A (R), P4.0 | SVC-023 | 01.15a | golden `inbox.test.ts`; MCP `notify_owner` headless |
| D7 | `shareMode` | Share mode che nội dung (giữ đúng 4.1.x: tooltip, QR, nội dung notification; R3 C24) | `features/shareMode/useShareModeKey.ts`, `core/lib/shareMode.ts` | `core-vm::share_mode` (trạng thái) + `hc::services::notify` che nội dung notification; phím tắt ở UI | A (R), P4.0 | SVC-021 | 01.15a | golden `core/lib/shareMode.test.ts`; notification bị che khi bật |
| D8 | `ciToast` | Toast CI | `features/git/composables/useCiEvents.ts` | `hc::services::ci` nghe event Desk, đẩy D4 | A (R), P4.0 | SVC-019 | 01.15b | golden `useCiEvents.test.ts` |
| D9 | `turnCheckpoints` | Turn checkpoint (git) | `features/git/composables/useTurnCheckpoints.ts` | `hc::services::checkpoints` gọi Desk git khi turn xong (nghe monitor) | A (R), P4.0 | SVC-024 | 01.15b | L0 với fixture turn end; E2E checkpoint hiện có |
| D10 | `breakReminder` | Nhắc nghỉ 45 phút | `core/composables/useBreakReminder.ts` | `core-vm::notify::break_reminder` (thuần, `now` tiêm vào) + timer `hc::services::break` | A (R), P4.0 | SVC-014 | 01.15a | golden đồng hồ giả: mốc collector start đầu ngày, 45 phút, đã báo |
| D11 | `bugReportNudge` | Handler crash (ghi crash file vào data dir, flush prefs) + nhắc báo lỗi lần mở sau | `App.vue:77`, `features/agent-tools/composables/useBugReportPrompts.ts`, panic hook vỏ | `hc::crash` + panic hook (`try_lock` 200 ms, SPEC-02 C3); `hc::bug_report::nudge` (đọc crash file, cờ `ccm.bugReport.nudge`); UI dialog P10, trước đó toast có link | A (R), handler crash từ P3, nhắc P4.0 | SVC-013 | 01.15b | golden `features/settings/lib/bugReport.test.ts`; crash file giả; L0 crash file có trong bug report; E2E `shell-crash-recover` |
| D12 | `away` | Away summary | `features/history/stores/away.ts` | `core-vm::derive::away` + `hc::services::away` (mốc rời / về theo focus OS) | A (R), P4.0 | SVC-016 | 01.15b | L0 kịch bản đồng hồ giả |
| D13 | `updateCheck` | Check update định kỳ | `features/update/stores/update.ts` | `hc::update` (đã có Rust `update_host.rs`) tự hẹn giờ, không cần page | A (R), P4.0 | SVC-015 | 01.15b | test `update_host` dời + test hẹn giờ, tag lạ không làm hỏng |
| D14 | `resources` | Resources | `features/resources/stores/resources.ts` | sampler Desk `resources` + poller `hc::services::resources` + `core-vm::derive::resources` (không qua `ui-api`) | A (R), P4.0 | SVC-017 | 01.15b | golden `resources.test.ts`; L0 poll gate (dừng khi ẩn) |
| D15 | `remoteStart` | Start remote không cần page | `remote.start()` trong `App.vue:112` | `hc::remote::install` tự start khi `attach` | A (R), P4.0 | SVC-001 | 01.15b | `qa-remote` + `remote-host-real` khi chưa mở cửa sổ |
| D16 | `mcpRun` | MCP `run_*`, `notify_owner`, git của `who_is_editing` | `app/composables/useMcpCalls.ts`, `features/run/lib/mcpRun.ts` | `WorkspaceService` đọc Desk run (`core-desk/src/run/sessions.rs`), D6, git overlap | A (R), P4.0 | SVC-008 | 01.14 | golden phản hồi WP-01.14; `mcp-tools-matrix` |
| D17 | `remoteSummary` | Summary workspace cho điện thoại + push snooze | `remote/composables/useRemoteSummary.ts`, `remote/lib/remoteSummary.ts` (`buildSummary` `:88`) | `core-vm::derive::remote_summary` (dời từ P10 về P4.0, X23) + `hc::remote::workspace::Board::publish` (`shell/remote/workspace.rs:98`) | B (Rd), code P4.0; suốt P4 nguồn summary là page (`remote.summary.get` qua `Route::Page`); P5 đổi nguồn `core-vm::workspace` (R2A-21) | SVC-003 | 01.16 | golden hợp đồng từ `remoteSummary.test.ts`, `useRemoteSummary.test.ts`, 10 trạng thái workspace; `qa-remote`, `remote-host-real` |
| D18 | `remotePhone` | `ws.*` điện thoại (11 action `ws.*` + `remote.logged`, `remote.typed`), board `ws.get` / `ws.snapshot` / `ws.patch` | `remote/composables/useRemotePhone.ts` (`installRemotePhone`) | `WorkspaceService`; board giữ giao thức ở `hc::remote` | B (Rd), code P4.0, bật P5 | SVC-002 | 01.16 | golden từ `useRemotePhone.test.ts`; L0 `ws.patch` base / rev; `qa-remote`, `remote-host-real`; `v97-remote.cjs` |
| D19 | `telegramInbound` | `session.*` Telegram (12 action, ngoại lệ 3, 4) | `telegram/composables/useTelegramInbound.ts` (gắn `useWorkspaceView.ts:49`) | `hc::hosts::telegram` -> `WorkspaceService` | B (Rd), code P4.0, bật P5 | SVC-005 | 01.16 | golden từ `telegram/stores/telegramInbound.test.ts`; L0 tin tài khoản lạ bị bỏ; E2E dùng fixture `telegram` (Bot API giả, SPEC-09 mục 4.6): `telegram-paired-submit`, `telegram-unpaired-ignored`, `telegram-send-button` ở G4 (`Route::Page`) và G5 (`Route::Native`). Hôm nay `apps/shell/e2e` chưa có kịch bản Telegram (R2B-15) |
| D20 | `mcpWorkspace` | MCP `session.*`, `workspace.show`, `open_session` | `useMcpCalls.ts` | `WorkspaceService` | B (Rd), code P4.0, bật P5 | SVC-006 | 01.16 | golden phản hồi; `v80-mcp.cjs`, `agent-api.cjs`, `mcp-tools-matrix` |
| D21 | `checklistRun` | Checklist run | `git/composables/useChecklistRun.ts` (`installChecklistRun`) | `WorkspaceService` action `checklist.run` | B (Rd), code P4.0, bật P5 | SVC-025 | 01.16 | L0 với `FakeEffects`; E2E `v111-checklist` |
| D22 | `agentStatus` | Chip workflow `.orrery/status.json` | `monitor/stores/agentStatus.ts`, `monitor/lib/agentStatus.ts` (`agentStatusWatch`) | `core-vm::derive::status` + watch Desk `agent_status` do `host-core` mở theo pane | B (Rd), logic P4.0, chip P5 (X25) | SVC-022 | 01.16 | golden `agentStatus` (viết tay theo hành vi web nếu không có test gốc, `source: handwritten`, SPEC-02 mục D2); fixture status.json |
| D23 | `remotePush` | Push điện thoại + relay + guard: agent, session, project, câu hỏi che secret, cắt 120 ký tự, max 3 nhãn lựa chọn 24 ký tự, đếm chờ, 2 nhãn pane cho widget / tile (ngoại lệ 8) | `features/remote/composables/useRemotePush.ts:8`, `useRemoteRelay.ts:18`, `useRemoteGuard.ts:6`, `docs/remote-integration.md` mục 7.6 | `core-vm::remote::{push, guard}` (quyết định, che) + `hc::remote::push` (gửi); UI cài đặt P10 | A (R), P4.0 | SVC-004 | 01.15a | L0 che secret, cắt 120, 3 nhãn; `remote-host-real` kiểm push có 3 nhãn masked khi có menu chờ, tap nhãn gõ đúng phím |
| D24 | `orreryActions` | Bảng action `handleOrrery`: 38 action (mục 5.1) + 27 chuỗi không qua `WorkspaceHost` | `App.vue:132`, `core/composables/useOrreryApi.ts:43` | `hc::actions` + `RoutedWorkspace`; action `Route::Native` không bao giờ tới page nên không cần cờ riêng | A cho action không đụng pane, B cho action pane (theo bảng route) | SVC-007 | 01.14 | test inventory (WP-01.0) + `workspace_routing_matrix` |
| D25 | `deepLinks` | Deep link `agent-monitor://` (`onFocus`, `onSelect` từ nút toast) + phím từ guest (`onForwardKey`) | `App.vue:93-99`, `apps/shell/src/guest_ipc.rs:85` | `hc::links` (deep link, WP-01.10); chuyển phím guest theo SPEC-08a BRW-015 | A (R), deep link từ P3, phím guest P5 | SVC-020 | 01.15b | E2E `shell-links`, `webview-browser` |

Không thuộc P4.0 (gắn view, không chạy nền): `useWheelZoom` (P3, ZoomHud SPEC-04), `useTurnReviewHostStore` (P8), `useDiskCleanStore.openFor` (route Disk, P11), `useRevealInWorkspace` (UI).

**Điều kiện xong P4.0** (chặn G4 và chặn bỏ `embed=app` ở P5): mọi dòng D1 đến D25 có test xanh; nhóm A chạy bằng Rust và cờ `__ccmShell.native.<id>` đã đặt; nhóm B có code + golden xanh với `Route::Page`; `qa-remote`, `remote-host-real`, `mcp-tools-matrix` và E2E `services-always-on` (SPEC-09) xanh trên cả 2 nền tảng; không còn dịch vụ nào chỉ sống trong `App.vue` hay `useWorkspaceView.ts`. `scripts/parity-ids-check.mjs` kiểm mỗi `D<n>` có ít nhất 1 dòng SVC trỏ tới và mỗi SVC trỏ đúng 1 `D<n>`.

### 13.1 Ô trả lời trên notification (ngoại lệ #10, R3 C6)

Chủ nhân chốt (09/12/2026): notification của pane Claude / Codex đang chờ câu trả lời dạng text có ô gõ chữ. Ngoại lệ #10 ghi ở `docs/core-principle.md`. Một đường duy nhất, chung Windows / macOS, WP-01.19:

| Bước | Ở đâu | Quy tắc |
|---|---|---|
| Hiện ô | `hc::services::notify` đặt `Notice.reply` | Chỉ khi `core-vm::derive::inbox_answer` của item cho kind `text`, đúng điều kiện Inbox hiện ô gõ. Menu có lựa chọn số vẫn dùng nút (ngoại lệ 6). Share mode bật thì không có ô (nội dung notification bị che, D7) |
| Vẽ ô | Vỏ: toast WinRT có `input` (SPEC-05), `UNTextInputNotificationAction` (SPEC-06) | Vỏ chỉ chuyển `NoticeReplyEvent` về `HostCore::notice_reply`; không tự gõ vào pane |
| Gửi | `hc::services::inbox::send_text` | **Cùng hàm** với nút Send của Inbox native; kiểm item còn, `stamp` khớp, pane còn và chưa đóng, không `prefill` / `compact`; chữ qua `clean_answer_text` |
| Ghi vào pane | Tới P5: page (`ccm:inbox-send-text` → `useInboxAnswerStore.sendText`). Từ P5: `WorkspaceService` + `term-core` | Chữ + Enter, submit ngay (prefill, `prefillSubmit`, `prefillNow`), giống nút Send của Inbox |
| Kết quả | `sent` / `changed` / `gone` / `busy` / `empty` | Khác `sent` thì toast "không gửi được", không thử lại, không giữ chữ |

Bất biến: chỉ gửi sau khi chủ nhân gõ và bấm Send trong notification, không bao giờ tự gửi; mỗi lần bấm gửi đúng 1 lần (item đánh dấu đã gửi theo `stamp`); chữ user gõ không bị secret-mask và **không ghi log**, không đi ra điện thoại / Telegram; pane đã đóng hoặc không còn thì từ chối. Test: WP-01.19 (L0 + vitest), E2E `notice-reply` (SPEC-09) dùng pane fixture.

## Lịch sử sửa

- R1, 09/12/2026: áp X1 (WP-01.17), X3 + X23 (mục 13, WP-01.14 đến 01.16), X4 (`WorkspaceService`, `UiEffects`, `RoutedWorkspace`), X12 (WP-01.V), X25 (27 chuỗi mục 5.1, chip workflow D22), X26 (25 tool, 38 action); R1A-03, R1A-04, R1A-16 (`confirm_quit` async), R1A-20 (khôi phục backup qua `Prefs::import`), R1A-22 (bảng 12 tool), R1A-23 (golden summary), R1A-28 (`TrustedTap`), R1A-31 (`font_installed`, `window_focused`, `tray_state`); R1B-01, R1B-02, R1B-04 (định tuyến theo action, ghim trang, `mcp-tools-matrix`, `qa-remote`); R1C S1, S2, S3, S6. Mục 12 dòng 1 cập nhật.
- R2, 09/12/2026: áp Y1 (mục 13 nguồn duy nhất P4.0: cột `id` cờ, mức R / Rd, ánh xạ SVC, WP; thêm D23 `remotePush` (SVC-004), D24 `orreryActions` (SVC-007), D25 `deepLinks` (SVC-020); handler crash gộp vào D11 (SVC-013); 25 dòng D ứng 1-1 SVC-001 đến 025; D7, D22 giữ; cờ `__ccmShell.native.<id>`; toast CI D8 ở P4.0; điều kiện xong P4.0), Y2 (WP-01.17 `pty-session.json`, kiểm `proto` / `channel`, `crossAttach`, `forceQuit`), Y3 (mục 13 quy tắc `embed=app` suốt P4), Y7 (`attach(ui, ShellKind)`, mục 5.3, 6, WP-01.2, 01.13), Y8 (WP-01.7 bước 5: bộ lọc `-p host-core remote::`, 0 test = FAIL), Y10 (25 tool = 12 + 13, từ G3), Y11 (mỗi việc 1 WP: WP-01.V, WP-01.14 đến 01.16); R2A-01, R2A-02, R2A-04 (phần SPEC-01), R2A-09 (WP-01.14a khung `RoutedWorkspace` ở P3), R2A-10 (D14 không qua `ui-api`), R2A-11, R2A-12, R2A-18, R2A-19 (01.15a / 01.16 phụ thuộc WP-02.18), R2A-21 (D17); R2B-01 (phần SPEC-01), R2B-03, R2B-04 (phần SPEC-01), R2B-05, R2B-15 (D19), R2B-20, R2B-22 (D2). Tách gói dịch vụ nền nhóm A thành 01.15a / 01.15b; tổng 21 WP. WP-01.V ghi trạng thái xong phần code (commit `41545980`), còn test máy thật.
- R3, 09/12/2026: áp Z1 (WP-01.S8 spike giữ session PTY, P0, `spikes/native/s8-pty-keep/`; WP-01.17 phụ thuộc 01.S8), Z2 (cột "xong khi" tách Agent / Cổng, câu `agentBuild`), Z3 (`WorkspaceService` một chủ WP-01.14, thư mục `apps/core/crates/host-core/src/workspace/` gồm `mod.rs`, `page.rs`, `routed.rs`, `service/`; `PageWorkspace` dời vào `host-core` để app native dùng chung; thêm WP-01.18 bật bên thực thi ở P5, R3-03), Z4 (bảng WP cột chuẩn `id | phase | máy | ...`, bỏ dòng trống giữa bảng, R3-05), Z6 (WP-01.14a dời về cuối P1, hết phụ thuộc ngược của WP-02.0f; bỏ tham chiếu WP P4.0 cũ của 08a), Z9 (01.V ghi kết quả kiểm commit `41545980`: bước 1, 2, 5 có, bước 3, 4 chưa; 01.0 lệnh xong khi; 01.7 thêm `scripts/jin-scripts.json`). Tổng 23 WP.
- Áp trả lời R3, 09/12/2026: `reviews/ANSWERS-R3.md` C6 (ngoại lệ #10: `Notice.reply`, `NoticeReplyEvent`, `HostCore::notice_reply`, mục 13.1, D1, WP-01.19 mới, test ở mục 9), C23 (WP-01.17 bước 5: không gắn chéo kênh, đóng terminal cũ, khôi phục `--resume`, test `adopt_refuses_other_channel`), C24 (D7), C31 (cột "xong khi": agent tự build debug / QA + E2E nhóm WP); C10 / C22 ghi nhãn chờ ở mục 1, WP-01.S8, WP-01.17, mục 10.
