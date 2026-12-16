# core-instance: khoá chạy một bản + ctl + tương thích Tauri 4.0 / 4.1

Crate `apps/core/crates/core-instance` (WP-10.1, SPEC-10 mục 3, SPEC-05 mục 4.4, SPEC-06 mục 3.2). Phụ thuộc ngoài chỉ `serde`, `serde_json`, `libc` (unix), `windows-sys` (Windows), luật ở `layer-rules` (`rules.rs`, dòng `core-instance`). Report: `.planning/native-ui/wp/WP-10.1-report.md`.

## Đường vào

- `apps/core/crates/core-instance/src/lib.rs::acquire(data_dir)` -> `Outcome::Owner(Guard)` | `Outcome::Other(Peer)`. Gọi đầu tiên lúc khởi động.
- `Guard::publish(AppInfo, Arc<dyn Handler>)`: bật ctl rồi ghi `instance.json` (sau khi spawn `orrery-core`). Drop: tắt ctl, xoá `instance.json`.
- `flow.rs::second_instance(peer, me, opened, legacy, ask)` -> `Second::{Done, Proceed(Guard), Declined, NotResponding, LegacyRunning}`; `plan` (bảng chân trị SPEC-10 mục 3.2), `opened_from(args, is_link)`.

## File chính

| File | Vai trò |
|---|---|
| `apps/core/crates/core-instance/src/paths.rs` | `hash8_of` (8 hex đầu SHA-256 của data dir canonical, Windows hạ chữ thường), `Layout` (lock, info, socket, mutex `Local\orrery-instance-<hash8>`, pipe `\\.\pipe\orrery-ctl-<hash8>`), `socket_path` (quá 104 byte thì `$TMPDIR/orrery-<uid>-<hash8>.sock`) |
| `apps/core/crates/core-instance/src/sha.rs` | SHA-256 tự viết (không thêm crate ngoài), test vector chuẩn |
| `apps/core/crates/core-instance/src/lock.rs` | `try_lock`: `File::try_lock` (flock / LockFileEx), Windows thêm named mutex; handle không kế thừa (CLOEXEC, test) |
| `apps/core/crates/core-instance/src/info.rs` | `InstanceInfo` 5 trường `deny_unknown_fields` (không có PTY), `write_info` nguyên tử mode 0600, `new_token` 32 byte (`/dev/urandom`, `BCryptGenRandom`), `ct_eq` |
| `apps/core/crates/core-instance/src/proto.rs` | JSON 1 dòng `v:1`, op `hello` / `quit` / `link` / `show`, lỗi `token` / `bad-request` / `declined` / `version`, max 16 KiB, quit max 120 s |
| `apps/core/crates/core-instance/src/ctl.rs` | `Handler` (quit / link / show), `answer` kiểm token trước khi gọi handler, max 8 kết nối, `exchange_with_deadline` |
| `apps/core/crates/core-instance/src/sys_unix.rs`, `apps/core/crates/core-instance/src/sys_win.rs` | Unix socket 0600 + kiểm uid (`getpeereid` / `SO_PEERCRED`); named pipe DACL chỉ SID user, `PIPE_REJECT_REMOTE_CLIENTS`, `FILE_FLAG_FIRST_PIPE_INSTANCE` |
| `apps/core/crates/core-instance/src/peer.rs` | `Peer::{hello, hello_retry, show, link, quit, wait_released}`; token đọc lại từ `instance.json` mỗi lần |
| `apps/core/crates/core-instance/src/compat/mod.rs` | `tauri_names(id)` (mutex `-sim`, class `-sic`, window `-siw`, socket `/tmp/<id _>_si.sock`), `filter_args` (chỉ `--hidden` + link qua `is_link`, max 2048 byte, không ký tự điều khiển), `decode_win` (`cwd\0args`, UTF-8) / `decode_mac` (`cwd\0\0args`), max 8 KiB, `LinkRate` 10 / phút, `Inbox` |
| `apps/core/crates/core-instance/src/compat/unix.rs` | `hold` / `hold_as(uid)`: nghe socket plugin, 0600, kiểm uid, connect được = `LegacyRunning` |
| `apps/core/crates/core-instance/src/compat/windows.rs` | `hold`: giữ mutex plugin + cửa sổ ẩn `-sic` / `-siw` trên thread riêng, `WM_COPYDATA` `dwData = 1543`; `legacy_alive` = `OpenMutexW` |

## Bất biến

- Chỉ crate này ghi / đặt tên `instance.lock`, `instance.json`, `ctl.sock` (`layer-rules::only_core_instance_names_instance_files`).
- Token sai thì handler không bao giờ chạy; `quit` chỉ trả `quitting` khi app đồng ý, không kill.
- `instance.json` không có trường PTY (`instance_json_has_no_pty_field`).
- Test chỉ dùng thư mục tạm (`testdir::TempDir`), không chạm data dir / socket / mutex thật. Test 2 process: `apps/core/crates/core-instance/tests/process.rs` chạy lại chính binary test (`helper_process`).

## Dùng ở

