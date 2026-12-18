# ORCA-FIX12B: report

Trạng thái: DONE cho 4 mục có sửa (#2, #3, #4 và #1 không cần sửa), #5 đã xong ở FIX10B. Test xanh. Clippy: file của gói sạch, crate đỏ ở `ui/kit/editor_scrollbar.rs:44` (FIX12C, `mistyped_literal_suffixes`).

## Đã đổi (`apps/win/`)
| # | Mục | Kết quả | Nguồn Orca | File |
|---|---|---|---|---|
| 1 | Header phủ terminal | Không sửa. Orca đặt header `position:absolute` nhưng dành chỗ: `.xterm-container` có `margin-top = header 24 + max(padding 4, 1)`, nên terminal luôn bắt đầu dưới header và số hàng / cột không đổi khi header hiện / ẩn. Orrery xếp header trên, terminal dưới, cùng toạ độ; header luôn có mặt nên PTY không bị đổi cỡ. Chỉ thêm test khoá bounds. | `terminal.css:355-381` (overlay), `terminal.css:751-764` (chỗ dành sẵn) | `tests/ws_fix12b.rs` |
| 2 | Vạch ngăn tab | Ẩn khi rê tab bên trái hoặc bên phải vạch, và khi một trong hai là tab chọn. Trạng thái `hover.tab` (on_hover của từng tab) vì GPUI `group_hover` chỉ thấy group của tổ tiên, không thấy tab hàng xóm. | `main.css:2160-2190` (`:not([data-active-tab-dock], :hover)` ở cả tab trái và tab phải kế bên) | `features/workspace/hover.rs` (mới, `divider_visible`, `tab_hover`), `render.rs::render_strip`, `view.rs`, `ui/kit/tab.rs` (selector `<id>.divider`) |
| 3 | Đường chia pane | Highlight (dải 10 + vạch 2) hiện sau 200ms rê chuột đứng yên, huỷ khi rời; giữ chuột kéo thì hiện ngay (group_active). Timer riêng `hover.seam_timer`, token có sẵn `Panes::SPLIT_DELAY`. Chỉ áp cho seam giữa nhóm workspace, handle sidebar phải giữ hover tức thì (Orca: `.panel-drag-handle` không có delay). Không làm chuyển màu 120ms (GPUI không có transition). | `main.css:307` (`--divider-hover-delay: 200ms`), `main.css:2591-2601` (delay chỉ cho `.is-gutter:hover`, kéo thì `transition: none`), `terminal.css:92-102` | `features/workspace/hover.rs::seam_hover`, `render.rs::seam`, `ui/kit/drag.rs::seam_hit_delayed` (mới, `seam_hit` giữ nguyên), `ui/kit/mod.rs` (export 1 tên) |
| 4 | Lề chat 16 | Lề ngang cột chat và dock composer = 16 khi viewport >= 640, 12 dưới 640. Orca dùng media query theo viewport (cửa sổ), không theo bề rộng pane, nên Orrery đo `window.viewport_size().width`. | `native-chat-appearance.css:121-123` (gutter 12), `:169-173` (`@media (width >= 40rem)` gutter 16) | `features/workspace/chat.rs::chat_margin`, `render.rs::pane_body` (selector mới `chat-turns`) |
| 5 | Quỹ Đạo Board 1280 | Đã sửa ở FIX10B (toolbar 3 hàng `flex_wrap`, chip 1 hàng). Chạy lại `fix10b_forms` 6/6 đạt, không đổi code. | | |

Token dùng lại: `Chat::MARGIN_WIDE`, `Chat::WIDE_FROM`, `Panes::SPLIT_DELAY` (đã có, trước đó chưa ai dùng).

## Test (số thật)
| Lượt | Kết quả |
|---|---|
| `ws_fix12b` (mới, `--test`) | 5/5 đạt: header giữ chỗ ở cả 2 chế độ (body.top == head.bottom, body cao bằng nhau terminal / chat), divider ẩn khi rê tab phải / tab trái và hiện lại khi rời, seam không hiện ở 150ms và hiện sau 210ms rồi tắt khi rời, rê ngang qua seam 100ms thì timer không bắn, lề chat 16 ở 700 / 640 và 12 ở 639 / 520 (cột chat lấp kín pane, đo cả `chat-turns` và `chat-composer`) |
| `--lib workspace` | 46 đạt (gồm 2 unit `hover::tests`) |
| `ws_orca5` 4, `ws_head_titlebar` 5, `fix10b_forms` 6, `kit_orca` 10, `kit_orca_layers` 7 | đạt hết |
| `arch` | 3 đạt, 2 đỏ, cả hai ở file của agent khác: `features/files/marks.rs:94` dùng `rgb(` (FIX12C), khoá i18n `changes.compact` chưa có trong `render.rs` của changes (FIX12A) |
| clippy `--all-targets -D warnings` | đỏ đúng 1 lỗi ở `src/ui/kit/editor_scrollbar.rs:44` (FIX12C), chạy 2 lần cách nhau vài phút vẫn còn; không có cảnh báo nào chỉ vào file của gói nhưng lỗi này chặn compile nên CHƯA xác nhận sạch hoàn toàn, chạy lại sau khi FIX12C sửa |

Bỏ dòng sửa thì đỏ (suy ra từ cách viết test, không đổi tạm file): bỏ `hover.tab` thì divider vẫn hiện khi rê tab phải; để `group_hover` thì `ws.seam.0.hot` không bao giờ xuất hiện (và tức thì, không đợi); `chat_margin` luôn 12 thì lỗi ở 700 / 640.

## Ảnh
`.jin/shots-fix12b/` (win-chat, win-workspace-single, orbit-board; neutral-dark, neutral-light, vi, 1280). Đã xem: win-workspace-single dark (tab, header 24 dưới strip, terminal ngay dưới header), win-chat light (cột 736 căn giữa, composer cùng cột), orbit-board dark (toolbar 3 hàng, không tràn, không chữ cắt). Chưa xem: 3 ảnh của theme còn lại. Hover (vạch ngăn, seam 200ms) không chụp được bằng scene tĩnh, kiểm bằng test bounds. Chụp cần `--ignored` và `ORRERY_SCENES_ONLY` dạng tên đầy đủ `<scene>--<theme>--<locale>--<width>`.

## Còn lại / lệch
- Chat: Orca đặt lề theo viewport, nên một pane chat hẹp trong cửa sổ rộng vẫn có lề 16. Giữ đúng Orca.
- Seam: không có chuyển màu 120ms khi hiện (GPUI không có transition); highlight hiện đột ngột sau 200ms.
- `hover.tab` bị xoá ở `after_change`; nếu layout đổi dưới con trỏ thì vạch ngăn hiện lại tới khi con trỏ đi sang tab khác.
- `app/**` và `apps/shell`, `apps/web` không chạm.

## Ngoài phạm vi (đã chạm, bắt buộc)
- `ui/kit/drag.rs` (thêm `seam_hit_delayed`, giữ `seam_hit`) và `ui/kit/mod.rs` (1 tên export): cần để workspace dùng seam có delay mà không đổi handle sidebar phải của FIX12A.
- `features/workspace/mod.rs` (khai báo `mod hover`), `view.rs` (field `hover`).

## Đề xuất `.code_index` (`win-workspace.md`)
`hover.rs` (`Hover`, `divider_visible`, `tab_hover`, `seam_hover`, timer 200ms `Panes::SPLIT_DELAY`), `drag.rs::seam_hit_delayed`, `chat.rs::chat_margin` (viewport >= 640 thì 16); selector `ws.seam.{g}.hot`, `<tab-id>.divider`, `chat-turns`; test `ws_fix12b.rs`.

## Commit message đề xuất
feat(win): Orca hover rules for workspace, hide tab divider beside a hovered tab, 200ms seam highlight delay and 16px chat gutter from 640px

## File đã sửa
- `apps/win/src/features/workspace/hover.rs` (mới)
- `apps/win/src/features/workspace/mod.rs`
- `apps/win/src/features/workspace/view.rs`
- `apps/win/src/features/workspace/render.rs`
- `apps/win/src/features/workspace/chat.rs`
- `apps/win/src/ui/kit/tab.rs`
- `apps/win/src/ui/kit/drag.rs`
- `apps/win/src/ui/kit/mod.rs`
- `apps/win/tests/ws_fix12b.rs` (mới)
- `.planning/native-ui/wp/ORCA-FIX12B-report.md`
