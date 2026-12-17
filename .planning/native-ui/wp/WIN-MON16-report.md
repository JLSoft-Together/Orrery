# WIN-MON16 report: thẻ board hiện branch + lượt gần nhất + Xem diff (MON-016)

Trạng thái: **PARTIAL** (CHƯA COMPILE, CHƯA CHẠY TEST; cấm build 17/12). Cần main gộp patch root bên dưới, không thì `match OrbitEvent` ở `root_ops.rs` không compile.

## Đã đổi
- `apps/win/src/features/orbit/board_turn.rs` (mới, 159 dòng, thuần): `fetch_last_turn(&dyn Channels, cwd, terminal_id)` = `ccm:cp-state [cwd]` rồi `core_vm::agent_tools::turn_review::latest_turn_pair(list, terminal_id)` rồi `ccm:cp-diff {root,id:before,to:after}` rồi `parse_files` + `turn_summary`; `TurnLoader` (cache theo `TurnKey{machine,id,mark}`, mark = `status_since` rồi `last_activity_at`; max 1 inflight; seq; Absent TTL 30s, Failed TTL 15s, cache max 64); `eligible` (local + Idle + cwd); `reveal_of` (Normal / Branch / Turn).
- `.../orbit/board_turn/tests.rs` (mới): 8 test thuần (nhãn mã hoá `t 1/é`, cặp của terminal khác, interleaved -> Absent, off, diff rỗng, lỗi kênh, 1 inflight, seq cũ bị bỏ, TTL, cache bound, reveal, eligible).
- `.../orbit/board_peek.rs` (mới, 94): `card_hover` (pub), `arm_turn` (Timer 150 ms, huỷ khi rời / đổi thẻ / compact), `start_turn` (`background_spawn`, không IO trên UI), `turn_done` (bỏ nếu seq lệch, rồi thử lại cho thẻ đang hover / chọn), `card_reveal`, `is_revealed`, `open_turn_review` (emit event).
- `.../orbit/board_reveal.rs` (mới, 70): dòng 2 của thẻ được thay khi hover / chọn bàn phím: icon branch + tên branch (max 96px), "Lượt gần nhất: N file", `+a` `-b` (diff_add / diff_del, ẩn nếu 0), nút "Xem diff" (cao `Size::KBD`, stop_propagation). Chiều cao thẻ không đổi, không lớp nổi, không cần tuyến hover mới.
- `.../orbit/board.rs`: `on_hover` (bỏ ở board_compact), tính `Reveal`, line2 thường chỉ dựng lại khi `Reveal::Normal`.
- `.../orbit/board_state.rs` (+3 trường), `mod.rs` (+3 mod, export `LastTurn, Reveal, TurnPair`), `view.rs` (+`OrbitEvent::TurnReview {session, root, before, after}`), `board_actions.rs` (`step_selection` gọi `arm_turn` cho phím mũi tên).
- `apps/win/src/features/agent/turn.rs`: `TurnReviewSheet::for_pair(root, before, after)` + trường `pair`; `load` dùng `{root,id:before,to:after}`; pair mode tắt Commit / Push / Undo (chỉ xem). 1 test mới (`#[gpui::test]`).
- `apps/win/src/vm/turn.rs`: `parse_files` chuyển từ agent/turn.rs sang đây (dùng chung, +1 test). `vm/turn.rs` nằm ngoài danh sách phạm vi chữ, nhưng là chỗ pure sẵn có, không đụng ai khác.
- `apps/win/i18n/p4/{en,vi}.json`: `board.turn.one|many|view|viewTip` (Edit nhỏ, đã đọc lại trước khi sửa).
- `apps/win/tests/board_turn_mon16.rs` (mới): 4 test `#[gpui::test]` (hover 100ms chưa gọi, 200ms gọi đúng 1 cp-state + 1 cp-diff với đúng id, hover lại dùng cache; rời trước 150ms huỷ, thẻ working không tải; checkpoint off -> ẩn dòng, không retry ngay; Xem diff emit đúng cặp).

