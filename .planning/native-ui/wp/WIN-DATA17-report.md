# WIN-DATA17 báo cáo: DONE (còn mục CHƯA KIỂM)

Ngày 2026-12-18. Không chạy bản release, không chạy `cargo test --release`, không mở app, không đọc `%LOCALAPPDATA%\ccm` hay keyring `Orrery` thật. Mọi kết luận về file của bản cũ lấy từ code (tag `v4.1.1` so với HEAD).

## Đã đổi

Bản release (không có feature `e2e`) dùng `%LOCALAPPDATA%\ccm`, cổng 4317, keyring `Orrery`. Debug giữ nguyên. Env `CCM_DATA_DIR`, `CCM_PORT`, `CCM_KEYRING_SERVICE` vẫn thắng mặc định.

| File | Nội dung |
|---|---|
| `apps/win/src/vm/core_env.rs` (+ `core_env/tests.rs`) | `Identity { Dev, Real }`, hàm thuần `identity_for`, `defaults`, `resolve`, `shield`, `shield_keyring`, `may_register`. Process mặc định là `Dev`; chỉ `boot::run` gọi `claim` mới thành `Real` |
| `apps/win/src/boot/mod.rs` | `claim` là lệnh đầu tiên. Không đăng ký protocol / sửa autostart khi là bản release có feature `e2e` hoặc có `CCM_DATA_DIR` |
| `apps/win/src/boot/single.rs`, `single/{plain,forward,tests}.rs` | `data_dir()` đi qua `core_env`; `CHANNEL` (luôn ghi `stable`) đổi thành `channel_id()`: bản Preview ghi `preview` vào `instance.json` |
| `apps/win/src/boot/tauri_compat.rs` | Chỉ giữ / kiểm mutex Tauri khi là `Real`. Trước đó bản release `e2e` cũng giữ mutex của app thật |
| `apps/win/src/vm/git_process.rs` | Dùng chung `core_env::data_dir()` |
| `apps/win/src/vm/core_source.rs` (NGOÀI vùng file, 7 dòng) | Chỗ duy nhất mọi test boot core đi qua: process release không phải app thật thì ép thư mục, cổng, keyring dev |
| `host-core/src/secret_store.rs` (core) | Giữ mục keyring cũ khi gom, xem "Rủi ro" số 1 |
| `host-core/src/legacy.rs` (core) | `isolate_keyring`: keyring vốn chỉ đọc env process, bỏ qua lookup của `apps/win` |
| `host-core/src/pty/host.rs`, `pty/host/res.rs` (core) | MCP chưa lên thì thư mục `accounts` lấy theo data dir của core, không rơi về `%LOCALAPPDATA%\ccm` thật |

## Vì sao test / e2e / debug không rơi vào dữ liệu thật

1. Debug: `identity_for(false, _)` luôn là `Dev`.
2. `cargo test --release`: test không gọi `boot::run` nên vẫn là `Dev`. Test `only_the_app_entry_point_can_switch_to_the_real_data` quét source, có chỗ gọi thứ hai là đỏ.
3. Core build release tự mặc định `ccm` / 4317 / `Orrery`: `shield` và `shield_keyring` chặn ở `host_config_with`. Lỗ này có thật: 6 file test boot core mà không cách ly được keyring, và sandbox e2e (`apps/e2e-native/lib/sandbox.mjs`) không đặt `CCM_KEYRING_SERVICE`.
4. Test dùng cấu hình release đều đặt `LOCALAPPDATA` + `USERPROFILE` trong thư mục tạm, mutex Tauri mang tên giả.

Giới hạn: mục 2 và 3 kiểm bằng hàm thuần nhận `release = true`, chưa chạy thật ở profile release (bị cấm). File `.exe` release chạy tay LÀ app thật, trừ khi đặt đủ 3 biến env.

## File trong `ccm/`

"Đổi" = so với v4.1.1. Cột cuối: quay về Tauri 4.1.1 còn đọc được không.

