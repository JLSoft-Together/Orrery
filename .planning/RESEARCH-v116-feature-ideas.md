# RESEARCH v116: 12 ý tưởng tính năng mới (07/12/2026)

Nguồn: Orca (stablyai/orca, `src/renderer/src/components/*`, `src/main/*`), `claude --help` (2.1.332), `codex --help` / `codex exec --help` (0.169.0). Đã loại các ý trùng: RESEARCH-2311 / 2311b / 2311c, v115-feature-ideas 1 và 2 (sức khoẻ, ngủ khi ẩn, relay check, pane nhàn rỗi, tổng kết ngày, tổng quan pane, tab việc đang làm, hover file, bảng trạng thái, lệnh theo project). Orrery đã có sẵn (không đề xuất lại): worktree + dọn sau merge, PR / CI trong Git Log (`core-desk/src/github/`), diff comments, prompt library + prompt search, limit resume, jobs (`claude agents`), `list_servers` / `free_port`, chat view, Run pane. Office tạm dừng, không đề xuất.

Quy ước: "prefill" = chỉ điền chữ vào pane, không submit (không chạm core principle).

## Xếp hạng

| Id | Tên | Người dùng nhận được | Nguồn | Chỗ gắn | Effort | Core principle | Rủi ro |
|---|---|---|---|---|---|---|---|
| N1 | Fork session | Menu "Fork" trên Board / History: thử 2 hướng từ cùng ngữ cảnh | `claude --resume <id> --fork-session`, `codex fork <id>` | `apps/shell/src/presets.rs` + `pty.rs` (cờ resume đã có), `features/workspace` LaunchPicker | S | Không (như resume) | Cờ khác nhau theo version, cần kiểm trên 2 CLI |
| N2 | Gửi log CI hỏng / review PR cho agent | Một nút trong PrPanel: đưa log check đỏ hoặc comment review vào prompt của pane | Orca "Git Integration" (`components/github/`, `pull-request-page/`) | `core-desk/src/github/ci_watch.rs`, `features/git/components/PrPanel.vue`, `diffComments.ts::buildPrompt` | M | Không nếu prefill | Log dài (cắt + `secrets.rs` mask), rate limit gh |
| N3 | Mở việc từ GitHub issue | Chọn issue, ra worktree + pane agent điền sẵn nội dung issue | Orca `task-page/`, `github-item-dialog/`, `github-project/` | `core-desk/src/github/` (thêm `issues.rs`), `wtconfig.rs`, LaunchPicker | M | Không nếu prefill | Phụ thuộc `gh` login, issue body có thể chứa secret / prompt injection (hiện rõ, không tự submit) |
| N4 | Cảnh báo lệch version CLI | Footer báo khi `claude` / `codex` khác bản đã verify, kèm nút `claude update` / `codex update` mở pane shell, và hàng `claude doctor` / `codex doctor` | Orca `agent-cli-update/`, `environment-doctor/`; CLI `doctor`, `update` | `core-desk/src/release_check/`, docs integration (bản verify 2.1.289 / 0.162.0 đã cũ so với máy 2.1.332 / 0.169.0) | S-M | Không | Chạy `doctor` có thể chậm, chỉ chạy khi bấm |
| N5 | Dọn worktree hàng loạt | Quét mọi project, liệt kê worktree đã merge, sạch, lâu không mở session, xoá một lần | Orca `workspace-cleanup/` (scanning, candidate-evidence) | `core-desk/src/preview/worktrees.rs`, `apps/shell/src/worktree.rs`, `features/git/lib/worktreeFlow.ts` | M | Không | Mất data: dry-run + chứng cứ merge + xác nhận native, kiểm junction |
| N6 | Mini board nổi | Cửa sổ nhỏ always-on-top (màn 2) liệt kê pane đang chờ bạn, bấm nhảy tới pane | Orca `dashboard-popout/`, `floating-terminal/` | `apps/shell` (window thứ 2), route nhỏ trong `features/next` | M | Không | Tauri multi-window + hiệu năng (chủ nhân ưu tiên mượt), dùng lại store, không thêm polling |
| N7 | Phím tắt toàn hệ thống | Một phím gọi Orrery lên đúng palette "mở agent ở project gần nhất" | Orca `cmd-j/`, `worktree-jump/` | `apps/shell` global-shortcut, `features/palette/CommandPalette.vue`, `shortcuts/defaults.ts` | S-M | Không | Trùng phím app khác, Windows / macOS khác quyền |
| N8 | Review bằng CLI khác | Nút "Review diff bằng Codex / Claude" mở pane chạy `codex review --uncommitted` hoặc `codex exec review` | `codex review`, `codex exec review`, `claude ultrareview` (cloud, tính credit) | `presets.rs`, Git ChangesPane | S | Người dùng bấm tạo pane, không phải monitor tự gọi: nên ghi 1 dòng vào `core-principle.md` | `ultrareview` tốn credit, chỉ đặt `codex review` mặc định |
| N9 | Đặt tên session `-n` | Pane mở với `--name <tên>` (project + việc), thấy trên Board, History, Telegram, `/resume` | `claude -n/--name` | `presets.rs`, LaunchPicker, `core-monitor` đọc tên | S | Không | Cần xác minh tên có nằm trong transcript / sessions json hay không |
| N10 | Giữ phiên Codex khi hết quota | Hết quota: một nút `codex queue --thread <id> --message ...` xếp tin vào session Codex đang có | `codex queue`, `codex archive` | `core-desk` mcp / `features/agent-tools/LimitResumeChip.vue` | S | Gửi tin vào session: thuộc nhóm exception 3 / 5, cần chủ nhân duyệt | Cờ mới, chưa dùng ở docs |
| N11 | Lịch chạy prompt định kỳ | Đặt "mỗi sáng 8:00 chạy prompt X ở project Y" (review PR, cập nhật deps) | Orca `automations/`; `claude --bg` | Tổng quát hoá `stores/resumeSchedule.ts` + `lib/resumeSchedule.ts`, spawn pane hoặc `claude --bg` | L | **Có**: submit prompt không người ngồi trước máy, cần exception mới trong `core-principle.md` | Tốn token ngầm, quyền: bắt buộc `--permission-mode plan` / budget `--max-budget-usd`, tắt mặc định |
| N12 | Cảnh báo hết hạn đăng nhập | Chip trong v116 Accounts khi `loginExpiresAt` của account còn dưới 24h | `claude auth status --json` (`loginExpiresAt`) | `features/accounts` (v116), `core-desk` | S | Không | Chỉ đọc, ít rủi ro |

