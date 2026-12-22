# HANDOFF Orrery: agent Android, win, mac, core (2026-12-22 12:10)

Đọc file này là làm tiếp được. Trả lời tiếng Việt, gọi "chủ nhân", xưng "con". File này thay `archive/HANDOFF-2026-12-22-0930-mac-win.md`. Plan đợt này: `.planning/PLAN-2026-12-22-device-agent.md`.

## 1. Đang ở đâu

- Branch `master`, commit của đợt này nằm ngay sau `a3e82031`. Chưa push: lần cho push gần nhất chỉ áp cho `a3e82031`.
- Kiểm tra cuối trên bản gộp:
  - win: 2438 pass, 0 fail, clippy sạch.
  - core cả workspace: lượt đủ 4772 pass, 1 fail (win phụ thuộc thẳng `core-store`, đã sửa qua `core_vm::derive::recap`); sau sửa chạy lại `layer-rules`, `core-vm`, `host-core`, `ffi-swift` 1945 pass, 0 fail; clippy workspace sạch.
  - mac: `swift test` 1815 pass, 2 skip, 1 fail do worktree thiếu `apps/core/target/release/orrery-core`; build file đó rồi chạy lại `HotBytesTests` + `CoreLiveTests` đều pass. `CoreLiveTests` tự bỏ qua khi thiếu file này mà vẫn báo pass.
  - script: native-arch-check, lint-ui-strings, lint-feedback, index-check, golden-check sạch.
- Bản dex hiện tại (`12135e90…`) CHƯA chạy trên điện thoại thật. Bản dex đầu đã qua đủ trên vivo V2453A (sdk 36). Lần chạy lại với bản dex thứ hai hỏng vì máy tự khoá màn hình, không phải lỗi code.

## 2. Phiên này đã làm

- Agent Android riêng của Orrery, crate `core-adb` (`.code_index/core-adb.md`): Java dex chạy bằng `app_process`, socket `orrery_agent_v1`, sống song song với agent của jin-tools. Chỉ start khi có lệnh cần, tự thoát sau 10 phút không có client. Lỗi thì về đường adb cũ.
- Devices + MCP (`.code_index/core-desk-device-agent.md`): 6 channel, 6 tool MCP điều khiển máy, công tắc "Cho agent chạm và gõ trên thiết bị" (mặc định bật; tắt thì cấm cả đọc clipboard), nút Bật màn hình ở win và mac. Tool điều khiển không tự đổi sang máy khác.
- Cài XAPK / APKS / APKM kèm OBB và asset pack install-time (`.planning/COMPARE-adb-jin-tools.md`): confirm hiện package, version, dung lượng, thiết bị.
- Win: problem bar đọc thêm `ccm:check-run` và output terminal; bản nháp khôi phục chữ chưa lưu (`.code_index/win-files-drafts.md`); "Include content" từ desktop; Job popover; Shots build + cài.
- Share mode che thêm key dạng `sk-`, `AIza`, `AKIA`, `xox?-` (`core-vm/src/text/mask_text.rs`).

## 3. Việc tiếp (theo thứ tự)

1. Chạy lại agent trên điện thoại thật: cắm máy, mở khoá, giữ màn hình sáng khoảng 1 phút. Trong `apps/core`:
   - `ORRERY_TEST_SERIAL=<serial> cargo test -p core-adb --test real_device -- --ignored --nocapture --test-threads=1`
   - `ORRERY_TEST_SERIAL=<serial> cargo test -p core-desk --test device_real -- --ignored --nocapture`
   - Test chỉ dùng app Settings và tự dọn. Test đầu cho máy ngủ ở cuối. Không đụng `dev.ccm.orrery.remote`.
2. Kiểm `ccm.secretGuard` và `ccm.clickMenu`: Settings (win `vm/pref_defs.rs`, mac `SettingsPrefDefs.swift`) có thể không ghi tới prefs của core, nơi `host-core/src/remote/secret_gate.rs` và `services/facts.rs` đọc. Chưa xác nhận. Nếu đúng thì công tắc không có tác dụng với Remote.
3. Còn hở, chấp nhận tạm:
   - Hai app ghi `adb-devices.json` cùng lúc vẫn có khe vài ms.
   - Cờ `screenOff` còn tới khi bấm nút, dù máy đã khởi động lại.
   - Cài `.apk` đơn hoặc app bị tắt giữa chừng thì không abandon được session.
   - Bấm "Bỏ" ở hộp thoát vẫn giữ nháp, lần mở sau có banner.
4. Chưa thử: xem màn mới bằng mắt trong app thật, tool MCP từ session Claude thật, shutdown / logoff Windows, gói XAPK / APKS thật, build Flutter thật cho Shots. Console popover chưa làm (native chưa có nguồn dữ liệu).
5. Cần máy Windows hoặc điện thoại: G2, G3, G14 (win); H1, H2, H4, H5 (Compose).
6. Chủ nhân duyệt bằng mắt: baseline `apps/mac/Tests/SceneSnapshotTests/baseline/`, ảnh Compose `home_offline_*`. QA tay: VoiceOver, IME, cursor link, paste ảnh, J / K Git Log, nạp lại MCP với session thật, chip CLI Update / Doctor, gửi ảnh cho agent.
7. `@ccm/pwa` typecheck chưa chạy được: thiếu target `wasm32-unknown-unknown` (chủ nhân quyết có cài không).

Báo cho phía jin-tools: `FrameDisplay.java` tạo display với `secure=true` trên Android 11 trở xuống, có thể chụp cả cửa sổ `FLAG_SECURE`. Orrery đã đổi thành `false`; jin-tools dùng cùng đoạn code.

## 4. Quyết định và ràng buộc

- Commit vào `master` khi xong một đợt đã kiểm; push chỉ khi chủ nhân bảo. Không trailer `Co-Authored-By`.
- Không comment trong code. i18n en + vi, màu token, status = icon + chữ + màu. `AppModel.swift` ≤ 300 dòng.
- "Include content": điện thoại hoặc desktop đều tắt được; desktop không bật được khi điện thoại đã tắt.
- Máy có cả Orrery và jin-tools thì ưu tiên Orrery. Repo jin-tools chỉ đọc.
- Mỗi thao tác ghi ra ngoài chỉ hỏi confirm một lần. Token và mật khẩu do chủ nhân tự nhập.
- Subagent luôn ghi `model`, max 4 cùng lúc; cấm vòng `while` / `until` + `sleep`, `pgrep -f`, `tail -f`, `npm run qa`.
- Test hay chập chờn khi máy tải nặng, chạy lại riêng: `host-core watch_events_reach_only…`, `preview::exec::tests::runs_git_and_caps_output`, `flutter_preview`, `disk::organize`.
- Test core đứng ở 0% CPU: đếm file trong `target/debug/deps`; quá nhiều thì đổi `CARGO_TARGET_DIR` hoặc hỏi chủ nhân để xoá cache.
- Ổ đĩa từng đầy giữa đợt (cache build các worktree 330 GB): `swift test` báo lỗi `Libtool` / `CodeSign` không rõ lý do. Gặp lại thì xem `df -h`, xoá `.build` của worktree đó rồi build lại.

## 5. File cần đọc lại

`.planning/PLAN-2026-12-22-device-agent.md`, `.planning/COMPARE-adb-jin-tools.md`, `.planning/native-ui/GAP-win-native.md`, `.code_index/_meta.md`.
