# Audit UI vùng v116 chạm (07/12/2026, agent sonnet chỉ đọc, chưa chạy app)

Luật cấm "·" và em dash đã có test `apps/web/src/i18n/noDots.test.ts:12`, không thấy vi phạm.

| ID | Vùng | Vấn đề | Đề xuất | Công | Nhóm |
|---|---|---|---|---|---|
| U1 | Header pane | chip lặp class dài (`TermPane.vue:1798-1821`, `LimitResumeChip.vue:84`) | 1 `PaneChip.vue` dùng chung, chip account dựng trên đó | M | chủ nhân quyết |
| U2 | `LimitResumeChip` | popover không focus trap, không đóng khi resize / focus ra ngoài (`:63-110`) | dùng `useDismiss`; nút "Tiếp tục bằng" đặt trong popover này | S | nhỏ an toàn |
| U3 | Footer | `FooterChipId` đóng, mỗi chip viết tay (`footerChips.ts:1-51`) | chip account vào `visible` chỉ khi `auto` vừa đổi account hoặc account gần hết quota, còn lại vào "more" | S | nhỏ an toàn |
| U4 | Thanh quota | trạng thái ok ẩn tới khi hover, `warn` chỉ bằng màu (`NextQuotaBar.vue:96-104`) | luôn hiện track 2px, thêm chữ / icon `warn`, popover có dòng theo account | S | nhỏ an toàn |
| U5 | Thanh quota | tính lại mỗi giây, render lại cả footer (`NextQuotaBar.vue:23`) | đồng hồ theo phút cho nhãn quota / reset, cache forecast theo `resetsAt` | S | nhỏ an toàn |
| U6 | Board card | 2 nhánh Next / legacy; dòng phụ chỉ hiện khi hover (`BoardCard.vue:134-190`) | account là 1 mục chữ + icon trong dòng phụ | S | nhỏ an toàn (bỏ nhánh legacy: chủ nhân quyết) |
| U7 | `LaunchPicker` (496 dòng) | lưới agent không co ở màn hẹp (`:291`), form template viết liền (`:365-395`) | tách `LaunchTemplateForm.vue`; chọn account = 1 hàng gọn dưới agent; lưới `auto-fit minmax(88px,1fr)` | M | chủ nhân quyết |
| U8 | Tab pane | tab đã chật (`WorkspaceView.vue:1903-1990`, `max-w-[260px]`) | account hiện ở tooltip / aria hoặc hậu tố ngắn, chỉ khi > 1 account đang dùng | S | chủ nhân quyết |
| U9 | Cài đặt | trang thiếu trạng thái rỗng / đang tải / lỗi | trang Accounts có đủ 3 trạng thái | M | đang làm trong v116-WP-6 |
| U10 | `TermPane.vue` 1980 dòng, `WorkspaceView.vue` 2441 dòng | quá 400 dòng | v116 chỉ thêm composable `usePaneAccount.ts` + `PaneAccountChip.vue`, tách header để v117 | S | áp luôn cho WP-7 |
| U11 | Menu pane | `moreEntries` 1 danh sách phẳng | "Tiếp tục bằng" là nhóm có vạch ngăn, ✓ account hiện tại | S | nhỏ an toàn |
| U12 | Chip email | email đầy đủ làm vỡ chip ở màn hẹp | chip hiện phần trước `@`, email đầy đủ ở Cài đặt / menu / tooltip; hoặc ẩn chip dưới 1 độ rộng | S | chủ nhân quyết (chạm K4) |
