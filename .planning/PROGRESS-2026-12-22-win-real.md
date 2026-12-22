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

## Quyết định chủ nhân

- 22/12: đồng ý build bộ cài release ở W7 (`npm run dist:native -- --win --preview`). Chủ nhân tự bấm cài.
- 22/12 (sau): chủ nhân cho con tự cài bản Preview và tự test W7 (thay cho việc chủ nhân bấm). Vẫn sao lưu `%LOCALAPPDATA%\ccm` trước khi cài; nếu 4.1.1 đang có pane chạy việc thì hỏi trước khi thoát.

## Báo máy mac

- Core đổi (W3): `core-desk/src/agent_data/service.rs` tổng files / bytes dùng `fold(0.0)`, hết "-0 files". Cần build lại core.
- App mac nhiều khả năng cũng chưa gọi `host_core::disk::start` sau boot (chỉ shell Tauri cũ gọi), nên Disk báo "Not available". Win sửa ở `apps/win/src/vm/core_source.rs` (start sau boot, stop trước shutdown); mac cần làm tương tự ở phía `ffi-swift` / `apps/mac`.
