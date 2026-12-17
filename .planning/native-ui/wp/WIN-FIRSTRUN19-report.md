# WIN-FIRSTRUN19 báo cáo: DONE cho mục 1, 2, 3, 4, 6 (mục 5 bỏ theo lệnh, còn mục CHƯA KIỂM)

Ngày 2026-12-18. Không chạy bản release, không `cargo test --release`, không đọc / ghi `%LOCALAPPDATA%\ccm` thật, `shell-webview` thật, keyring `Orrery` thật. Test chỉ trên thư mục tạm, keyring giả là file JSON tạm (`FileSecrets`).

## Đã đổi

| File | Nội dung |
|---|---|
| `apps/win/src/boot/first_backup.rs` (mới, 143 dòng) | `run(data_dir, stamp, copy)`: chưa có `ccm/native-first.json` thì chép mọi file `*.json` ở gốc `ccm/` + cả cây `remote/` (bỏ `remote/apk/`, bỏ symlink) vào `backups/native-first-<ts>.partial/`, kiểm cỡ từng file, đổi tên thành `native-first-<ts>/`, rồi mới ghi dấu `native-first.json` (tmp + rename). Lỗi bất kỳ: xoá đúng thư mục `.partial` vừa tạo, không ghi dấu, trả `Failure { file, kind }`. Không bao giờ xoá / sửa file gốc. Không đụng `shell-webview`, `layoutlib`, `disk/`. Cài mới (không có file nào): chỉ ghi dấu |
| `apps/win/src/boot/first_run.rs` (mới, 70 dòng) | `backup_or_stop`: chỉ khi `Identity::Real`; lỗi thì `fatal::fail` (hộp thoại + exit 1) với `firstRun.backupFailed` / `firstRun.diskFull`; log chỉ có số file / số byte. `import_prefs(core, legacy_running)` + `import_prefs_on_start` (chỉ `Real`, bỏ qua khi Tauri còn chạy) |
| `apps/win/src/boot/mod.rs` | `first_run::backup_or_stop(&dir)` ngay sau `single::start` (đã qua khoá 1 bản + kiểm Tauri), trước `crash::install` / cửa sổ. `log::start` / `crash::install` dùng `single::version()` |
| `apps/win/src/boot/single.rs` | `pub fn version()` = `host_core::channel::version()` (bản không `host`: `CARGO_PKG_VERSION`). Giữ `VERSION` vì `e2e/bridge.rs` (ngoài vùng) còn dùng |
| `apps/win/src/host/keychain.rs` (mới) + `host/mod.rs` | `WinBridge` cài `HostBridge::keychain` = `Vault::new(vault::secrets(), legacy::source())`, giống `ShellBridge` của Tauri |
| `apps/win/src/vm/core_source.rs` | Sau `facade::prepare`: `keychain::install_os`, `first_run::import_prefs_on_start`, trước `attach` / `boot_with` (trước khi Services ghi prefs). `HostConfig.version` = `host_core::channel::version()` |
| `apps/win/src/app/os_hub.rs` | `data_dir()` = `boot::single::data_dir()` (tray mở đúng `ccm`, `instance_key` theo đúng thư mục) |
| `apps/core/crates/host-core/src/prefs_boot.rs` | `imported(data_dir)`: đọc `prefs.json` / `.tmp` / `.bak`, có object `imported` mới là đã nhập. `plan()` dùng `imported` thay `has_prefs` |
| `apps/core/crates/host-core/src/prefs_boot_import.rs` (mới, submodule `#[path]`, không sửa `lib.rs`) | `import_into(prefs, probe, legacy_running) -> ImportStep`: đã có dấu thì `Already`; Tauri chạy thì `Waiting`; `prefs.json` chỉ đọc thì `ReadOnly`; có key thì `Prefs::import(.., ImportMode::First)` (ghi `backups/prefs-import-<ts>.json`, đặt `imported`, flush; key native đã ghi được giữ, key thiếu được thêm) |
| `apps/win/i18n/{en,vi}.json` | thêm `firstRun.backupFailed`, `firstRun.diskFull` (chỉ thêm 2 dòng sau `instance.legacy`) |

Dấu "đã nhập" dùng trường `imported` có sẵn trong định dạng `prefs.json` (SPEC-02, `core_prefs::Doc::imported`; Tauri 4.2 cũng đặt trường này), không thêm file mới.

