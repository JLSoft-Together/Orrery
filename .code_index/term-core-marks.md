# term-core: marks, bookmarks, lịch sử lệnh (WP-03.5)

Model gốc, bất biến chung: `term-core.md`. Port `shellMarks.ts`, `termBookmarks.ts`, `cmdHistory.ts` + phần không UI của `useShellMarks.ts`, `useTermBookmarks.ts`, `useTermShell.ts::onCommandFinished`.

## File chính

| File | Vai trò |
|---|---|
| `apps/core/crates/term-core/src/marks/tracker.rs::CommandTracker` | `prompt_start`, `command_start`, `command_line`, `executed(line, now, typed)`, `finished` (null khi không có C / exit / lệnh trống), max 500, `drop_cmd`, `clear`, `prune(oldest)` (bỏ lệnh có `output` rời scrollback), `near(line, dir, oldest)`, `take_dropped` |
| `apps/core/crates/term-core/src/marks/pane.rs::ShellMarks` | 1 pane: `attach(si, replay, now)` (bật khi có nonce, replay 1500 ms không báo), `feed(model, &[MarkAt], now) -> Vec<FinishedCommand>`, `output_of`, `agent_prompt`, `run_block` / `run_again` (cmd + `\r`), `jump` (`Line` / `Bottom` / `Stay`, `None` = phím về shell), `running_id`, `prune` |
| `apps/core/crates/term-core/src/marks/text.rs::range_text` | text từ dòng tuyệt đối `from` tới `to` (không gồm), cột đầu `from_x`, nối hàng soft-wrap (`rows::wraps`) |
| `apps/core/crates/term-core/src/marks/prompt.rs` | `elapsed_text`, `output_prompt` (max 4000, giữ đuôi, redact từng dòng, chỉ redact phần đuôi cần dùng) |
| `apps/core/crates/term-core/src/marks/redact.rs` | `redact_line` (port `runCrash.ts::redactLine`), `sanitize` (port `agentHandoff.ts::sanitize`), `truncate` theo UTF-16, `is_js_space` / `js_trim` |
| `apps/core/crates/term-core/src/marks/mod.rs` | hằng `COMMANDS_MAX`, `COMMAND_TEXT_MAX`, `LONG_COMMAND_MS`, `OUTPUT_PROMPT_MAX`, `REPLAY_MS`; `escape_value`; `unescape_value` = `term_proto::osc_parse::unescape` |
| `apps/core/crates/term-core/src/bookmarks.rs` | `BookmarkList` (max 50, trùng dòng bị từ chối, tràn thì bỏ dòng trên cùng), `TermBookmarks` (`toggle`, `add_error`, `add_server`, `jump` + `note_jump` bỏ qua bookmark vừa nhảy), `current_line`; `Bookmark.hash` + `FinishedCommand.hash` = `anchor::row_hash` của hàng lúc tạo (0 = chưa biết) |
| `apps/core/crates/term-core/src/anchor.rs` | MAC-B13B: `row_hash(text)` (FNV-1a 64, bỏ trailing space / tab / NUL, không style, không bao giờ 0), `relocate_row(hash, old, first_abs, hashes)` dò ±5 hàng gần nhất (hoà thì abs nhỏ hơn), hash 0 = tin `old`, không thấy = None; façade `pub use`, FFI `term_row_hash` / `term_relocate_row`; `Track` ghi hash khi toggle / error bookmark / lệnh xong |
| `apps/core/crates/term-core/src/history.rs` | `CmdEntry`, `filter_history`, `move_selection`, `pick_mode`, `paste_text`, `clock_text(at, now, offset_min)`, `finish_plan` (bookmark lỗi + mục lịch sử) |

## Bất biến

- Neo là dòng tuyệt đối (`MarkAt.line`). "Marker disposed" của xterm = `line < model.oldest_abs()`: caller gọi `prune` sau mỗi feed; lệnh có anchor đã mất có `line(oldest) == -1` và bị `near` bỏ qua (như xterm đặt `line = -1`).
- `MarkAt.alt` (alt screen lúc đọc mark): mark trong alt screen bị bỏ. `ShellMarks` chỉ chạy khi `attach` có `si`; trusted khi nonce của `E` trùng `si`.
- Text gõ (khi không có `E`) đọc từ `Term` sau khi feed cả khối, không phải đúng lúc gặp OSC.
- Redact dùng `regex` với `(?-u:\b)` (biên từ ASCII như JS không cờ `u`), `(?i-u:...)` cho từ khoá, lớp khoảng trắng JS viết tay; `BASE64` (JS có lookahead) quét tay.
- Lịch sử lưu ở host (`cmdHistAdd` của shell); term-core chỉ có hàm thuần.

## Test

- Golden: `apps/core/crates/term-core/tests/fixtures/golden/marks.json` là spec cố định, TZ UTC (không còn TS để sinh lại); test `apps/core/crates/term-core/tests/golden_marks.rs` (parse 633, escape, elapsed, redact, sanitize, output prompt, tracker 13 kịch bản, bookmark 5, history).
- Model thật: `apps/core/crates/term-core/tests/marks_model.rs` (fixture `zsh-osc633`, `cmd-error-exit2`, nonce, replay, alt, cắt khối 7 byte, cắt scrollback, jump).
- Bench: `cargo test --release -p term-core --test bench_marks -- --ignored --nocapture`.

## Liên kết

`.planning/native-ui/SPEC-03-terminal.md` mục 2.6; `.planning/native-ui/wp/WP-03.5-report.md`; `term-core-features.md`.