## Top 3 nên làm tiếp

1. **N1 Fork session** (S): rẻ nhất, dùng được ngay mỗi ngày, hạ tầng resume đã có, không chạm principle.
2. **N2 Gửi log CI hỏng / review PR cho agent** (M): đóng vòng PR đang có (PrPanel + ci_watch + diffComments), bỏ bước copy log bằng tay khi chạy nhiều agent.
3. **N3 Mở việc từ GitHub issue** (M): đầu vào của cả ngày làm việc, tái dùng worktree + LaunchPicker + `core-desk/github`.

Làm kèm nếu còn chỗ: N4 (nhỏ, vì docs verify đã lệch 2 bản) và N12 (ghép vào v116).

## Ghi chú xác minh

- Đã đọc local: help của `claude`, `claude mcp`, `claude agents`, `codex`, `codex exec`, `codex queue`. Chưa chạy lệnh nào có tác dụng phụ.
- Chưa xác minh N9 (tên `-n` có vào session file không) và N10 (hành vi `codex queue` khi pane Codex đang mở): cần thử trước khi lên plan.
- Orca có thêm nhiều thứ không hợp Orrery (bots Slack / Linear, VM cloud, SSH host, chat native thay terminal): bỏ vì đi ngược "local-only, quan sát" hoặc đã có (chat view v109).
