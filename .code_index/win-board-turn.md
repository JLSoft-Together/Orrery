# win-board-turn: dòng 2 của thẻ board (branch, lượt gần nhất, Xem diff) (`apps/win`, WIN-MON16)

Chưa compile, chưa test (2026-12-17). Thẻ board và rail: `win-monitor.md`. Số liệu lượt: `apps/core/crates/core-vm/src/agent_tools/turn_review.rs::latest_turn_pair`.

| File | Vai trò |
|---|---|
| `apps/win/src/features/orbit/board_turn.rs::fetch_last_turn` | Đọc `ccm:cp-state` rồi `ccm:cp-diff` của đúng terminal; trả Found, Absent hoặc Failed |
| `apps/win/src/features/orbit/board_turn.rs::eligible` | Chỉ session local, Idle, có cwd |
| `apps/win/src/features/orbit/board_turn.rs::TurnLoader` | Cache theo (máy, id, mốc), 1 inflight, seq; Absent TTL 30 s, Failed TTL 15 s, cache tối đa 64 |
| `apps/win/src/features/orbit/board_turn.rs::reveal_of` | Chọn dòng 2: Normal, Branch hoặc Turn |
| `apps/win/src/features/orbit/board_peek.rs::card_hover` | Hover đủ 150 ms (`HOVER_HOLD_MS`) mới tải |
| `apps/win/src/features/orbit/board_peek.rs::start_turn` | Tải nền (`background_spawn`), hạn 10 s (`FETCH_DEADLINE`) |
| `apps/win/src/features/orbit/board_reveal.rs` | Dòng 2 thay thế: icon và tên branch, "Lượt gần nhất: N file", +a -b, nút Xem diff |
| `apps/win/src/features/agent/turn.rs::TurnReviewSheet::for_pair` | Sheet xem cặp before / after: chỉ đóng, không Commit, Push, Undo |
| `apps/win/src/vm/turn.rs::parse_files` | Đọc danh sách file của diff (dùng chung) |
| `apps/win/src/app/root_agent.rs::Root::turn_review_pair` | Mở sheet cặp, chỉ cho session local |

## Bất biến

- Số liệu lượt chỉ lấy từ checkpoint khớp mốc lượt: `latest_turn_pair` theo `terminal_id`, và `at` + `AFTER_SLACK_MS` 2000 ms không nhỏ hơn mốc (`status_since`, fallback `last_activity_at`). Không khớp thì ẩn dòng.
- Không lấy số từ working tree thay checkpoint.
- Không tải khi board ẩn hoặc đang compact. Không timer lặp. Không đổi chiều cao thẻ.
- Hai terminal cùng repo chồng checkpoint: `latest_turn_pair` trả None, ẩn dòng.
- Máy từ xa: chỉ hiện branch, không có dòng lượt.