| File / thư mục | Native | Đổi schema | Bản 4.1.1 đọc lại |
|---|---|---|---|
| `instance.lock`, `instance.json`, `instance.closed` | ghi | file mới | bỏ qua |
| `prefs.json` (+ `.bak`, `.tmp`, `.corrupt-*`) | đọc, ghi ngay lần mở đầu (key cây rail) | file mới | bỏ qua, dùng localStorage của nó |
| `shell-appearance.json` | đọc, ghi (cỡ cửa sổ, zoom) | không | được |
| `telegram.json` | đọc, ghi | thêm `brief*`, `templates` | được; 4.1.1 lưu lại thì mất field mới |
| `telegram-mtproto.json` | đọc, ghi | không | được |
| `remote/devices.json` | đọc, ghi | thêm `role` (chỉ ghi khi khác full) | được; 4.1.1 bỏ qua `role`: điện thoại "chỉ xem" thành toàn quyền |
| `remote/config.json`, `remote/guard.json` | đọc, ghi | không | được |
| `remote/access.json` | đọc, ghi | file mới | bỏ qua |
| `remote/fcm-sa.sealed`, `remote/apk/` | đọc, ghi | không | được, nếu còn khoá keyring |
| `history.json` | đọc, ghi | không (`origin` tính lúc đọc) | được |
| `aliases.json`, `notes.json`, `favorites.json`, `snooze.json`, `notify.json`, `timeline.json`, `response-stats.json`, `limit-history.json`, `codex-limit-history.json`, `day-start.json`, `dismissed-jobs.json`, `sensitive.json` | đọc, ghi | không | được |
| `usage-index.json` | đọc, ghi (cache) | không thấy đổi | được, hoặc tự dựng lại |
| `layouts.json`, `cmdhist/`, `prompts.json`, `notes/`, `history/`, `checkpoints/`, `edits/` | đọc, ghi | không | được |
| `accounts/`, `github-accounts.json`, `phone.json` | đọc, ghi | không | được, nếu còn khoá keyring |
| `run-settings.json`, `run-templates.json`, `run-imported.json`, `run-trust.json`, `run-configs/`, `runs/` (max 20 lượt mỗi project, xoá lượt cũ như 4.1.1), `run-state.json` | đọc, ghi | không | được |
| `adb-devices.json`, `adb-ui-originals.json`, `appdata-originals/`, `perf/`, `capture.json`, `apk-history/`, `run/variants/` | đọc, ghi | không | được |
| `disk.json`, `disk/` (`index.bin`, `history.jsonl`, `moves.jsonl`, snapshot `v:1`, `picked-roots.json`), `organize/` | đọc, ghi | không | được |
| `preview-grants.json`, `preview-full-access.json`, `worktree-approved.json`, `release-check/`, `release-review/`, `hooks-disabled.json`, `agent-data-move.json`, `keep-awake.json`, `lib-versions-cache.json`, `layoutlib/` | đọc, ghi | không | được |
| `update.json`, `updates/` | đọc, ghi | file không đổi; cách chọn asset đổi | được |
| `backups/` | đọc, ghi | không; thêm `prefs-import-*.json` | được |
| `error-seen.json`, `crash-watch.json`, `build-check/`, `bug-report-seen.json`, `crashes/events.txt` | đọc, ghi | file mới | bỏ qua |
| `hooks/`, `statusline/` | đọc (bridge ghi) | không | được |
| `bin/orrery-bridge.exe` | chép đè khi bật statusline / hook trong app | giao thức không đổi | được |
| `orrery-mcp.json`, `shell-shim/`, `shell.log`, `pty.log`, `layout.log`, `crashes/` | ghi lại mỗi lần chạy | không | được, 4.1.1 tự ghi lại |
| `shell-webview/` | không ghi | không | được |

Không thấy chỗ nào native tự migrate hay xoá dữ liệu bản cũ trong `ccm/`. Bảng dựng từ `rg` các chỗ ghép `data_dir`, so diff với v4.1.1 ở file khai báo cấu trúc; không chạy fixture đọc chéo hai bản.

## Rủi ro dữ liệu

1. ĐÃ CHẶN, nặng nhất: `secret_store` (có sau v4.1.1) gom 8 mục keyring vào `orrery-secrets` rồi XOÁ mục cũ. Điện thoại đang bật thì chạm ngay lần mở đầu. Quay về 4.1.1 là không thấy `safe-storage-key`, tự tạo khoá mới: mất token GitHub, Telegram, phải ghép lại điện thoại. Giờ giữ mục cũ; chỉ xoá khi chủ nhân xoá đúng secret đó. Áp cả mac và Tauri build từ HEAD.
   Còn lại: sau khi gom, secret đổi ở bản này thì bản kia không thấy.
2. CÒN: lần mở đầu native ghi `prefs.json`. `host-core::prefs_boot::plan` thấy file này là coi như đã nhập, nên khoảng 190 cài đặt trong localStorage bản Tauri sẽ không được nhập nữa. Bản gốc trong `shell-webview` không mất. Nên làm gói nhập prefs TRƯỚC lần chạy release đầu, không thì phải xoá `prefs.json` để nhập.
3. CÒN: role điện thoại như bảng trên.
4. CÒN: `apps/win` chưa gắn `HostBridge::keychain`. Native đọc được file nhưng không giải mã được token Telegram / GitHub, nên bot Telegram và GitHub coi như chưa đăng nhập. Token đã niêm trong file vẫn giữ nguyên.

