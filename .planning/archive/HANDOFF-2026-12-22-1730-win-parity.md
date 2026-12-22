# HANDOFF Orrery: xong đợt win X1 đến X6 (2026-12-22)

Đọc file này là làm tiếp được. Trả lời tiếng Việt, gọi "chủ nhân", xưng "con". File này thay `archive/HANDOFF-2026-12-22-1210-device-agent.md` (chi tiết agent Android, 8 công tắc Settings, lệnh test máy thật vẫn đọc ở đó). Plan: `.planning/PLAN-2026-12-22-win-parity.md`.

## 1. Đang ở đâu

- Branch `master`. `6c455712` đã push. Các commit sau đó CHƯA push, chờ chủ nhân bảo.
- X1 đến X6 xong. Không còn việc nào đang chạy.
- Kiểm tra cuối (22/12): win 2537 pass, 0 fail, 6 ignored, clippy sạch; `core-desk` + `ui-api` + `layer-rules` 1709 pass, 0 fail; script native-arch-check, lint-ui-strings, lint-feedback, index-check sạch. Cả workspace core chạy đủ lần cuối trước X3: 4775 pass.
- mac chưa build lại từ khi xoá cache và từ khi sửa core ở X5, X6.
- Mọi test chạy trên mac. Màn mới CHƯA xem trên app thật, chưa chạy trên Windows.

## 2. Đợt này đã làm

| Gói | Commit | Nội dung |
|---|---|---|
| X1 | `2d33d06a` | Devices: DB / prefs của app, alias, nối Wi-Fi, xoá dữ liệu app |
| X2 | `71e2d250` | History: tìm prompt, timeline, tool chưa dùng, session đã kết thúc, CSV |
| X3 | `267da71b` | Disk: Organize đủ, Agent data strip / move / undo |
| X4 | `c2463a91` | Lịch sử lệnh terminal, chip CLI cũ, phím outline / usages |
| X5 | `bfcad272` | So hai đoạn chữ, so hai worktree, lấy file từ nhánh kia |
| X6 | `a0daac2a` | Run: nhập config có xem trước, kiểm bản build, so hai bản, so hai APK |

- Core đổi hành vi: `ccm:wt-take` từ chối file bị ignore ở đích, và trả `stale` khi file / nhánh đổi lúc hộp hỏi đang mở. `ccm:run-config-import` thêm tham số thứ 2 (`"scan"` hoặc mảng id); bỏ trống thì nhập hết như cũ.
- Test win gộp 1 binary: file mới khai báo trong `apps/win/tests/suite/main.rs`; test khởi động core thật phải là `[[test]]` riêng trong `apps/win/Cargo.toml`.

## 3. Việc tiếp (theo thứ tự)

1. Chờ chủ nhân: push, rồi cho chạy workflow `desktop` trên GitHub với `channel=preview` để có bộ cài Windows thử (G2). Chỉ tạo artifact, không phát hành.
2. Chủ nhân cài trên Windows và đi checklist G3 (Telex, tray, toast + trả lời, mở cùng máy, deep link, hook thật, dữ liệu cũ). Sao lưu `%LOCALAPPDATA%\ccm` và thoát hẳn 4.1.1 trước khi cài.
3. G14 chạy 1 giờ: `node apps/e2e-native/perf/soak.mjs --hours 1` (chủ nhân hạ từ 8 giờ).
4. Trước 5.0.0: khoá ký bản cập nhật (`DECISIONS.md`, 22/12). Chủ nhân tự tạo khoá, đặt mật khẩu, đưa 2 secret; con làm phần còn lại.
5. Build lại mac: `node scripts/mac-core.mjs` (KHÔNG đặt `CARGO_TARGET_DIR`), rồi `swift test` trong `apps/mac`.

Còn hở trong đợt này:
- Phím NO_OP: `wsSplitDown`, `wsBookmark`, `wsAccountNext`, `wsDropTerm` (chưa có tính năng tương ứng).
- Checkpoint so với cây làm việc: `ccm:cp-file-diff` cần thêm tham số ở core.
- Agent data `move` / `strip` chưa có test trọn luồng qua hộp hỏi native.
- `wt-take` chưa có nút hoàn tác; chưa nhận ra file `skip-worktree` / `assume-unchanged`.
- Shell không có integration mà agent là tiến trình cháu thì lịch sử lệnh vẫn chèn được chữ (không tự gửi).
- Đóng sheet lúc đang kiểm build thì core vẫn chạy nốt (không có channel huỷ).
- Phần chưa thử khác (MCP từ session thật, XAPK thật, shutdown Windows, Compose H1 / H2 / H4 / H5, `@ccm/pwa` typecheck): xem mục 3 của handoff cũ trong `archive/`.

## 4. Quyết định và ràng buộc

- Máy chủ nhân yếu bộ nhớ: mỗi lúc 1 subagent, làm thẳng trong repo (không worktree), 1 lệnh cargo, `-j 4`. `target/debug` của một app quá 40 GB thì xoá cuối đợt. Không đụng worktree `mc-b8`, `mc-c2`, `mc-f1`.
- Commit vào `master` khi gói đã kiểm; push chỉ khi chủ nhân bảo. Không trailer.
- Không comment trong code. i18n en + vi, màu token, status = icon + chữ + màu.
- Không chạy app thật, không đụng `~/Library/Application Support/ccm`, không cài / gỡ `dev.ccm.orrery.remote`. jin-tools chỉ đọc.
- Release: 5.0.0 một lần khi xong hết, không phát hành bản Preview trung gian (16/12). Không build Tauri nữa.

## 5. File cần đọc lại

`.planning/PLAN-2026-12-22-win-parity.md`, `.planning/native-ui/GAP-win-native.md`, `.planning/native-ui/DECISIONS.md` (cuối file), `.code_index/_meta.md`.
