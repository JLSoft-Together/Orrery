# PLAN v120: làm đề xuất 14/12 (21 mục)

Nguồn chốt: `.planning/proposal-1412/chot-2026-12-14.md` (file chủ nhân xuất từ trang `de-xuat-1412.html`). Chi tiết từng mục (flow, file, rủi ro) đọc ở đó, research ở `.planning/proposal-1412/research/`.

Chủ nhân bỏ: F2 (ngân sách), F15 (phiên tạm). Còn 21 mục.

## Yêu cầu chung

- Không comment trong code. Không gọi LLM, không tốn token thêm. Hiệu năng ưu tiên số 1.
- i18n en + vi, màu qua theme token. Không tự build verify app (dist), không tự commit / push.
- F18: ghi ngoại lệ 10 vào `docs/core-principle.md` + `CLAUDE.md` TRƯỚC khi code (chủ nhân chọn F18 ngày 14/12 = duyệt).
- Mỗi gói: code + test + review (Flutter `flutter-reviewer`, TS `typescript-reviewer`, Rust `/code-review`), cập nhật `.code_index`.

## Đợt (mỗi đợt max 4 gói song song)

| Đợt | Gói | Mảng |
|---|---|---|
| 1 | U1 báo lỗi kết nối, F13 nút Dừng, U4 focus + aria, F8 tự cất session đã merge | mobile, mobile, web, web |
| 2 | U5 trang kiểm tra kết nối, U3 chuyển máy nhanh, F9 hộp thư chung, F1 dòng sự kiện | pwa/relay, mobile, mobile, web+core |
| 3 | F5 mở lại sau crash, F6 gắn việc, F14 quyền theo thiết bị, F17 mở link trên web | web, web, shell+pwa, relay+pwa |
| 4 | U2 thanh phím + chế độ đọc, F3 tìm mọi session, F4 pane ngủ, F10 chia sẻ vào session | mobile, core+web, web, mobile |
| 5 | F11 duyệt diff, F12 đi ngủ + bản tin, F16 nhật ký truy cập, F7 so 2 agent | mobile, mobile, shell, web+shell |
| 6 | F18 link xem chỉ-đọc (ghi ngoại lệ trước) | shell+relay+pwa |

Settings / Telegram gọn: khảo sát `research/R-settings.md`, làm wireframe cho chủ nhân duyệt trước, rồi chèn thành đợt riêng.

## Ràng buộc biết sẵn

- F4 khác "Ngủ khi ẩn" (bỏ 02/12): chỉ ngủ khi chủ nhân bấm.
- Đang treo trên master: sửa `awake.rs` / `window.rs` / `guest.rs` (cờ chống throttle WebView2), chờ chủ nhân chạy `npm run qa -- --no-e2e`.

## Settings / Telegram gọn (chủ nhân duyệt hết 14/12, trang `.planning/proposal-1412/settings-gon.html`)

Chi tiết: `.planning/proposal-1412/research/R-settings.md` + popup trong `settings.src.html`.
- Gói ST-A (web, không đụng Telegram): S2 gộp mục trùng (quiet hours, awake, kênh thông báo; bump version key), S3 component "Nâng cao" gập dùng chung Notify + Remote, S4 chữ gợi ý max ~12 từ, phần dài vào InfoHint.
- Gói ST-B (sau khi gói Telegram "chưa sẵn sàng" xong): T2 ghép bằng `t.me/<bot>?start=<mã>` (`message.rs:212`, giữ lệnh `pair` cũ), T1 luồng mới 5 bước (dán token tự kiểm `getMe` + tự lưu + tự bật; nút Mở Telegram để ghép + QR; nút Thêm bot vào group `?startgroup=` (chưa kiểm thật, kiểm khi làm); 1 nút tạo topic cho mọi project), T3 gập 11 tuỳ chọn ít dùng vào Nâng cao, S1 entry tìm kiếm từng tuỳ chọn Telegram, S5 trang Telegram riêng trong Settings. Giữ data-attr `data-telegram-*` cho E2E.

## Đợt 2 đề xuất: 29 mục G1-G29 (chủ nhân chốt hết 15/12)

Nguồn chốt: `.planning/proposal-1412/chot-dot2-2026-12-15.md` (flow, file, rủi ro từng mục). G26 làm cách S (không ngoại lệ).
Ngoại lệ phải ghi vào `docs/core-principle.md` + `CLAUDE.md` TRƯỚC khi code (chủ nhân chọn = duyệt): G14 build release khi chủ nhân bấm, G16 chia sẻ APK qua LAN có token 1 lần, G21 điều khiển máy test từ điện thoại, G25 nút mẫu trả lời do chủ nhân soạn gõ vào pane.

| Đợt | Gói |
|---|---|
| r2a | G1 hàng chờ, G4 cảnh báo context/chi phí, G6 tách session máy, G5 nhịp giờ x ngày |
| r2b | G2 bản tin + G24 bảng Telegram + G26 (cách S) (cùng core-desk telegram, sau ST-B), G7 đồng hồ tài nguyên, G29 lệnh hay chạy |
| r2c | G3 handoff 1 chạm, G8 bảng pipeline, G9 subagent theo thời gian, G10 đụng file xuyên project |
| r2d | G15 kiểm file build, G20 so 2 build, G22 checklist QA, G23 trạng thái review store |
| r2e | ghi ngoại lệ G14/G16/G21/G25, rồi G14 build, G16 gửi APK, G25 mẫu trả lời, G27 lỗi đã gặp |
| r2f | G11 bộ project, G12 trạng thái 2 máy, G18 phiên QA, G19 crash nền, G28 tra lib + từ cấm |
| r2g | G13 bảng Release (gói G14-G16), G17 kịch bản QA, G21 điều khiển máy test |

Đợt 1 còn: F6, U2, F10, F11, F12, F16, F7, F18 + ST-B.
