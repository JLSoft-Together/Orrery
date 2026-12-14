## v117-X1 report: CLI check cho N1 fork, N9 --name, N10 codex queue, N4 lệch version

Máy: claude 2.1.332 (Claude Code), codex-cli 0.169.0. Chỉ đọc help và rg, không chạy session, không đọc credentials.

### 1. N1 fork
- Claude: CÓ. `--fork-session`: "When resuming, create a new session ID instead of reusing the original (use with --resume or --continue)". Đi kèm `-r, --resume [value]` (session id) và `-c, --continue`. Cờ chính xác: `claude --resume <id> --fork-session`.
- Codex: CÓ, nhưng là subcommand riêng, KHÔNG phải `codex resume --fork`. Cú pháp: `codex fork [SESSION_ID] [PROMPT]`, `--last` fork session gần nhất, không truyền id thì mở picker. `codex resume [SESSION_ID] [PROMPT]` nhận UUID hoặc tên session, có `--last`.
- Hạ tầng Orrery đang truyền resume, chưa có fork:
  - `apps/shell/src/presets.rs:104-125` `agent_command`: claude dùng `claude --resume {r}`, codex dùng `codex{mcp} resume {r}`. Chỗ này là nơi thêm `--fork-session` / `codex fork`.
  - `apps/shell/src/presets.rs:105` lọc `is_session_id`.
  - `apps/shell/src/pty.rs:85-86` validate field `resume` của message spawn, `pty.rs:112` truyền vào `preset_command_with`.
  - `apps/shell/src/links.rs:60, 90-92` deep link `resume` (chỉ cho preset khác shell).
  - Web: `apps/web/src/features/workspace/lib/ptyClient.ts:10` (type `PtyStart.spawn.resume`), `layouts.ts:19` (`specOf` đặt `resume` theo `opts.resume`).
- Đề xuất brief: thêm field `fork?: boolean` xuyên qua `PtyStart.spawn` -> `pty.rs` -> `agent_command`; claude thêm ` --fork-session`, codex đổi `resume` thành `fork`. Không truyền fork khi id không hợp lệ (giữ logic `is_session_id`).

### 2. N9 -n / --name
- Claude: CÓ. `-n, --name <name>`: "Set a display name for this session (shown in the prompt box, /resume picker, and terminal title)". Orrery đã dùng sẵn: `apps/shell/src/presets.rs` (nhánh không resume) tạo ` -n '{n}'` khi `is_pane_name(n)` đúng, qua `opts.name`.
- Codex: không thấy cờ `--name` trong `codex --help`. Tên session chỉ dùng được để resume/fork/queue/archive (`codex resume <name>`, `codex queue --thread <name>`), không đặt tên lúc tạo (chưa kiểm subcommand nào đặt được tên).
- Nơi lưu tên (suy từ code Orrery, chưa xác minh bằng transcript có tên):
  - Transcript record `"type":"custom-title"` field `customTitle`: `apps/core/crates/core-sources/src/prompt_search/scan.rs:50-54` đọc field này. Test ở `apps/core/crates/core-sources/tests/prompt_search.rs:65`.
  - `"type":"ai-title"` field `aiTitle`: `scan.rs:57-61`.
  - `apps/core/crates/core-transcript/src/chat/claude.rs:5` bỏ qua các type `ai-title`, `summary`, nên không hiển thị trong chat.
  - Quét 3 transcript mới nhất: có nhiều `ai-title` (104, 6, 4 dòng), KHÔNG có dòng `custom-title` nào. Chưa xác định `-n` có ghi `custom-title` hay không, vì chưa chạy session để kiểm.
  - `~/.claude/sessions/` có file `*-session.tmp`, chưa rõ có phải nơi lưu tên không (không đọc nội dung).
- Đề xuất brief: tên pane / session đọc từ `custom-title.customTitle` trước, rồi `ai-title.aiTitle`. Trước khi viết code, cần 1 lần chạy thử `claude -n` có tên (cần người dùng cho phép, tốn token) để xác nhận record được ghi.

### 3. N10 codex queue
- CÓ: `codex queue --thread <THREAD> --message <TEXT> [--resume] [--remote <ADDR>] [--remote-auth-token-env <ENV>]`.
  - `--thread`: "Session UUID or exact session name".
  - `--message`: text để xếp hàng.
  - `--resume`: "After queueing, try to resume the thread on the local daemon or selected --remote server. A failed resume produces a warning and the command still succeeds".
- Help không nói rõ hành vi khi session đang mở trong TUI (chưa xác minh, cần thử thật).
- Đề xuất brief: dùng `codex queue --thread <id> --message ...` (không dùng `--resume` nếu session đang mở, chờ xác minh). Kiểm exit code và cảnh báo trên stderr trước khi báo thành công.

### 4. N4 lệch version
- Version thật máy: claude 2.1.332, codex 0.169.0.
- Tài liệu Orrery đang cũ:
  - `CLAUDE.md:3`: Claude Code 2.1.289, Codex 0.162.0.
  - `docs/claude-code-integration.md:3`: "Verified against 2.1.289" (2026-10-07). Dòng 44 có field `version` (ví dụ 2.1.289).
  - `docs/codex-integration.md:1`: Codex 0.162.0 (2026-10-11). Dòng 42 đã có mục kiểm trên 0.162.1, 0.163.0, 0.169.0.
- Orrery có đọc version CLI không: không thấy probe chạy `claude --version` hay `codex --version` trong `apps/core/crates/core-procs` và `core-sources` (rg `version`). `core-procs/src/serve.rs:74` chỉ trả `crate::VERSION` của chính Orrery. Field `version` trong transcript (`"version": "2.1.294"`) chỉ thấy trong test.
- Lệnh có sẵn: `claude update|upgrade` (có, tự chọn theo package manager), `claude doctor` (có, kiểm cài đặt và settings trong thư mục hiện tại), `codex update` (có), `codex doctor` (có, kiểm cài đặt, config, auth, runtime).
- Đề xuất brief: ghi version đo được vào `docs/*-integration.md` khi cập nhật; thêm probe `claude --version` / `codex --version` (chỉ parse dòng đầu, timeout ngắn) để cảnh báo khi lệch so với bản đã verify.
