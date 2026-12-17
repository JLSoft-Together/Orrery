# WIN-MON16: thẻ board hiện diff lượt gần nhất (MON-016)

- Mục tiêu: hover hoặc focus bàn phím vào thẻ board Windows thì hiện thêm: branch, "Lượt gần nhất: N file +a -b", nút Xem diff (chỉ khi có thay đổi) mở đúng diff của lượt đó.
- Spec: SPEC-08a dòng 120 (MON-016). Nguồn web: `apps/web/src/features/map/composables/useBoardLastTurn.ts:9-63`, `features/map/components/BoardCard.vue:72-81, 198-216`, `features/workspace/lib/paneV93.ts:78`. Index: `.code_index/win-monitor.md`, `win-agent.md`, `core-vm-derive.md`. Report trước: `WIN-P4.5-report.md`.
- Có sẵn: win `features/agent/turn.rs::TurnReviewSheet` (kênh `ccm:cp-state` rồi `ccm:cp-diff`, `parse_files`), `features/orbit/{board,board_state,board_actions,board_menu}.rs`; core `core-desk/src/preview/checkpoints.rs`; core-vm `derive::board` (`turn_summary` nếu đã có). Tìm trước, gọi lại, không viết bản thứ 2. Mở diff dùng đường `agent_tool(TurnReview)` sẵn có.
- Luật nguồn số liệu: CHỈ lấy từ checkpoint của đúng terminal (cặp trước / sau của lượt, như `turnPair` + `parseCpLabel` ở web). Không có checkpoint thì không hiện dòng này, không thay bằng diff working tree, không bịa số. Chỉ áp cho session local `idle` có `cwd` (như web).
- Hiệu năng (ưu tiên 1): chỉ tải khi hover / focus được giữ khoảng 150 ms, chạy nền, cache theo (machine, id, mốc lượt), kết quả cũ bị bỏ khi thẻ đổi (seq), max 1 yêu cầu đang chạy cho board; không tải khi board không hiện; rời thẻ thì huỷ chờ. Không timer lặp. Thẻ không đổi chiều cao khi hover nếu làm nhảy board: dùng chỗ sẵn có hoặc lớp nổi.
- Lỗi / đang tải: không nháy; lỗi thì chỉ ẩn dòng, không toast.
- Fork / star / mở VS Code: ngoài phạm vi.
- Phạm vi: `apps/win/src/features/orbit/*`, `apps/win/src/features/agent/turn.rs` (chỉ tách hàm dùng chung), core-vm `derive/board*` nếu thiếu hàm thuần, i18n key `board.*`, test `apps/win/tests/`. Cần nối ở `app/root*.rs` thì ghi patch chính xác vào report, main gộp.
- Nhìn thấy được: có, nhưng đang cấm build: ghi CHƯA NHÌN + bước xem tay.

## Nhật ký
- 2026-12-17: tìm sẵn có: core-vm `agent_tools::turn_review::{latest_turn_pair, cp_label}`, `derive::orbit::turn_summary` (Value), win `vm::turn::turn_summary`; kênh `ccm:cp-state` / `ccm:cp-diff {root,id,to}`. Nhãn checkpoint dùng `Terminal.id` = `OrbitSession.id`.
- 2026-12-17: viết `orbit/board_turn.rs` (fetch + TurnLoader + reveal_of, thuần) + tests, `board_peek.rs` (hover 150ms, seq, event), `board_reveal.rs` (dòng 2 thay thế), `board.rs` nối, `agent/turn.rs::for_pair`, `vm/turn.rs::parse_files`, i18n `board.turn.*`, `tests/board_turn_mon16.rs`.
- 2026-12-17: CHƯA COMPILE; rustfmt --check parse OK; native-arch-check chỉ còn vi phạm cũ ui-base generated.rs. Viết report.
