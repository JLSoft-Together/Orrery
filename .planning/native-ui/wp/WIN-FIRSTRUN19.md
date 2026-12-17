# WIN-FIRSTRUN19: lần đầu mở bản release native trên dữ liệu thật

- Chặn bởi: WIN-DATA17 đã commit. Phần chạm `app/**` chờ ORCA-OP3 commit. Đọc `WIN-DATA17-report.md` (mục "Rủi ro dữ liệu" và "Rà chỗ dev khác"), `SPEC-10-release-migration.md`, `GAP-win-native.md`.
- Cho tới khi gói này xong: KHÔNG chạy bản release native trên `%LOCALAPPDATA%\ccm` thật.
- Việc, theo thứ tự:
  1. Backup lần đầu: chưa có dấu "native đã chạy" thì chép các file `.json` và `remote/` vào `ccm/backups/native-first-<ts>/` TRƯỚC mọi lần ghi khác. Chép lỗi thì dừng và báo, không chạy tiếp. Không chép `shell-webview`, `layoutlib`, `disk/index.bin`. Bản backup chứa dữ liệu đã niêm, không được ghi ra log.
  2. Nhập cài đặt của Tauri (khoảng 190 key trong localStorage): `host-core::prefs_boot::plan` coi `prefs.json` có sẵn là đã nhập, trong khi native tự ghi file này ngay lần đầu. Phải có dấu "đã nhập" riêng, không suy từ việc file tồn tại. Tìm hiểu trước cách đọc localStorage của WebView2 khi Tauri đã thoát; chưa đọc được chắc chắn thì ghi report và đề xuất, không đoán định dạng.
  3. Gắn `HostBridge::keychain` cho `apps/win` để giải mã token Telegram / GitHub đã niêm.
  4. `app/os_hub.rs::data_dir()` dùng `boot::single::data_dir()` (tray đang mở nhầm thư mục).
  5. Tách thư mục prefs / cache `orrery-win` của debug khỏi release.
  6. `VERSION` dùng `host_core::channel::version()` thay `0.1.0`.
- Test: chỉ trên thư mục tạm và keyring giả. Đủ các ca: lần đầu, lần hai, đã có `prefs.json` nhưng chưa nhập, chép lỗi giữa chừng, đĩa đầy, Tauri còn đang chạy. Không đụng `ccm` thật, keyring `Orrery`, app đang chạy.
- Rủi ro cần nói với chủ nhân trước lần chạy đầu: quay về 4.1.1 thì điện thoại vai trò "chỉ xem" thành toàn quyền, vì 4.1.1 không đọc `role`.
- Model: opus. Report: `WIN-FIRSTRUN19-report.md`.

## Nhật ký
- 05:07 host-core: plan() dùng dấu `imported` trong prefs.json thay vì file tồn tại; thêm `prefs_boot_import.rs::import_into` (đỏ compile trước, xanh 17/17 `--lib prefs_boot`).
- 05:13 apps/win: thêm boot/first_backup.rs, boot/first_run.rs, host/keychain.rs, key i18n firstRun.*; test os_hub data_dir đỏ (runtime) trước khi sửa.
- 05:23 Nối: boot::run gọi first_run::backup_or_stop sau single::start; core_source cài keychain + nhập prefs; os_hub::data_dir và VERSION theo channel. Xanh: firstrun19 9/9, lib 27/27, data_release+boot+core_host+os_links 27/27, prefs_boot 17/17, clippy 2 crate sạch; arch đỏ do file features/workspace của agent khác.
- 05:23 Viết WIN-FIRSTRUN19-report.md (DONE mục 1,2,3,4,6; mục 5 chỉ đề xuất; đọc LevelDB thật CHƯA KIỂM).
