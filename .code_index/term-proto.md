# term-proto: giao thức PTY + OscScanner dùng chung

Đường vào: `apps/core/crates/term-proto/src/lib.rs` (`PROTO_VERSION`). Crate thuần (chỉ `serde`, `serde_json`), không thread / tokio / fs / net (layer-rules).

## File chính

| File | Vai trò |
|---|---|
| `apps/core/crates/term-proto/src/osc.rs::OscScanner` | scanner OSC theo chunk, `Mark`; prefix nhận: 633, 133, 7, 9;9, 8, 52 |
| `apps/core/crates/term-proto/src/osc_parse.rs::parse_osc` | parse body OSC; `parse_osc7`, `parse_osc9_cwd` khớp `shellCwd.ts`; 633 và 133 khớp `shellMarks.ts` (D chỉ số thuần, E nonce = field 2, `\xNN` thành U+00NN) |
| `apps/core/crates/term-proto/src/control.rs::MainToCore` | hợp đồng NDJSON main <-> core (dời từ core-pty, khớp `ptyControl.ts`) |
| `apps/core/crates/term-proto/src/message.rs::ServerMsg` | text frame host -> client (`gone`, `exit`, `error`, `cwd`, `branch`, `owners`, `cmd`) |

## Bất biến

- `Mark::Cwd` chỉ của OSC 633;P (dùng cho `CommandClock`); OSC 7 / 9;9 là `Mark::WorkingDir` để `core-pty` không đổi hành vi.
- OSC 52 đọc `?` hoặc rỗng bị bỏ; `data` giữ base64 thô, bộ đệm max `CLIPBOARD_OSC_MAX` (1,4 MB); OSC khác max `OSC_MAX` (16 KiB).
- `core-pty::control` chỉ `pub use term_proto::control::*`; fixture `core-pty/tests/fixtures/pty-control.json` vẫn nằm ở core-pty.

## Liên kết

`.planning/native-ui/SPEC-03-terminal.md` mục 2.1, 2.4; `.code_index/core-pty.md`.
