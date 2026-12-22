# HANDOFF Orrery mac + win + core (2026-12-22 09:30)

Đọc file này là làm tiếp được. Trả lời tiếng Việt, gọi "chủ nhân", xưng "con". File này thay `HANDOFF-2026-12-21-2030-mac.md` (đã chuyển `archive/`). Quyết định đợt này: `.planning/DECISIONS.md` mục 2026-12-21 và 2026-12-22.

## 1. Đang ở đâu

- Branch `master`. Chủ nhân cho push một lần khi xong phần làm được trên mac (22/12). Sau lần push đó: chỉ commit, không push khi chưa được bảo.
- Commit của đợt này: `fbecbad0` mac + core đợt 17, `5c2fe84c` Compose, `b7798ec3` win W1 đến W7, `e59bc1df` win W5 đến W11, `3a393d64` win R1 đến R4, và commit gỡ hẳn DeepSeek.
- Kiểm tra cuối (22/12, cho commit gỡ DeepSeek):
  - mac: full `swift test` 1815 pass, 0 fail, 1 skip.
  - win (chạy trên mac): 2249 pass, 0 fail, 6 ignored; clippy sạch.
  - core: clippy cả workspace sạch, doc test qua, test 215 binary 4596 pass, 1 fail do dung lượng ổ đĩa đổi giữa hai lần đọc (`disk_channels_match_the_host`, chạy riêng 3 lần đều qua).
  - golden 229 module khớp lock; 6 script check sạch.
  - `@ccm/pwa` typecheck chưa chạy được: thiếu target `wasm32-unknown-unknown` (chủ nhân quyết có cài không).

## 2. Phiên này đã làm

- Win dựng được trên mac (`apps/win`, thư mục build riêng, không dùng `--locked`). Chi tiết từng mục: `.planning/native-ui/GAP-win-native.md`.
- Gỡ hẳn DeepSeek (`.planning/PLAN-remove-deepseek.md`). Dữ liệu cũ vẫn đọc được:
  - Core: provider lạ đọc thành `Provider::Unknown`; field cũ bỏ qua ở `core-store/src/legacy.rs`.
  - Mở lại workspace: `core-vm/src/workspace/store/load.rs` chỉ bỏ pane không đọc được, giữ phần còn lại của tab.
  - Mac: `Provider.unknown` không bao giờ được resume, gửi phím hay trả lời từ Inbox.
  - Trang cài đặt cũ `deepseek` mở sang Integrations (win) / Connect (mac).
  - Ngoại lệ 2 trong `docs/core-principle.md` giữ số, ghi là đã rút.

### Đợt win S1 đến S5 (22/12, sau commit gỡ DeepSeek)

- Kiểm tra cuối: win 2389 pass, 0 fail; core cả workspace 4608 pass, 0 fail; clippy cả hai sạch; `ts-gen --check` khớp 624 file; 5 script check sạch. Chưa chạy lại test Swift của mac: `ffi-swift` không đổi, core chỉ đổi phía trong.
- S1: CI nghe `ccm:gh-event`, Telegram giờ yên lặng / tổng kết ngày, share mode che tên ở mọi bề mặt (bảng test `tests/s1_share_table.rs`).
- S2: diff 2 cột có wrap, ghi chú theo từng bên, nút Review with Codex (`.code_index/win-diff.md`).
- S3: lịch sử file + khôi phục, blame, so ảnh. S4: problem bar có nguồn từ Run, autosave (mặc định tắt), chặn mất chữ khi đóng tab / thoát / cập nhật / đổi tên (`.code_index/win-files-edit.md`).
- S5: `release-check`, Shots, Tips. Core khoá `dev-variant` theo serial, mở app thì tự trả lại cài đặt thiết bị còn sót.
- `native_boot` từng fail chập chờn vì hai test giành stdin của process, đã cho chạy lần lượt.
- Chưa ai xem các màn mới bằng mắt trong app thật. Chưa thử tắt máy / logoff trên Windows thật.

## 3. Việc tiếp (theo thứ tự)

1. Win còn thiếu: problem bar chưa đọc `ccm:check-run` và output terminal; Console / Job popover và "Include content" từ desktop cần thêm channel core; Shots chưa tự build + cài; tắt autosave thì tắt máy Windows vẫn mất chữ chưa lưu (cần bản nháp khôi phục).
2. Cần máy Windows hoặc điện thoại: G2, G3, G14 (win); H1, H2, H4, H5 (Compose).
3. Chủ nhân duyệt bằng mắt: baseline trong `apps/mac/Tests/SceneSnapshotTests/baseline/` và ảnh Compose `home_offline_*`.
4. QA tay (chủ nhân): VoiceOver, IME, cursor link, paste ảnh, J / K Git Log, nạp lại MCP với session thật, chip CLI Update / Doctor, gửi ảnh cho agent.

Cache build `apps/core/target/debug` đã xoá 22/12 (chủ nhân đồng ý): ổ đĩa trống từ 21 GB lên 353 GB. Lần build debug core kế tiếp build lại từ đầu.

## 4. Quyết định và ràng buộc

- Không trailer `Co-Authored-By`. Không comment trong code. i18n en + vi, màu token, status = icon + chữ + màu. `AppModel.swift` ≤ 300 dòng.
- Mỗi thao tác ghi ra ngoài chỉ hỏi confirm một lần. Token và mật khẩu do chủ nhân tự nhập.
- Subagent luôn ghi `model`; cấm vòng `while` / `until` + `sleep`, `pgrep -f`, `tail -f`, `npm run qa`.
- Test core đứng ở 0% CPU: xảy ra khi `target/debug/deps` có 1,23 triệu file (binary kẹt ở `_dyld_start` hơn 1 phút). Gặp lại thì đếm file trong `deps`, đặt `CARGO_TARGET_DIR` sang thư mục mới hoặc hỏi chủ nhân để xoá cache.
- `host-core watch_events_reach_only…` hay fail khi máy tải nặng, chạy lại riêng.

## 5. File cần đọc lại

`.planning/native-ui/GAP-win-native.md`, `.planning/DECISIONS.md` (cuối), `.code_index/_meta.md`, `.planning/PLAN-remove-deepseek.md`.
