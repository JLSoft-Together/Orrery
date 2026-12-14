# Chỗ khó dùng trong Orrery (07/12/2026, agent sonnet đọc code, chưa chạy app; file:line là đầu mối cần xác nhận)

Đường dẫn tính từ `apps/web/src`.

| ID | Hành trình | Vấn đề | Đề xuất | Công | Tác động | Cần wireframe |
|---|---|---|---|---|---|---|
| F1 | Trả lời agent đang chờ | Inbox (`features/click-menu/components/InboxPanel.vue`) chỉ liệt kê, vẫn phải vào terminal trả lời; `Ctrl+Alt+Q` chỉ lộ qua tooltip | Mỗi dòng inbox loại menu / permission / question có nút Yes / No / lựa chọn, gửi phím vào pty (nằm trong ngoại lệ v100 click menu) | M | H | có (nâng A5 của RESEARCH-2311b) |
| F2 | Bàn phím | ~45 phím tắt, lệch nhau (`Ctrl+Shift+P` vs `Alt+Shift+P`); `Ctrl+K` tắt trong xterm (`CommandPalette.vue:862`) → đang ở terminal không mở được palette | Phím palette an toàn trong terminal (vd `Ctrl+Shift+K`), hiện ở màn trống + footer | S | H | không |
| F3 | Xem thay đổi rồi commit | Lối vào rải rác: `TurnReview.vue`, `useTurnChanges`, `ChangesPane` (1207 dòng), `CommitBox`, `ExplorerChanges`, checkpoints; không có 1 luồng "Xem turn rồi commit"; `CommitBox` không gợi ý message | Nút "Xem và commit" trên toast xong + dòng inbox xong → mở `TurnReview` có footer commit điền sẵn từ tóm tắt cuối của agent | M | H | có |
| F4 | Tìm session cũ | Bảng session đã xong ở khối thứ 5 của `HistoryView.vue` (~110-150), dưới tìm prompt, timeline, heatmap, thống kê tool | 1 ô tìm ở đầu (prompt + session), bảng ngay dưới; biểu đồ vào tab "Thống kê" thu gọn | S-M | H | nhẹ |
| F5 | Resume | `resumeBlock()` (`HistoryView.vue:~95`) chỉ trả lý do bằng chữ | "Tới pane đang chạy" khi `runningElsewhere`; "Chọn thư mục" khi thiếu folder | S | M | không |
| F6 | Quota | `NextQuotaBar.vue:30-31` watch sâu `byHome` (code mới của v116-WP-11) | Watch nông theo bộ đếm version; kiểm lại sau WP-11 | S | M | không (sửa trong v116) |
| F7 | Quota + chi phí | Quota ở footer, chi phí / token ở `UsageView`; không có "còn bao lâu tới limit" | Popover chip quota: chi phí hôm nay, tốc độ dùng, ETA tới limit, link Usage | M | M | có |
| F8 | Mở session | `LaunchPicker.vue` nhiều khối; "forget" / "delete" chỉ hiện khi hover / phím (`~:315`) | Enter = mở agent + project lần trước; menu "…" luôn thấy cho forget | S | M | không (gần A4, C7) |
| F9 | Nhiều pane | `WorkspaceView.vue` 2446 dòng / 55 watch-computed, `TermPane.vue` 1984 / 80, `CommandPalette.vue` 1093, `ChangesPane.vue` 1207 | Tách theo trách nhiệm (header chip, tab strip trước); đo workspace 12 pane | L | M | không |
| F10 | Cài đặt | Trang bị ẩn theo `hasRun`, `hasDisk`, `hasRemote`... không nói vì sao; `SetupChecklist` chỉ trong trang Chung | Trang không dùng được hiện mờ + 1 dòng lý do; checklist thành chip footer tới khi xong | S-M | M | nhẹ |
| F11 | Lần đầu | `OnboardingTour` nạp sớm ở `App.vue:23`, tự mở | Soát mọi màn "trống + nút hành động" (Run, Devices chưa kiểm) | S | L-M | không |
| F12 | Ẩn sau chuột phải | 21 component dùng `contextmenu` (`RailRow`, `BoardCard`, `TabRenameInput`, `ExplorerTree`...) | Mỗi hành động chuột phải có lệnh palette + nút "…" hiện khi focus bàn phím | M | M | không |
| F13 | Nhiều chữ | History mỗi khối 1 đoạn gợi ý; `UsageInfo`; mô tả dài ở Cài đặt | Bỏ đoạn gợi ý, dùng `InfoHint` (đã có trong `core/components`) | S | M | không |
| F14 | Chip lộn xộn | header / footer nhiều chip | Không đề xuất lại (A2 đã có); chủ nhân đã bỏ `PaneChip` ở K10 | - | - | - |
| F15 | Timer | Phần lớn dùng `useActiveInterval`, poll chỉ khi mở | Không cần đổi | - | - | - |

Việc nhỏ làm ngay được: F2, F4, F5, F13, F6 (sửa watch trong v116).
Cần thiết kế: F1, F3, F7.