- Windows `apps/win/src/boot/single.rs::start` (trước `set_app_id`): bản `host` đi `host_core::instance` (façade `instance_acquire`; sink `CtlEvent` -> `OsEvent`), `publish` trong thread chờ `CoreSlot::wait_ready`, nguồn không có core (Fixture / Load / DevCore) gọi `publish_headless`, `release` ở `on_app_quit`; tray Quit gửi `OsEvent::QuitRequest` -> `single::request_quit` (có core thì `confirm_quit` rồi `OsEvent::Quit`, không core thì thoát luôn); test ở `boot/single/tests.rs`; bản không `host` dùng `core_instance` trực tiếp; `boot/tauri_compat.rs` (Windows giữ mutex / cửa sổ plugin vì host-core chỉ có compat Unix, link qua `links::handle`) chỉ bản release, không khi `ORRERY_E2E_NO_SINGLE` (feature `e2e` + `e2e_isolated` + cờ = 1).
- mac (Rust + Swift xong, Swift: `apps/mac/Sources/AppShell/Core/Instance{Policy,Gate}.swift`): `apps/core/crates/host-core/src/instance.rs`: `InstanceOptions::{new, from_env}` (data dir `None` thì lấy như `ShellConfig::from_lookup`; `no_single` = `e2e_isolated` + `ORRERY_E2E_NO_SINGLE=1`; `compat_socket` chỉ mac + release + không `no_single`), `acquire(opts, ask_quit)` -> `InstanceStart::{Owner(Box<Instance>), Done, Declined, NotResponding, LegacyRunning, InUse}` (legacy = cờ từ Swift hoặc compat socket sống), `Instance::publish(core, CtlSink)`: handler `Ctl` (`quit` -> `HostCore::confirm_quit` chờ max `QUIT_ANSWER_MAX` 120 s, đồng ý thì phát `CtlEvent::Quit`; `link` -> `links::handle` + `CtlEvent::Link`; `show` -> `ui().show_main()` + `CtlEvent::Show`; core đã chết thì `quit` = false), compat `hold` dùng cùng `Ctl` (link qua `links::parse`, gói rỗng = show, chỉ `--hidden` = bỏ). `release` nhả compat rồi khoá. `is_link` = `links::parse` (agent-monitor) hoặc `links::is_session_url` (`orrery://session/<m>/<id>`, max 512 byte); `Instance::publish_headless(sink, Option<QuitAsk>)`: ctl không core (show / link chỉ phát `CtlEvent`, `quit` hỏi `QuitAsk` nếu có, không thì đồng ý, rồi phát `CtlEvent::Quit`), `publish` giữ nguyên. Façade `instance_acquire`; FFI `apps/core/crates/ffi-swift/src/instance.rs` (chưa đổi, Swift chưa cần). Test `host-core/src/instance/tests.rs` (10), `ffi-swift/tests/native_core.rs::instance_acquire_publish_and_ctl_events_through_the_ffi`.
- Chưa nối: Swift `apps/mac`, `apps/shell` 4.2 (bỏ do không phát hành trung gian). Xem report.

## Ma trận chéo kênh (WP-09.16)

- `scripts/instance-matrix.mjs`: `buildMatrix(gate, os)` (G3 / G4 4 bản, G5 +5.0, G6+ bỏ Preview) = bản đứng trước x bản mở sau x {icon, deep-link, autostart-hidden}, thêm hàng đồng thời, `crash-preview-then-open` (4.2.N / 5.0), `open-within-2s` (Windows, D8); `secondOutcome` mirror bảng chân trị `flow.rs::plan` + hai bản Tauri 4.0 / 4.1 (mutex `dev.ccm.monitor-sim`). `--dry` in ma trận, bỏ `--dry` thì thoát 3 (treo: cần VM).
- `--scan` = `no_abs_exe_path_in_external_config` (D12): `scanAbsExe` báo file Rust (bỏ test) vừa `current_exe()` vừa nhắc `.codex` / `.codewhale` vừa ghi file; hiện 0 file.
- Test: `scripts/instance-matrix.test.mjs` (11). L0 sẵn có: `core-bin/tests/pty_exit.rs` (`stdin_eof_closes_all_sessions`, `no_orphan_after_host_kill`), `core-prefs/tests/ops.rs` (`newer_merge_does_not_override_newer_native_key`, `merge_after_tombstone_gc`), `core-prefs/src/store/tests.rs` (`panic_while_prefs_locked_still_exits`), `core-prefs/tests/kill.rs`.

## Khung boot apps/win (WP-05.3)

- `main.rs` chỉ gọi `boot::run` (`boot/mod.rs`): `args::parse_env`, `single::start` đầu tiên, `log::start` (`[win]`), `crash::install`, preflight cổng, `window::main_win::run` (QuitMode Explicit).
- `boot/crash.rs`: panic hook ghi `shell.log` + `crashes/crash-<ts>.txt` (giữ 10), `set_flush` gắn flush prefs với deadline 200 ms (`try_lock_until`), rồi `abort`. `boot/fatal.rs`: `port_free`, `fail_port` / `fail_start` = `os::inform` (MessageBoxW) rồi exit 1.
- Test `apps/win/tests/boot.rs` (12): args, tên mutex, `WM_COPYDATA`, bộ lọc đối số, panic hook trong thư mục tạm.
