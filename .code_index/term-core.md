# term-core: model terminal headless (WP-03.3)

Đường vào: `apps/core/crates/term-core/src/lib.rs`. Hiện có model headless + client PTY WS (WP-03.2); `PaneHandle`, analysis worker (marks / links / search) là WP 03.5 đến 03.7. Deps: `alacritty_terminal` 0.26 (không serde), `memchr`, `serde_json` (dump), `term-proto`, `tokio`, `tokio-tungstenite`, `futures-util`; dev: `core-pty` (Hub thật).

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
- Fixture + `term-record` (WP-03.8), đọc lại: `apps/core/crates/term-core/tests/fixture_readback.rs` (đủ 30 case mục 5.1 theo tên, bin + json thành cặp, có `expect/<case>/`, replay khớp `screen.txt`), ghi thật: `apps/core/crates/term-core/tests/record_hub.rs` (Hub thật, bin chạy như tiến trình con).

## Format fixture (`tests/fixtures/`)

- `bytes/<case>.bin`: byte PTY nguyên văn (git `-text`, không đổi CRLF). `bytes/<case>.json`: `cols`, `rows`, `scrollback`, `preset`, `steps` = `{op:"feed",to:<offset cuối, tăng dần>}` hoặc `{op:"resize",cols,rows}`; step cuối phải tới đúng cuối bin. Bản ghi thật thêm `format:1`, `source` (`pty-spawn` / `pty-view`), `si`, `exit_code`, `at_ms` mỗi step (không giảm). Reader cũ bỏ qua field lạ.
- `expect/<case>/`: `screen.txt`, `grid.json`, `snapshot.txt`, `anchors.json` sinh từ `TermModel` (`UPDATE_EXPECT=1`).
- `apps/core/crates/term-core/src/record.rs`: `Recording` (`push_data`, `push_resize`, `write`, `meta`), `capture(rx, rec, Stop)` (`Exit` / `Idle(d)` / `Total(d)`), `validate(meta, bin_len)`.
- `apps/core/crates/term-core/src/bin/term-record.rs`: `cargo run -p term-core --bin term-record -- --url ws://127.0.0.1:PORT/pty --token T --case NAME (--attach ID [--own] | --spawn PRESET) [--send 'ls\r']... [--until exit|idle:MS|secs:N] [--cols --rows --out DIR]` nối vào hub đang chạy (PTY WS, mặc định `View`), ghi `<out>/<case>.bin` + `.json`. Ghi xong chạy `UPDATE_EXPECT=1 cargo test -p term-core --test fixtures` nếu thêm vào `support/cases_*.rs`, hoặc tự thêm tên vào `REQUIRED` khi là case mới.
- 30 case hiện có đều TỔNG HỢP (`support/cases_*.rs`, byte dựng tay theo mẫu); `fixtures.rs` so bin với generator nên bản ghi thật đặt TÊN MỚI (`rec-<app>-<ý>`): `fixture_readback` tự nhận, `UPDATE_EXPECT=1 cargo test -p term-core --test fixture_readback` ghi `expect/<case>/screen.txt`.

- Bench: `cargo test --release -p term-core --test bench -- --ignored --nocapture`.

## Client PTY WS (WP-03.2)

| File | Vai trò |
|---|---|
| `apps/core/crates/term-core/src/client.rs::PtyClient` | 1 WS mỗi pane: `connect(handle, Endpoint, Launch, cols, rows)` trả `(PtyClient, Receiver<ClientEvent>)`; `input` (cắt 64 KiB, không chặn), `resize`, `claim`, `kill`, `report_cwd`, `detach`; `request` / `kill_by_id` dùng socket ngắn; header `origin: orrery-native://app` |
| `apps/core/crates/term-core/src/flow.rs` | `OutputBudget` (semaphore 4 MiB, permit nằm trong `Chunk`, drop chunk mới nhả), `InputBudget` (2 MiB), `Chunk` |
| `apps/core/crates/term-core/src/reattach.rs::ReattachPolicy` | max 5 lần / 30 s, `RESET_TERMINAL` (`ESC c`) |
| `apps/core/crates/term-core/tests/client_hub.rs` | `Hub` thật trong process qua `core_pty::ws::serve`: `reattach_after_4001`, `close_4000_ends_session`, `gone_session_reports_exit`, claim sau `resized`, `request` / `kill_by_id` |

- Close 4001 và đã có `ready`: `Reattaching{attempt}`, `Data(ESC c)`, attach lại (Own gửi cols / rows hiện tại), server gửi `ready{replay}` + ring. Quá 5 lần / 30 s thì `Disconnected{4001}`.
- Close 4000 / khác / mất mạng: `Disconnected{code}` rồi stream kết thúc, không tự gắn lại. `gone`: phát `Gone` rồi kết thúc.
- Backpressure: `Own` ngừng đọc socket khi consumer giữ > 4 MiB `Chunk` chưa drop (TCP đầy làm `Meter` server giữ `Gate`). `View` không gate (đọc liên tục; server đóng 4001 sau 8 MiB nếu không đọc): consumer phải drain, bỏ khung vẽ chứ không bỏ byte. Consumer phải drop `Chunk` sau khi feed vào model.
- `resized` từ client khác đặt `resized_by_other`; `input` kế tiếp (chỉ `Own`) gửi `claim` trước; `ready` đặt lại cờ.
- Chưa có: `TermHub` / `PaneId` / `TermSink` gộp model + client, `flush_sync` DEC 2026.

## Click menu (WP-03.4)

`menu/`: `screen` (`read_screen`), `parse` (`parse_term_menu`, chỉ `confident`), `question`, `keys` (`plan_menu_keys`, `plan_confirm_keys`), `click` (`plan_click`), `hit` (`row_at`, `is_plain_click`, `MouseGate`), `state` (`MenuState`, `parse_screen`; throttle 100 ms, ẩn 1000 ms). Test: `tests/golden_menu.rs`, `menu_state.rs`.

## links, copy, problems, search

Xem `term-core-features.md`.

## Liên kết

`.planning/native-ui/SPEC-03-terminal.md` mục 2.3, 2.4, 2.7, 2.8; `.code_index/term-proto.md`.