## Mục 2: đọc localStorage WebView2

- Đường đọc: `shell-webview\EBWebView\Default\Local Storage\leveldb`, khoá `_<origin>\0<kiểu><tên>` (Chromium: kiểu 0 UTF-16LE, 1 Latin-1), origin `http://127.0.0.1:4317`, chép sang thư mục tạm rồi mới mở (bỏ `LOCK`). Thứ tự: `webstorage-export.json` nếu có, origin đúng, rồi origin loopback có nhiều key nhất.
- Căn cứ: 4.1.1 đặt `data_directory(ccm\shell-webview)` cho cửa sổ chính (`git show v4.1.1:apps/shell/src/window.rs:50`, `config.rs:169`), origin `cfg.origin()` = `http://127.0.0.1:<port>`; 4.1.1 không có `prefs.json`. Bộ đọc `host_core::webstorage::read_leveldb` là bộ đã dùng thật cho lượt nâng Electron lên Tauri (`apps/shell/src/webstorage.rs::with_import`).
- CHƯA KIỂM trên thư mục thật (cấm đọc). Thư mục con `EBWebView\Default` là bố cục chuẩn WebView2 / Chromium nhưng chưa nhìn tận mắt trên máy này. Đọc không ra thì không đặt dấu, lần mở sau thử lại, log ghi `prefs import: Nothing`.
- Cách kiểm an toàn trước lần chạy đầu (chủ nhân tự làm): thoát Tauri, chép `ccm\shell-webview\EBWebView\Default\Local Storage\leveldb` ra thư mục tạm, rồi trong `apps/core` chạy `ORRERY_TEST_LOCAL_STORAGE=<thư mục tạm> cargo test --locked -p host-core --lib real_local_storage_fixture_is_read_when_provided` (test có sẵn, chỉ đọc bản chép).
- Đường dự phòng không phải đoán định dạng: đặt file `ccm\webstorage-export.json` dạng `{"local":{"ccm.x":"..."}}`; `import_into` đọc file này trước LevelDB.

## Tiêu chí: 5/5 trong phạm vi

1. Backup lần đầu: có. 2. Dấu đã nhập riêng + nhập một lần: có (đọc thật chưa kiểm, xem trên). 3. Keychain: có. 4. `os_hub::data_dir`: có. 6. VERSION: có (trừ 2 chỗ ngoài vùng).

## Test (số thật)

- `host-core --lib prefs_boot`: đỏ trước (compile, thiếu `imported` rồi thiếu `import_into`), xanh 17/17 (9 cũ + 2 mới trong `prefs_boot.rs` + 6 trong `prefs_boot_import.rs`). Ca: lần đầu, lần hai, `prefs.json` native đã ghi nhưng chưa nhập (key native giữ nguyên), Tauri đang chạy, backup lỗi (không đặt dấu, lần sau thử lại), không có webview, `prefs.json` chỉ đọc. Test cũ `an_existing_prefs_file_means_ready...` đổi file mẫu `{}` thành file có `imported` vì hành vi cũ chính là lỗi gói này sửa.
- `apps/win --lib the_tray_opens`: đỏ trước (runtime, `os_hub.rs:388`), xanh sau.
- `apps/win --test firstrun19` (mới): đỏ trước (compile, thiếu `single::version`), xanh 9/9. Ca: lần đầu (đúng 6 file, bỏ `shell-webview` / `layoutlib` / `disk/` / `remote/apk` / `backups/`, file gốc không đổi byte, dấu không chứa secret), lần hai (không chép gì), lỗi chép giữa chừng (không dấu, không sót `.partial`, gốc không đổi, thông báo không chứa nội dung file, lần sau chạy lại được), đĩa đầy (`StorageFull`, en + vi), cài mới, thứ tự gọi trong `boot::run`, version, keychain mở được token Tauri niêm bằng cùng khoá và ngược lại, nhập prefs một lần và `Waiting` khi Tauri chạy.
- `apps/win --lib -- os_hub boot:: vm::core_env vm::core_source`: 27/27.
- `apps/win --test data_release --test boot --test core_host --test os_links`: 27/27.
- `apps/win --test arch`: 3/5, 2 đỏ ở file agent khác (`features/workspace/look.rs:28` dùng `rgb(`, `features/workspace/chat.rs` thiếu key `chat.user`), không thuộc gói.
- clippy `--all-targets -D warnings`: `host-core` sạch, `apps/win` sạch.
- `node scripts/native-arch-check.mjs`: 1 vi phạm có từ trước (`ui-base/src/theme/generated.rs`).

