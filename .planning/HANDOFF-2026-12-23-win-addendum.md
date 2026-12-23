# Bổ sung cho máy Windows (2026-12-23)

Đọc sau `.planning/HANDOFF-2026-12-22-1745-win.md`. Đây là các việc máy mac phát hiện khi chạy app thật, có liên quan tới core dùng chung hoặc tới `apps/win`. Máy mac không sửa `apps/win`.

## Core dùng chung đã đổi

- `host-core/src/native_start.rs` (commit `fdbb0925`): khi app native khởi động, core giờ chạy disk map, episode (Telegram, điện thoại, giữ máy thức), power watch và trạng thái Run. Trước đó chỉ vỏ Tauri đã gỡ mới chạy các phần này, nên trang Disk báo "chưa có ở bản native". Cần thử lại trên Windows: trang Disk, giữ máy thức, thông báo Telegram / điện thoại.
- Facade mới `use_layout_kit`, `ws_take_requests`; `TermOpen::Ticket`.
- Chạy test với core release: đặt `CCM_SHELL_LOG=0`, nếu không stderr bị chuyển sang file log và mất phần sau của kết quả.

## Lỗi còn trên Windows

1. Pane do agent (MCP `open_session`), điện thoại, Telegram hoặc link mở / đóng không hiện trên app: `WinEffects::workspace_changed` (`apps/win/src/host/bridge.rs`) đang rỗng. Core trả `ok: true` dù không có pane nào. Core và mac đã xong ở gói N7 (commit `e8a5bcb0`). Windows nối theo mục "Windows phải nối" trong `.planning/native-ui/wp/MAC-N7-report.md`: gọi `ws_take_requests`, mở pty bằng `TermOpen::Ticket`, ghi layout bằng `ws_save_panes`.
2. Trang Devices còn dòng `devices.gaps` "Logcat chưa có ở bản native." (`apps/win/src/features/devices/render.rs:182`, `apps/win/i18n/p9`). Logcat đã có, nên bỏ dòng này.
3. Trả lời agent đang rảnh ngay trong thông báo (ngoại lệ 10) chưa chạy ở bản native: `toast.show` / `toast.hide` của core bị bỏ qua, vì phần thông báo riêng của mỗi app đã hiện. Nối thẳng sẽ ra 2 thông báo giống nhau.
4. Backup trên Windows bỏ sót `ccm.secretGuard`.
5. Công tắc trong Settings không có tác dụng, cần nối hoặc ẩn: keyHints, minimap, shellDone, agentShim, fileIcons, dust, foldMerged, devPreviewAutoOpen, contextWarn, costWarn, budget, cột "app" theo loại, âm thanh.
6. `apps/e2e-native/lib/shots.test.mjs`: 2 test đang fail, đã fail từ trước đợt mac.
7. Core cần đường huỷ cho tìm trong file.

## Cần chủ nhân quyết trước 5.0.0

- `migrate_bridges` chưa được gọi ở bản native, vì nó ghi vào `settings.json` thật của Claude.

## Đợt mac chiều 23/12 (đã merge W3 tới W11)

Core dùng chung đổi, chỉ thêm, chưa build trên Windows:
- `host-core/src/prefs_boot_backup.rs`: sao lưu lần đầu, cùng logic với `apps/win/src/boot/first_backup.rs` (thêm fsync, bỏ qua symlink). Nên chuyển Windows sang bản core rồi xoá bản riêng.
- `prefs_boot_import.rs`: `import_entries`, `legacy_values`; `import_into` gọi `import_entries`, hành vi như cũ. `webstorage.rs::keep_ccm`. 6 hàm mới trong `facade.rs`.

Mục "Cần chủ nhân quyết" về `migrate_bridges` ở trên đã hết hiệu lực: Windows gọi từ `591e5311`, mac gọi từ `217e0e15d`, chỉ ở bản phát hành.

Lỗi thấy khi review mac, Windows có cùng cách làm, cần kiểm:
1. Telegram: mất mạng khi `ccm:telegram-check-token` thì báo nhầm là token sai. Chỉ mã `token` mới là token sai.
2. Telegram: chưa chọn nhóm nhận thì `ccm:telegram-test` trả `ok` mà không gửi gì (`core-desk/src/telegram/discover.rs:53`). Đừng báo "đã gửi tin thử".
3. `apps/win/src/vm/core_source.rs:242` gọi `host_core::disk::start`, trong khi `native_start.rs` đã gọi khi boot. Lần hai chỉ in "[disk] map already managed", nhưng `organize::start` chạy hai lần. Nên bỏ dòng ở win.

Thêm ở gói A6:
4. `prefs_boot.rs::read_windows` ưu tiên `webstorage-export.json` dù đã có `webstorage-imported`: máy từng dùng Electron 3.5+ sẽ nhập cài đặt cũ, bỏ qua thay đổi trong 4.x. Mac đã sửa ở `prefs_boot_import.rs::legacy_values`; Windows chưa.
5. `apps/win/src/host/keychain.rs::WinBridge` trùng `host_core::keychain::VaultBridge` (mới). Nên dùng bản core.
6. `core-desk/src/bridge/install.rs::migrate` giờ sao lưu riêng rồi mới ghi, ghi theo symlink (chỉ unix). Cần chạy lại `cargo test -p core-desk` trên Windows.

