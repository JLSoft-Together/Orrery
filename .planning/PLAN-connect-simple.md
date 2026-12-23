# PLAN: Kết nối tối giản + Mở trong Orrery trên điện thoại (2026-12-23)

Chủ nhân duyệt 23/12: wireframe `.planning/wireframes/connect-simple.html`. App điện thoại là bản Compose `apps/android`,
build release. Flutter `apps/mobile` chỉ hotfix. Điện thoại mới ghép mặc định Toàn quyền (`full`, giữ như hiện tại).

## Mục tiêu

- Ghép điện thoại: 8 bước còn 3. Telegram: 5 bước còn 3. Hộp xác nhận lúc ghép lần đầu: còn 1.
- Mỗi kết nối 1 nút chính, app tự bật / tự thử / tự chọn mặc định; phần nâng cao gập lại.
- Không lộ jargon (relay, LAN, Noise, route, topic, role) ra UI người dùng.

## Gói

### K1 - core + Windows (`apps/core`, `apps/win`)

0. Sửa "Mở trong Orrery" (thử máy thật 23/12):
   - Session chưa có transcript (chưa gửi prompt nào) thì `claude --resume` báo "No conversation found". Session trống
     thì mở `claude` / `codex` mới trong cùng cwd (không resume), báo rõ trong hộp xác nhận.
   - Hàng rail khi hover: tag "Ngoài Orrery" + nút đẩy mất tên session. Khi hiện nút thì ẩn tag, giữ tên.
1. Settings: trang "Kết nối" (Điện thoại, Telegram, Thiết bị Android, GitHub), mỗi thẻ 1 dòng trạng thái + 1 nút chính.
   Trang Remote cũ gộp vào (phần nâng cao gập lại trong "Quản lý").
2. Sheet "Ghép điện thoại": bấm là tự bật Remote (ngoại lệ 7 đã duyệt), 1 lần xác nhận gộp trong sheet; QR + "Copy link
   ghép"; chọn quyền ngay trong sheet (mặc định Toàn quyền); trạng thái "Dùng ngoài mạng nhà" với nút bật (relay) ngay
   trong sheet; tab "Chưa có app" = QR tải APK qua Wi-Fi.
3. Ghép lại cùng điện thoại (cùng tên thiết bị / id cài đặt) thì tự thu hồi bản cũ.
4. Telegram: sheet 3 bước. Đọc clipboard khi cửa sổ được focus lại, thấy token dạng bot thì hỏi 1 nút "Dùng token của
   @x"; token hợp lệ thì tự bắt đầu ghép đôi; ghép xong tự bật "Nhận lệnh" + tự gửi 1 tin thử. Giờ yên lặng, tổng kết,
   gửi theo project (chọn nhóm từ danh sách, không dán link), mẫu trả lời: "Tuỳ chọn thêm".
5. i18n vi + en: bỏ jargon theo bảng mục 4 wireframe. Lối vào phụ (palette, empty state) dẫn về cùng sheet.

### K2 - Compose (`apps/android`)

1. "Mở trong Orrery": thẻ session ngoài có tag + nút (role chat / full), sheet xác nhận theo plan idle / busy / asking /
   gone, chờ + huỷ, kết quả. Contract: `docs/remote-integration.md` (`session.adopt`), `docs/claude-code-integration.md`
   §11ay. Tham chiếu bản Flutter vừa làm: `apps/mobile/lib/ui/adopt/*`.
2. Ghép: màn trống 1 nút "Quét mã"; camera bị từ chối thì hiện "Mở cài đặt camera" + "Dán link ghép" (bản release);
   chỉ dẫn "Trên máy tính bấm Ghép điện thoại"; lỗi khác mạng nói rõ "Máy tính chưa bật dùng ngoài mạng nhà"; xong ghép
   hỏi 1 lần "Bật thông báo".
3. Từ ngữ theo bảng mục 4 wireframe, en + vi.
4. Build release mượt: baseline profile có sẵn, R8; không build ở gói này (main build).

## Không đổi

Khoá bí mật / token không rời máy; nâng lên Toàn quyền cho máy đã ghép vẫn hỏi lại; "Gửi kèm nội dung" mặc định tắt;
push Firebase ở "Tuỳ chọn thêm".

## Mac

Ghi vào "Báo máy mac" trong PROGRESS: trang Kết nối + sheet ghép + Telegram 3 bước bên SwiftUI.
