# PLAN v115 UI (chủ nhân chốt 02/12/2026)

Nguồn: `.planning/proposals/v115-ui-art/proposals.html` (mockup Codex = wireframe), file chốt chủ nhân xuất từ trang.
Đi kèm: bỏ tab Quỹ đạo (giữ Agent Map, Office). "Ngủ khi ẩn": chủ nhân chốt không làm (02/12).

## Đợt

| Đợt | Việc | Vùng code | Phụ thuộc | Trạng thái |
|---|---|---|---|---|
| 0 | Gỡ Quỹ đạo | `features/monitor`, `features/map`, `core/stores/ui.ts` | - | xong (549/550 test, 1 timeout do máy tải); 9 E2E đã đổi sky sang board |
| 1a | U3 Tổng quan pane Ctrl+Tab | `features/workspace`, `features/shortcuts` | - | xong (nâng cấp Ctrl+Tab cũ thay vì thêm phím; 568 test pass) |
| 1b | U4 Icon tray theo trạng thái (4 trạng thái, bỏ "Đang ngủ") | `apps/shell` (tray), asset icon, `features/notify` | - | xong code, chờ cargo test máy khác |
| 2 | U1 Bảng gọn + U2 cây agent từ Bảng | `features/map` (Board*), `features/monitor` | đợt 0 | xong (typecheck sạch, 158/158 test); chưa xem trên app |
| 3 | U5 Minh hoạ màn trống | Board, Workspace, Remote | đợt 2 | xong, có fade (816/819 test, 3 timeout do máy tải, chạy riêng pass) |
| 5 | G2 Thanh bên hiện việc đang làm | `features/next` rail (`rowText.ts`, `RailRowItem.vue`, `LiveRail.vue`) | - | xong (220 test `features/next` pass) |
| 6 | G3 Xem trước file khi rê chuột link terminal | `features/workspace/TermPane`, `features/files` | U3 xong | xong (770 test pass); chặn file bí mật ở web, chưa chặn ở Rust |
| 7 | G5 Lệnh hay dùng theo project | `features/workspace` (terminal), lưu cục bộ | G2, G3 xong | đang làm |

Đợt 2 ý tưởng (`.planning/wireframes/v115-feature-ideas-2.html`, chủ nhân chốt cả 5 ngày 02/12): mục 1 = U3, mục 4 = Bảng sau khi bỏ Quỹ đạo + U1/U2; mục 2, 3, 5 = G2, G3, G5.

- G2: dòng phụ trên tab "Edit relay_wrangler.rs, 0:42" / "⏸ Chờ bạn, 12 phút" / "✓ Xong 3 phút trước"; lấy từ `tool.span`; cắt 40 ký tự; đồng hồ chỉ chạy khi tab hiện; "Xong" mờ dần sau 30 phút; tab hẹp chỉ giữ icon.
- G3: rê chuột (trễ 400 ms) hoặc giữ Ctrl lên link file → khung 8 dòng quanh dòng đích, pill trạng thái git, nút Mở / Xem diff / Copy đường dẫn; dùng lại đường đọc file của pane Files (giới hạn size, chặn file bí mật).
- G5: dải chip lệnh hay gõ trong terminal theo project, bấm chỉ điền, không tự Enter; bỏ lệnh có dấu hiệu bí mật; ghim / ẩn; tắt được trong Cài đặt; không gửi vào pane Claude / Codex.

## Số đã chốt

- U1: chip trạng thái cắt 40 ký tự; thanh context 3 px; cột chờ chỉ viền amber.
- U2: breadcrumb "← Bảng / tên session"; Esc về Bảng, focus lại đúng thẻ.
- U3: tối đa 12 ô, còn lại cuộn; mỗi ô 3 dòng cuối buffer, không chụp ảnh; thả Ctrl / Enter nhảy, Esc huỷ.
- U4: ưu tiên Lỗi > Cần bạn > Đang chạy > Rảnh; tooltip "2 chờ bạn, 3 đang chạy"; 16/20/24/32 px, bản taskbar sáng và tối; đổi icon tối đa 1 lần / giây.
- U5: minh hoạ ≤ 120 px, SVG `currentColor`; nút: Mở Workspace, Terminal mới, Kết nối điện thoại.

## Luật

Không comment code; i18n en + vi; token màu; trạng thái = icon + chữ + màu; animation khi đổi; không vẽ khi màn không hiện; không commit; không chạy cargo trên máy này (chủ nhân test Rust máy khác).
