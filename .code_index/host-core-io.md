# host-core-io: remote, preview, file / chat IPC, vault, disk trong host-core (WP-01.7 đến 01.9)

Phần dời từ `apps/shell/src` sang `apps/core/crates/host-core` ở P1. Vỏ Tauri chỉ còn gọi qua `host_core::...` với `&shell.core`.

## Đường vào

- `apps/core/crates/host-core/src/core.rs`: field `remote`, `preview` (`OnceLock`), accessor `HostCore::remote()`, `HostCore::preview()`.
- `apps/core/crates/host-core/src/hosts/gate.rs::call`: method host `buildClean.trash`, `remote.link` / `offerFile` / `crash`, `run.origin`, `layout.urlFor`, `gate.dir` / `gate.file`, `preview.*`.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/host-core/src/remote/host.rs` | `CoreHost { core: Weak<HostCore> }` cài trait `remote::Host`: notify / pick / save APK / resource qua `HostUi`, ask qua `WorkspaceHost` (`Caller::Phone`, 4 s); `install(&Arc<HostCore>)`, `shutdown`, `ask_device`, `viewer_event`, `run_event`, `prompts_changed`, `note_episode`, `delete_confirm_text` |
| `apps/core/crates/host-core/src/remote/mod.rs` | `dispatch_with(&HostCore, ..)`, `handles`, `RELAY_PROGRESS` (module cũ: `shell-remote.md`) |
| `apps/core/crates/host-core/src/remote/clip.rs` | `use_system(core)`: clipboard hệ thống qua `HostUi::clipboard_text` (bỏ `arboard`) |
| `apps/core/crates/host-core/src/preview/mod.rs` | `Preview { gate, watch }`; `preview/ipc.rs::install(core)` dựng `Gate` + watcher (`Weak`), `dispatch(core, owner, ..)`, `release(core, owner)`; emit `Target::Owner` |
| `apps/core/crates/host-core/src/preview/host.rs` | `Gate`, `call(core, method, p)` (`preview.*`), `pane_roots(core)` |
| `apps/core/crates/host-core/src/preview/serve.rs` | server preview (`url::Url` thay `tauri::Url`) |
| `apps/core/crates/host-core/src/ipc/files.rs`, `ipc/chat.rs` | kênh `ccm:preview-url`, `open-path`, `reveal`, `pick-file(s)`, `logs`, `bug-report-*`, `ccm:chat` qua `HostUi` |
| `apps/core/crates/host-core/src/bug_report.rs` | gom zip, reveal qua `HostUi::reveal`; dòng runtime lấy `HostBridge::runtime()` |
| `apps/core/crates/host-core/src/vault.rs`, `secret_store.rs`, `legacy.rs` | `Vault` cài `hosts::Keychain`; vỏ giữ 1 `Vault` trong `ShellBridge` |
| `apps/core/crates/host-core/resources/relay/` | bundle relay (`scripts/relay-bundle.mjs` ghi vào đây) |
| `apps/core/crates/host-core/src/disk/mod.rs` | Disk (WP-01.9): `HostCore::disk` (`DiskSlots`), `dispatch`, `start` / `stop`; chi tiết `shell-disk.md` |

## Bất biến

- `HostBridge` không còn `scope_confirm` / `ask_device`: `HostCore::confirm` gọi thẳng `remote::scope::confirm` (chỉ hộp 2 nút), `run.confirm` từ phone gọi `remote::host::ask_device`.
- Test host-core không `include_str!` file của vỏ: test "kênh có trong `shim.js`" nằm ở `apps/shell/src/ccm.rs`.
- `UserDir` thêm `Desktop`, `Audio`, `AppData`, `AppLocalData`, `Config` (disk cần): mọi `HostUi` mới phải trả các thư mục này.
- `scripts/qa-remote.mjs` phần rust: `cargo test --locked -j 4 -p host-core remote::` ở `apps/core`; 0 test khớp = FAIL.

## Liên kết

- `.planning/native-ui/wp/WP-01.7-report.md`, `WP-01.8-report.md`, `WP-01.9-report.md`; `host-core.md`, `shell-remote.md`.