## Tiêu chí (brief)
1. Hiện branch + "Lượt gần nhất: N file +a -b" + nút Xem diff khi hover / focus phím: đạt (code), chưa nhìn.
2. Nút mở đúng diff của lượt: đạt nhờ patch root (sheet pair). Chưa nối nên chưa chạy.
3. Số liệu chỉ từ checkpoint của đúng terminal; không có thì không hiện, không thay working tree: đạt (`latest_turn_pair` theo `Terminal.id`; thiếu thì `Reveal::Branch` hoặc Normal).
4. Chỉ session local idle có cwd: đạt (`eligible`).
5. Hiệu năng: chỉ tải sau giữ 150ms, nền, cache theo (machine,id,mốc), max 1 inflight, seq, huỷ chờ khi rời, không timer lặp, không tải khi board không hiện / compact: đạt (code). Không đổi chiều cao thẻ: đạt.
6. Lỗi / đang tải không nháy, không toast: đạt (đang tải = giữ dòng thường; lỗi = chỉ còn branch).
Chưa đạt: 0 trên giấy; toàn bộ chưa compile / chạy.

## Patch main cần gộp (app/root*.rs, ngoài phạm vi)
`apps/win/src/app/root_ops.rs`, trong `match ev` của `OrbitView` (sau dòng `OrbitEvent::ViewDiff(r) => ...`):
```
OrbitEvent::TurnReview { session, root, before, after } => this.turn_review_pair(session, root.clone(), before.clone(), after.clone(), window, cx),
```
`apps/win/src/app/root_agent.rs`, trong `impl Root` (cạnh `agent_tool`; `TurnReviewSheet`, `SessionRef`, `Window`, `Context` đã import ở file đó):
```
pub fn turn_review_pair(&mut self, r: &SessionRef, root: String, before: String, after: String, window: &mut Window, cx: &mut Context<Self>) {
    if !r.is_local() {
        return;
    }
    self.open_sheet("turn", TurnReviewSheet::for_pair(root, before, after), r.id.clone(), window, cx);
}
```

## Điểm nghi ngờ khi compile
- `board_peek.rs:11`: `self.vm.read(cx).state_for(r)?.terminal(&s.id)?` truyền `cx: &App` (gọi từ `&mut Context<Self>` bằng deref coercion).
- `board_peek.rs:67-72`: `cx.background_spawn(async move { fetch_last_turn(&*hub, ..) })` + `cx.spawn(async move |this, cx| ..)` chép từ `vm::channels::request`; kiểu `Fetch` phải Send (đúng).
- `board_peek.rs:92`: `let Peek::Found(t) = self.ui.turn.peek(..) else { return }` giữ borrow `self.ui.turn` tới khi dựng `ev`, rồi `cx.emit(ev)`.
- `board.rs`: `card.on_hover(cx.listener(move |this, on: &bool, _, cx| ..))` trên `Stateful<Div>` (giống `board_view`); `r5`/`r6` clone.
- `board_reveal.rs`: `kit::truncate(..).flex_none().max_w(px(..))`, `.tooltip(kit::tip(..))`, `th.diff_add / diff_del` (Hsla, thấy ở `kit/code.rs`), `Size::KBD` = 18px cho dòng 2 cao ~24px.
- `board_turn.rs`: `Option::is_none_or` (Rust >= 1.82), `serde_json::from_value::<Checkpoint>` (Checkpoint có `Deserialize` + `flatten extra`, `at: null` OK).
- Test gpui: timer 150ms cần `executor().advance_clock`; fixture `load(.., 6, 2)`: L02 / L05 idle, L00 working, branch "main", cwd `/Users/dev/load/project-N` (cần xác nhận `term()` ghi `git_branch = Some("main")`).
- Thêm biến thể vào `OrbitEvent`: chỉ `root_ops.rs` match (đã rg, tests chỉ subscribe).
Lệnh chạy sau: `cargo test -p orrery-win --lib features::orbit::board_turn vm::turn features::agent::turn` và `cargo test -p orrery-win --test board_turn_mon16 --test board_p45 --test board_p45_r1 --test ui_round10 -j $JIN_MAX_THREADS`.

