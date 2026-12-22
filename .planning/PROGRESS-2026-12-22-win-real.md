# PROGRESS Windows thật (2026-12-22)

Theo `.planning/HANDOFF-2026-12-22-1745-win.md`. Repo máy này: `F:\work\web\Orrery`.

## W0. Đồng bộ, mốc

- `master` = `origin/master` = `71ca8ce7`. Cây sạch (chỉ có `.jin/qa/`, `apps/web/.vitest/json/output.json` chưa track, không phải của đợt này).
- `package-lock.json` đổi, đã `npm install` (thêm 137 package).
- Stash cũ (`stash@{0..2}`, từ v98 và v1.2.3) để nguyên.
- Cache: `apps\core\target` 133 GB (debug 131 GB) đã `cargo clean --profile dev`; `apps\win\target` 26,7 GB giữ.
- Cache worktree cũ đã xoá theo lệnh chủ nhân (17 GB): `Orrery-rel` core + shell target, `.claude/worktrees/agent-a52c2ed638eec1385` shell target. Worktree vẫn giữ.
- Ổ F còn trống 302 GB sau khi dọn.

## W1. Test `apps/core` (ĐẠT)

- Cả bộ: 4656 pass, 0 fail, 20 ignored (ignore có sẵn từ trước). Log `.jin/logs/w1-core-test*.txt`.
- `core-desk` `worktrees_take_tests.rs`: repo tạm bị `core.autocrlf=true` của Windows đổi `\n` thành `\r\n`, tắt autocrlf trong repo tạm.
- `ui-api` `contract_host.rs`: `diskmap-fastscan {"drive":"C"}` trên Windows chạy quét MFT thật, host ra `started`, typed ra `busy`. Windows dùng ổ không hợp lệ để hai bên cùng `unsupported`. Nhánh MFT hợp lệ chỉ được phủ ở `core-disk` `mft_pipe`.
- `ffi-swift` không lỗi trên Windows.

## W2. Test + clippy `apps/win` (ĐẠT)