Backup lần đầu: NÊN. Thoát Tauri, chép `%LOCALAPPDATA%\ccm` trừ `shell-webview`, `layoutlib`, `disk\index.bin`. Chưa làm tự động; gợi ý gói riêng: `boot` chép các file `.json` + `remote/` vào `ccm/backups/native-first-<ts>/` khi chưa có `instance.json`.

## Rà chỗ dev khác

| Mục | Bản release | Việc |
|---|---|---|
| AUMID, tên hiển thị | theo `Channel` | đúng. Build không đặt `ORRERY_CHANNEL` ra Preview vì `version.json` ghi `preview`; bản chính phải đóng gói bằng `--stable` |
| Protocol, autostart, mutex, pipe | `agent-monitor`, `Orrery`, theo data dir | đúng |
| `app/os_hub.rs:29-31` `data_dir()` | trả thư mục prefs khi không có env | SAI, ngoài vùng: mục tray mở thư mục dữ liệu / log mở nhầm `%APPDATA%\orrery-win`. Sửa thành `boot::single::data_dir()` |
| `vm/prefs.rs:233`, `vm/cache.rs:6` | `%APPDATA%\orrery-win`, `%LOCALAPPDATA%\orrery-win`, debug và release dùng CHUNG | ngoài vùng: chạy bản debug sửa luôn cài đặt UI bản release. Nên tách thư mục cho debug |
| `boot::single::VERSION`, `core_source.rs`, `app/settings_win.rs:14` | `0.1.0` từ `Cargo.toml` | ngoài phạm vi: nên dùng `host_core::channel::version()`, không thì kiểm cập nhật so sai |
| `vm/dev_core.rs:12` | `--source=dev` nối `127.0.0.1:4317` | kể cả debug: chỉ khi gọi rõ hoặc build không có `host`; nối vào app thật |
| Cổng điện thoại 4320 | mặc định của core, debug cũng vậy | debug bật Remote sẽ tranh cổng với app thật; đặt `CCM_REMOTE_PORT` |
| Keyring debug | thực tế là `Orrery Dev`, không phải `Orrery Win Dev` như hằng số | giữ nguyên, đổi là mất secret dev |

## Test

- `host-core` lib 1249/1249 (4 test mới đỏ trước); clippy `--all-targets -D warnings` sạch.
- `host-core` tích hợp (`headless`, `native_boot`, `routing`): 11/11.
- `apps/win`: `data_release` (6 test, 1 đỏ trước khi nối `claim`), `boot`, `arch`, `core_host`: 26/26. Test `core_env` viết cùng lúc với code, không có lượt đỏ riêng.
- `apps/win` lib (`boot`, `vm::core_env`, `vm::core_source`, `vm::git`, `os`): 126/126.
- 8 file test boot core / cửa sổ (`host_ui`, `toast_reply`, `settings_access9_core`, `fix_1216_core`, `files_view8_core`, `os_links`, `window_reopen`, `tray`): 25/25.
- `apps/win` clippy `--all-targets -D warnings`: exit 0. Còn 1 warning deprecated (`rustls` ring provider) ở dependency `host-core`, không thuộc phần sửa.
- `data_release` có test gọi `orrery-bridge.exe` thật trong thư mục tạm; thiếu file exe thì test tự bỏ qua (lượt này đã build sẵn nên có chạy).

## CHƯA KIỂM

- Bản release thật, cùng `ccm` thật, cùng Tauri 4.1.1 đang chạy; `cargo test --release`; build `--features e2e`; build không có `host`; mac.
- Quay về 4.1.1 sau khi native ghi: chỉ so code.
- `core_host` trên Windows bỏ qua đoạn hub shell: tìm `orrery-core` thiếu `.exe` (lỗi có từ trước, lệnh thử là cú pháp bash).
- Cài đè lên bản Tauri (A2).

## Đề xuất

Index `win.md`: "Thư mục dữ liệu / cổng / keyring theo debug hay release: `vm/core_env.rs::{identity_for,defaults,shield}`, `claim` ở `boot/mod.rs`". `host-core-identity.md`: "Keyring: gom vào `orrery-secrets` nhưng giữ mục cũ, `secret_store.rs::keeping_old_items`".

Commit: `feat(win,host-core): release builds use the real Orrery data folder, port and keyring, and keep the keyring items older versions still read`