## Đợt mac tối 23/12 (đã rebase lên `8496cdd39`)

Lint đang đỏ vì `apps/win/src/features/workspace/pane_sync.rs` (vào từ `8496cdd39`), máy mac không sửa được:
- `lint-ui-strings`: dòng 32 tới 34, chuỗi `"model"`, `"permission"`, `"effort"` (tên field, cần khai vào danh sách bỏ qua hoặc đưa ra ngoài thư mục feature).
- `lint-feedback`: dòng 53, `cx.background_executor().timer(RETRY)` là timer riêng.

Core dùng chung đổi, chưa build trên Windows:
- `workspace/service/waking.rs`: tin từ điện thoại, MCP, Telegram đánh thức pane đang nghỉ. Chỉ bật khi app gọi `ws_take_requests`; Windows chưa gọi nên giữ như cũ (từ chối).
- `ws.wake` đi qua `WorkspaceService::wake_asked`: app có đọc hàng đợi thì đẩy `PaneRequest::Wake`, không thì gọi `wake` như `8496cdd39`.
- `links.rs`, `instance.rs`: chuyển mọi link đang chờ (max 10) theo thứ tự; `open` và `focus` chạy lần lượt.
- `ccm:search` nhận `query.run` và `query.cancel`: Windows có thể nối nút Dừng tìm (việc 7 ở trên đã có đường huỷ).
- `ModelMirror` giữ cả `ui` (Windows) và `tracked`, `waking` (mac).

E2E dùng chung đổi: `runner.mjs`, `scenarios.mjs`, `telegram-unpaired-ignored`. `seed telegram` trên Windows vẫn `unsupported`. SPEC-09 ghi `CCM_TELEGRAM_API`, tên đúng là `CCM_TELEGRAM_URL_OVERRIDE`. Việc 6 ở trên (2 test `shots.test.mjs`) đã sửa; max bộ ảnh là 800 mỗi nền tảng.

## Đợt mac đêm 23/12 (gói C1 tới C5, nằm trên `0e7c134f6`)

Core dùng chung đổi, chưa build trên Windows. Theo code thì hành vi Windows giữ nguyên, mọi nhánh mới nằm sau `ToastBackend::Native` (chỉ bật trên macOS):
- `core-toast`: `to_native_message`, cờ `Toaster::native`; `ToastContent` thêm `key`, `terminal`, `event` (không ghi ra JSON).
- `host-core`: `services/agent_alert.rs`, `services/shell_notice.rs`, `desk_wire::goes_to_serve`, `term_hub::with_shim`; `app_flags::KEYS` 15 khoá. `desk:disk-alert` có thêm trường `first`.
- `e2e-proto`: fixture `agent`, `telegram-route`. Windows chưa có adapter và chưa có lệnh `toast-reply` nên các kịch bản đó vẫn skip.

Thấy khi làm, Windows nên kiểm (con chỉ đọc code, chưa chạy):
1. Cảnh báo ổ đĩa không tới Toaster: không chỗ nào chuyển `desk:disk-alert` cho collector.
2. Nút gửi thử thông báo gọi `ccm:notify-test`, core không có kênh này. Mac gửi `notify.test` cho collector.
3. `loop`: đường cũ báo lại nhiều lần trong một đợt (test mac đo được 15 và 26 lần). Bản sửa: `check_loop_episodes`.
4. `shellDone` có trong Settings nhưng không thấy chỗ gọi; `agentShim` chưa đọc pref.
5. Hai lint đỏ ở `pane_sync.rs` vẫn còn (nay là dòng 33 tới 35 và 54).

## Đợt mac 24/12 (gói D1, nằm trên `d6136442d`)

- Mac đã có Cài đặt chia tab, trang Điện thoại / Telegram / Android riêng, `ccm.workspace.maxPanes`. `apps/core` không đổi ở gói này.
- E2E dùng chung: `lib/sandbox.mjs` thử xoá thư mục tạm lại tối đa 10 lần, vì app còn ghi file lúc đang đóng.
- `npm run qa` còn đúng 2 lint đỏ, đều ở `pane_sync.rs`.

## Phát hành (làm ở máy Windows)

Kiểm bằng `gh` ngày 24/12:
1. `desktop.yml` tải `orrery-remote.apk` từ release `remote-apk-v<version>`. Release `remote-apk-v5.0.0` chưa có, thiếu thì job build dừng. Phải tạo release này trước.
2. Repo chỉ có secret `MAC_SIGN_P12_BASE64`, `MAC_SIGN_P12_PASSWORD`. Chưa có `ANDROID_KEYSTORE_B64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD` nên CI không tự ký APK: build và ký trên máy, rồi tải lên tay.
3. CI hay thiếu máy macOS: job bị huỷ sau 15 phút với "The job was not acquired by Runner", không phải lỗi code. Bước đóng dmg gặp vậy thì chạy lại job.
4. Trước khi phát hành: chạy test Windows cho core đã đổi (các mục "chưa build trên Windows" ở trên) và sửa 2 lint ở `pane_sync.rs`.