## Chủ nhân làm trước lần chạy release đầu

1. Thoát hẳn Orrery 4.1.1 (tray, Quit). Native tự từ chối mở khi Tauri còn chạy, nhưng thoát trước thì LevelDB không bị ghi dở.
2. Nên tự chép tay `%LOCALAPPDATA%\ccm` (trừ `shell-webview`, `layoutlib`, `disk\index.bin`): backup tự động chỉ gồm `*.json` gốc + `remote/`, KHÔNG gồm `accounts/`, `history/`, `notes/`, `cmdhist/`, `runs/`, `checkpoints/`, `edits/`, `hooks/`...
3. Chạy test đọc LevelDB trên bản chép (mục 2) nếu muốn chắc phần nhập cài đặt.
4. Điện thoại: quay về 4.1.1 thì máy "chỉ xem" thành toàn quyền (4.1.1 không đọc `role`). Muốn thử rồi quay về thì gỡ ghép máy "chỉ xem" trước.
5. Build bản chính bằng `--stable` (version.json đang ghi `preview`).
6. Sau lần mở đầu, kiểm: `ccm\native-first.json`, `ccm\backups\native-first-<ts>\`, `ccm\backups\prefs-import-<ts>.json`, `prefs.json` có `"imported"`, token Telegram / GitHub hiện là đã đăng nhập.

## Rủi ro

- Backup chạy trên thread chính trước khi có cửa sổ: thư mục lớn (vd `usage-index.json` vài chục MB) làm lần mở đầu chậm vài giây, một lần.
- Backup dừng app khi lỗi, kể cả lỗi quyền trên một file lẻ: đúng yêu cầu "dừng và báo", nhưng chủ nhân phải sửa rồi mới mở được.
- `keychain.available` tạo khoá mới nếu keyring KHÔNG có `safe-storage-key` (giống Tauri). Đọc keyring lỗi thì không tạo (`vault.rs::master`).
- Nhập prefs chạy trên thread core, trước `boot_with`; LevelDB to thì chép mất thêm thời gian ở lần đầu.

## Ngoài phạm vi (cần gói khác)

- Mục 5: `vm/prefs.rs:233` và `vm/cache.rs:6` dùng chung `%APPDATA%\orrery-win` / `%LOCALAPPDATA%\orrery-win` cho debug và release. Đề xuất: thư mục theo `core_env::current()`: `Dev` dùng `orrery-win-dev`, `Real` giữ `orrery-win`; test thuần `dir_for(Identity)`.
- `app/settings_win.rs:14` và `e2e/bridge.rs:39` còn `CARGO_PKG_VERSION` / `single::VERSION` (`0.1.0`): đổi sang `boot::single::version()`.
- Settings > Diagnostics hiện số key đã nhập / bị từ chối (SPEC-10 mục 4.1 bước 6): chưa làm.
- `HostBridge::picker` / `runtime` cho native chưa cài (để mặc định).

## CHƯA KIỂM

- Bản release thật trên `ccm` thật, keyring `Orrery` thật, Tauri 4.1.1 thật.
- Đọc LevelDB WebView2 thật (mục 2).
- Hộp thoại lỗi backup thật (`os::inform`) chưa nhìn; chỉ kiểm chuỗi.

## Đề xuất dòng index

- `win.md`: "Lần mở đầu: backup `boot/first_backup.rs` (dấu `ccm/native-first.json`), gọi ở `boot/mod.rs` sau `single::start`; nhập prefs Tauri `boot/first_run.rs::import_prefs` -> `host_core::prefs_boot::import_into`; keychain `host/keychain.rs`."
- `host-core-identity.md`: "Prefs đã nhập = trường `imported` trong `prefs.json`, `prefs_boot::imported`, không suy từ file tồn tại."

## Commit message

`feat(win,host-core): back up the data before the first native start, import the Tauri settings once by an explicit mark, unlock sealed tokens, and report the shipped version`