## Ngoài phạm vi / lưu ý
- Fork / star / VS Code: không làm. Remote machine: không hiện dòng lượt (chỉ branch), vì kênh checkpoint là local.
- Pair mode sheet tắt commit / push / undo (commit sẽ dính cả working tree, undo restore về `before` có thể xoá thay đổi sau đó). Nếu chủ nhân muốn bật, cần xác nhận hành vi.
- `status_since` làm mốc lượt: nếu core không đổi `status_since` giữa 2 lượt idle thì cache theo key cũ; Absent / Failed hết hạn sau 30s / 15s nên không kẹt.
- Điểm yếu giống web: 2 terminal chồng checkpoint cùng repo thì `turn_pair` trả None (ẩn dòng).
- CHƯA NHÌN: bước xem tay: bật board (`ctrl-alt-...` hoặc Quỹ đạo > Board), hover thẻ idle có checkpoint > sau ~150ms dòng 2 đổi thành branch + "Lượt gần nhất" + Xem diff; bấm mở sheet diff đúng cặp; thẻ working chỉ hiện branch; ở card hẹp (180px) nút vẫn thấy, nhãn bị cắt dấu ba chấm.

## Đề xuất index / commit
- `.code_index/win-monitor.md` thêm dòng: `features/orbit/board_turn.rs` (fetch + TurnLoader + reveal_of), `board_peek.rs` (hover 150ms, seq), `board_reveal.rs` (dòng 2 thay thế), `TurnReviewSheet::for_pair`, `vm/turn.rs::parse_files`.
- Commit: `feat(win): show branch and last-turn diff on hovered board cards and open the turn's before/after diff (WIN-MON16)`

## Vòng 1 (sửa theo review, vẫn CHƯA COMPILE / CHƯA CHẠY TEST)
1. MED số lượt cũ: đọc `core-desk/src/preview/checkpoints.rs::list`: trường `at` = `creatordate:unix` x 1000 (ms, độ phân giải giây, có thể null; thiếu cả khoá nếu entry lạ). `fetch_last_turn` thêm `since_ms` (parse `status_since`, fallback `last_activity_at` qua `vm::resume::parse_ms`); chỉ nhận Found khi `at(after) + AFTER_SLACK_MS (2000) >= since`; thiếu `at` hoặc thiếu mốc hoặc cặp cũ thì `Absent` (TTL 30s), không gọi `cp-diff`. Dung sai 2000ms = 1s cắt giây + chênh đồng hồ take / status. Test: cặp đúng, đúng biên, quá biên +1ms, thiếu mốc, `at` null / thiếu, `since_ms`; integration: cặp cũ 10 phút không hiện.
2. `start_turn` kiểm `peek_active()` (board hiện và không compact); `reset_hover()` gọi trong `set_board_mode`, `toggle_board_compact`, `set_compact` (xoá `hover_card`, huỷ timer chờ). Test integration `switching_to_compact...`.
3. `peek` không còn xét hết hạn; chỉ `wants` (lúc arm / begin) xét TTL, nên dòng 2 không nháy khi đang hover. Test `absent_and_failed_stay_hidden...`.
4. Deadline 10s (`FETCH_DEADLINE`, `ui.deadline: Timer`): `TurnLoader::expire(seq)` giải phóng slot, ghi Failed, seq mới thay seq cũ; kết quả tới muộn bị `finish` bỏ (inflight đã khác). Thành công thì huỷ deadline. Test `deadline_expiry...` (unit; không có integration vì FakeChannels không treo được).
5. `TurnReviewSheet` chế độ cặp: `field()` = None (ẩn ô Commit message), foot chỉ còn nút "Giữ / Keep" (đóng), hàng file chỉ còn Diff (không Undo), hint riêng `agent.turn.pairHint` (en + vi, `i18n/p4`). Chế độ thường giữ nguyên.
6. Kiểm fixture `vm/fixture.rs::term` + `fixture_orbit::load`: ĐÚNG: `git_branch = Some("main")`, `cwd = /Users/dev/load/project-{i%8}`, statuses `[working, waiting, idle, working, error, idle]` nên L02 / L05 idle, L00 working. LƯU Ý: fixture KHÔNG set `status_since`, chỉ `last_activity_at = now - (5+37i)s`, nên mốc = `last_activity_at`; test dựng `at` checkpoint từ `Timestamp::now()` (>= mốc) cho khớp.
Điểm nghi ngờ thêm: `board_turn.rs` `Slot`/`expire` match guard có move (`other =>` giữ lại inflight); `checkpoint_at` đọc `Checkpoint.extra["at"]` (serde flatten Map). rustfmt --check sạch, native-arch-check chỉ còn vi phạm cũ.
