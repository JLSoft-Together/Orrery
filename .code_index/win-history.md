# Win History (gói X2, 2026-12-22)

Mẫu hành vi: `apps/mac/Sources/FeatureDisk/History*.swift`, `PromptSearch*.swift`. Trang: `apps/win/src/features/history/`.

## Đường dữ liệu
- View gửi `CoreCommand::{HistoryGet, TimelineGet, HeatmapGet, ToolStatsGet, PromptSearchStart, PromptSearchCancel}` qua `VmModel::send_history` (`vm/history_feed.rs`), không qua channel `ccm:*`.
- Trả về: `vm/core_feed.rs::history_part` đọc `state.history` (slice HISTORY / PROMPT_SEARCH) -> `HostFeed.history` -> `HostView.history` + `history_rev`.
- `SourceMsg::Host` mang `Box<HostFeed>` (clippy large_enum_variant).
- `tests/arch.rs` bỏ `vm/commands.rs` khỏi phép quét key i18n (tên message `history.get` trùng tiền tố UI).
- Skill / MCP chưa dùng: `ccm:ext-status` [null] + `used30` của tool stats -> core-vm `unused_items` (`unused.rs`). Thiếu 1 trong 2 thì nói rõ, không ước tính.

## File
- `view.rs` khung, xin dữ liệu, deadline 10s (feed, tìm), debounce 400ms. `appeared()` gọi lại mỗi lần mở trang (`app/root_tools.rs::ensure_tool_page`).
- `view_panels.rs` số tổng, heat, tool, unused, recent (danh sách ảo). `view_search.rs` tìm prompt. `view_timeline.rs` timeline hôm nay.
- Thuần: `model.rs` + `feed.rs` (gộp session đã kết thúc, heat / tool stats core, lý do resume), `search.rs` (bỏ kết quả `searchId` cũ, excerpt + đánh dấu), `timeline.rs`, `unused.rs`.
- Recap CSV: `recap.rs` dùng core `recap_csv` (escape + chặn công thức), `export.rs::save_csv` (hộp lưu của OS, ghi nền, BOM); `app/root_agent.rs::sheet_event("recap.csv")`.

## Invariant
- Che secret trong prompt / snippet do core (`core-sources` searcher `mask_secrets`); share mode ẩn thêm title, thư mục, snippet.
- Mở kết quả: session đang chạy -> Open; còn lại Resume (`HistoryEvent::Resume` -> `Root::resume_session`, pane đã chạy đúng lệnh thì focus) hoặc Sao chép id. Không gửi prompt.
- Kết quả tìm prompt luôn resume bằng `claude` (core chỉ quét transcript Claude). Mac hiện suy provider từ model nên hit không có model báo `noProvider`.

## Test
- `tests/history_x2.rs` (suite), `tests/history_x2_core.rs` (binary riêng, core thật), unit trong từng file `features/history/`.
