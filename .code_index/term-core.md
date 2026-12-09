# term-core: model terminal headless (WP-03.3)

Đường vào: `apps/core/crates/term-core/src/lib.rs`. Hiện có model headless; client WS, `PaneHandle`, analysis worker (menu / marks / links / search) là WP 03.2, 03.4 đến 03.7. Deps: `alacritty_terminal` 0.26 (không serde), `memchr`, `serde_json` (dump), `term-proto`.

## File chính

| File | Vai trò |
|---|---|
| `apps/core/crates/term-core/src/model.rs::TermModel` | `feed(bytes) -> Vec<MarkAt>` (utf8 hold-back, prescan, advance, đọc con trỏ), `resize`, `take_events`, `snapshot_text`, `screen_text`, `grid_json`, `line_text(abs)` |
| `apps/core/crates/term-core/src/line_counted.rs::LineCounted` | bọc `Term`, đếm `total_scrolled`; `abs_of(Line)`, `line_of(abs)`, `oldest_abs`, `is_lost` |
| `apps/core/crates/term-core/src/handler.rs` | `impl vte::ansi::Handler for LineCounted` bằng 3 macro: `forward!` (chuyển thẳng), `settled!` (gọi `settle` sau), `resynced!` (gọi `resync` sau) |
| `apps/core/crates/term-core/src/prescan.rs::PreScan` | cắt khối byte ở cuối mỗi OSC (BEL hoặc `ESC \`) dùng `term_proto::osc::OscScanner`, trả `(offset, Mark)` |
| `apps/core/crates/term-core/src/listener.rs` | `Listener` gom `Event` của `Term` thành `ModelEvent` (Title, Bell, Clipboard, PtyWrite); `Platform::Mac` bỏ `PtyWrite` |
| `apps/core/crates/term-core/src/snapshot.rs`, `apps/core/crates/term-core/src/dump.rs` | `row_text`, `snapshot_text(rows)` (tới hàng con trỏ, bỏ hàng trống cuối), `grid_json` (run theo hàng: `c`, `t`, `fg`, `bg`, `f`) |
| `apps/core/crates/term-core/src/utf8.rs::incomplete_tail` | số byte cuối khối là mã UTF-8 chưa đủ |

## Bất biến

- Đếm dòng: `Term` được tạo với history `scrollback + SLACK_LINES (2048)`; sau mỗi thao tác có thể cuộn, `settle` cộng phần tăng của `history_size` vào `total_scrolled` rồi cắt về `scrollback` (`update_history` hai lần, O(1)). Nhờ slack, một thao tác (max `rows` dòng) không bao giờ chạm trần nên không mất đếm. `rows` max 2047.
- Dòng tuyệt đối = `total_scrolled + line` (history âm). Mất khi `< total_scrolled - history_size`. `CSI 3 J`, `ESC c`, đổi alt screen, resize chỉ `resync` (không cộng); reflow khi resize làm lệch neo cũ (SPEC-03 mục 5.3).
- Alt screen không có history nên không đếm; chuyển về main không cộng lại.
- Bug `vte` 0.15.0 `advance_partial_utf8`: mã UTF-8 cắt giữa 2 khối làm mất byte sau mã đó. `TermModel::feed` giữ lại phần đuôi chưa đủ (max 3 byte) sang lần feed kế, `vte` không bao giờ thấy mã dở. Mọi đường feed vào `Term` phải qua `TermModel::feed`.
- Mark `Clipboard` không trả trong `MarkAt` (nguồn duy nhất là `ModelEvent::Clipboard` từ `Term`). Mark nằm đúng dòng: `advance` tới hết OSC rồi mới đọc con trỏ.
- `Processor` DEC 2026 (synchronized update) giữ byte tới 150 ms; chưa có `flush_sync` (việc của 03.2 nếu cần).
- `CursorIcon` của `vte` không public: `set_mouse_cursor_icon` không được chuyển (mặc định no-op).

## Test và đo

- `cargo test --locked -j 4 -p term-core`: unit (`prescan`, `utf8`), `apps/core/crates/term-core/tests/line_counted.rs` (đối chứng `Term` history 1 triệu), `apps/core/crates/term-core/tests/fixtures.rs` (30 fixture + byte-by-byte).
- Fixture tổng hợp do `apps/core/crates/term-core/tests/support/cases_*.rs` sinh (`cargo test -p term-core --test gen_fixtures -- --ignored`); WP-03.8 thay bằng bản ghi thật. Ghi lại expect: `UPDATE_EXPECT=1 cargo test -p term-core --test fixtures`.
- Bench: `cargo test --release -p term-core --test bench -- --ignored --nocapture`.

## links, copy, problems, search

Xem `term-core-features.md`.

## Liên kết

`.planning/native-ui/SPEC-03-terminal.md` mục 2.3, 2.4, 2.7, 2.8; `.code_index/term-proto.md`.