- 2571 pass, 0 fail, 2 ignored; clippy `-D warnings` sạch. `perf_orbit` xanh (3 test, 1,35 s). Log `.jin/logs/w2-win-*.txt`.
- 23 test đỏ lần đầu, đều do test viết cho mac, không có bug trong `apps/win/src`:
  - `compare_x5_core`: `canonicalize` ra `\\?\F:\...` git không nhận; cặp lấy ngược tự dựng `Side` lệch đường dẫn core.
  - `cmdhist_x4`: `/w` không tuyệt đối trên Windows, dùng `C:\w`.
  - `files_*`: Disk giả chỉ hiểu `/`, thêm `slashed()` (lưu ý: đổi cả nội dung chuỗi, test nội dung có `\` sau này phải tránh kit này).
  - `s1_share_table`: nhãn máy dùng `os_name()` thay "Local Mac".
- Clippy cảnh báo ở crate phụ thuộc (không đỏ): `core-desk` `mut` thừa, `host-core` `rustls ring::default_provider` deprecated.

## W3. Màn nhóm A (ĐẠT sau khi sửa)

| Màn | Kết quả |
|---|---|
| Disk, Organize | ĐẠT sau sửa: kế hoạch (11 chuyển, 3 bỏ qua), chạy, hoàn tác, rule, thư mục rỗng vào Recycle Bin. Organize từ chối thư mục trong `AppData` (đúng thiết kế) |
| Disk, Agent data | ĐẠT xem + quét (dữ liệu giả `CLAUDE_CONFIG_DIR` tạm). Move từ chối đúng khi Claude đang chạy. Clean / strip CHƯA KIỂM: dữ liệu giả không có nhóm dọn được, không có ảnh |
| Terminal `Ctrl+Shift+H` | ĐẠT trên PowerShell. cmd / Git Bash riêng CHƯA KIỂM: bản debug chỉ mở pane PowerShell |
| Thanh trạng thái, chip CLI cũ | ĐẠT: Update / Doctor gõ lệnh, không Enter |

Sáng + tối, không cuộn ngang. 6 lỗi đã sửa:
1. Disk báo "Not available" cả bộ: `host_core::disk::start` chỉ shell Tauri cũ gọi. Win gọi sau boot (`vm/core_source.rs`).
2. Organize rỗng báo "đã sắp xếp hết" dù có file bị bỏ qua.
3. Agent data hiện "-0 files": `sum()` f64 rỗng ra -0.0 (core `agent_data/service.rs` + `vm/disk_fmt.rs`).
4. Agent data kẹt "Measuring" sau scan.
5. Banner lỗi bị cắt chữ.
6. Banner "index rỗng" còn sau khi quét xong.

Test win 2576 pass, 0 fail; clippy sạch.

## W2b. Bỏ thay đổi đã stage của file đổi tên (ĐẠT)

- `vm/git_write.rs` `discard_staged_change`: tên cũ đang có trên đĩa thì chỉ `restore --staged`, không ghi đè file người dùng tạo lại. Test `changes_git8_write::h4_*` (đỏ trước sửa).

## W4a. So sánh + Run (ĐẠT sau khi sửa)

| Màn | Kết quả |
|---|---|
| So sánh, 2 đoạn chữ | ĐẠT (sáng); tối CHƯA KIỂM riêng |
| So sánh, 2 worktree | ĐẠT (tối), lấy file đúng chiều; sáng CHƯA KIỂM |
| Run, sửa config | ĐẠT sáng + tối |
| Run, so 2 APK | ĐẠT (tối) |
| Run, release build | ĐẠT mở sheet; build thật CHƯA KIỂM (cần project có keystore, preflight xanh) |
| Run, kiểm bản build | CHƯA KIỂM: không có bản build project thật |

4 nghi vấn của máy mac đều là lỗi thật, đã sửa (test `run_w4.rs`):
1. Lưu config ghi đè file đổi ngoài app: giờ đọc lại, khác thì từ chối, giữ chỗ sửa. Khe nhỏ còn lại: core chưa kiểm phiên bản lúc ghi.
2. Dòng tiến độ build luôn trống: core gửi object `{text}`, win đọc chuỗi.
3. Build lỗi trước khi có `sessionId` kẹt "đang chạy": giữ event (max 64) rồi phát lại; reply không `sessionId` là lỗi.
4. Config dùng chung lưu env dạng chữ thường: thêm dòng cảnh báo.

LOW chưa sửa: hàng sheet kit cao cố định, detail dài nằm sát nhau. `changes_git8_write::m1_*` đỏ 1 lần khi chạy cả bộ lúc máy tải, chạy riêng xanh (theo dõi).

## W4b. History + Settings + Devices

| Màn | Kết quả |
|---|---|
| History: tìm prompt, timeline, tool chưa dùng, recap, export CSV | ĐẠT (tối); sáng CHƯA KIỂM |
| Settings: công tắc thông báo | LỖI (đã sửa, bug 1); tối |
| Settings: nhắc nghỉ, click menu, secret guard | ĐẠT (tối): core nhận cờ, file prefs của core ghi 0 sau khi thoát; nhắc nghỉ chỉ kiểm bằng cờ + code (chu kỳ 45 phút) |
| Settings: tiếng (ccm.sound) | LOW chưa sửa: không có chỗ nào đọc cờ này |
| Devices: danh sách, App data (đọc), đổi tên + trả lại | ĐẠT (tối) |
| Devices: mở DB trong App data | LỖI (đã sửa, bug 2 ở core) |
| Devices: Wi-Fi connect, đường lỗi | LỖI (đã sửa, bug 3); đường thành công CHƯA KIỂM (cần adb tcpip trên máy) |
| Devices: chú thích hàng AVD | LỖI nhỏ (đã sửa, bug 4) |
| Sáng cho 3 màn | CHƯA KIỂM: phải build lại app e2e sau khi thêm mark |

1. Công tắc thông báo theo loại (Waiting/Done/Context) không có chỗ đọc ở win: `vm/notify.rs` `NotifyKind::allowed`, `app/notify_hub.rs` `observe`, `app/root_agent.rs` `check_context`. Test `settings_w4b::*`.
2. `adb exec-out` nhận nhiều tham số nên adb nối lại làm mất dấu nháy: mở DB báo "no app with this package". Sửa ở core, thêm hàm, không đổi kênh: `core-desk/devices/adb_io.rs` `exec_out_words` + `files.rs`. Test `adb_io::tests::exec_out_*`.
3. `features/devices/view.rs` `run` hiện mã lỗi thô (`connect-failed`): dùng `failure_text` (`vm/devices_conn.rs`). Test `devices_w4b::a_failed_connect_*`.
4. Chú thích AVD lặp "API 24 API 24": `vm/devices_caption.rs`. Test `devices_w4b::an_emulator_caption_*`.

Thêm mark e2e cho công tắc, checkbox, nút, rail, ô nhập, thẻ theme.

## Quyết định chủ nhân

- 22/12: đồng ý build bộ cài release ở W7 (`npm run dist:native -- --win --preview`). Chủ nhân tự bấm cài.
- 22/12: chủ nhân dặn để ý ổ cứng không được đầy. Sau mỗi gói đo: `target` một app > 45 GB, F trống < 100 GB hoặc C trống < 30 GB thì `cargo clean --profile dev` app đó giữa 2 gói (không lúc subagent đang build). Mốc lúc dặn: C 107 GB, F 285 GB trống; core target 24 GB, win target 38 GB.
- 22/12 (sau): chủ nhân cho con tự cài bản Preview và tự test W7 (thay cho việc chủ nhân bấm). Vẫn sao lưu `%LOCALAPPDATA%\ccm` trước khi cài; nếu 4.1.1 đang có pane chạy việc thì hỏi trước khi thoát.

## Báo máy mac

- Core đổi (W3): `core-desk/src/agent_data/service.rs` tổng files / bytes dùng `fold(0.0)`, hết "-0 files". Cần build lại core.
- App mac nhiều khả năng cũng chưa gọi `host_core::disk::start` sau boot (chỉ shell Tauri cũ gọi), nên Disk báo "Not available". Win sửa ở `apps/win/src/vm/core_source.rs` (start sau boot, stop trước shutdown); mac cần làm tương tự ở phía `ffi-swift` / `apps/mac`.
