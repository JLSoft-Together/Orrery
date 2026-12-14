# PLAN v116 Accounts: nhiều account Claude / Codex, dùng chung toàn bộ data (07/12/2026)

Nguồn ý tưởng: cơ chế của Orca (`C:\Users\dauph\orca-account-switch.md`), đổi lại theo hướng chủ nhân chốt.
Wireframe: `.planning/wireframes/v116-accounts.html`. Vị trí code lấy từ 2 lượt quét 07/12 (file:line có thể lệch vài dòng khi code đổi).

## 0. Chủ nhân đã chốt (07/12)

| # | Chốt |
|---|---|
| K1 | A và B dùng chung **toàn bộ** data; chỉ riêng đăng nhập + key định danh account |
| K2 | Thiết kế gọn: account định danh bằng email, không bước đặt tên, không wizard |
| K3 | Đăng nhập xong là dùng được ngay, kế thừa toàn bộ |
| K4 | Hiện email đầy đủ, không che (desktop) |
| K5 | Làm C1 (hết quota 1 click chuyển), C2 (phím tắt + palette), C3 ("Tự chọn"); C4 (tự gửi) để sau |
| K6 | Đổi account bằng `CLAUDE_CONFIG_DIR` / `CODEX_HOME` theo từng pane |
| K7 | Chip account: **email đầy đủ mọi nơi** (tab, header pane, footer, Board); màn hẹp thì ẩn chip, không cắt email |
| K8 | Tab pane: **luôn hiện** account (kể cả khi chỉ 1 account) |
| K10 | Chốt wireframe `v116-ui-extras` (07/12 20:47, `.planning/wireframes/v116-ui-extras-chot.md`): **bỏ** account trên tab pane (K8 huỷ), **bỏ** `PaneChip` + chip account trên header (U1 huỷ), **bỏ** đổi Board card (U6 + bỏ legacy huỷ). **Duyệt**: menu "Tiếp tục bằng" (U11), popover hết quota (U2 + C1), `LaunchPicker` (U7), thanh quota (U4, U5), chip footer (U3) |
| K9 | Làm thêm trong v116 (audit `.planning/RESEARCH-v116-ui-audit.md`): U2, U3, U4, U5, U6, U11 + U1 `PaneChip` dùng chung + U7 tách `LaunchPicker` + bỏ nhánh UI legacy của Board card |

## 1. Đã xác minh trên máy (07/12)

- Claude Code **2.1.332**: `claude auth login [--claudeai|--console|--sso] [--email <email>]`, `claude auth logout`, `claude auth status --json` trả `loggedIn`, `email`, `subscriptionType`, `loginExpiresAt`, `configDirectory`, `orgName`, `authMethod`. Dùng lệnh này để lấy email + trạng thái, chạy được cả Mac (Keychain) lẫn Windows, Orrery không phải đọc file đăng nhập.
- Codex CLI **0.169.0**: `codex login`, `codex login status` (chỉ in chữ "Logged in using ChatGPT", không có email). Email lấy từ `id_token` trong `<home>/auth.json` (giải base64 phần payload, chỉ trong Rust).
- `.claude.json` nằm ở `$CLAUDE_CONFIG_DIR/.claude.json` khi có biến, ngược lại `~/.claude.json` (`core-desk/src/claude/mod.rs:45-50`). File thật trên máy có **key trùng khác hoa thường** (`F:/work/...` và `f:/work/...` trong `projects`): parser đồng bộ phải giữ nguyên, không được tự gộp.
- `~/.codex` có nhiều file sqlite dùng WAL (`state_5.sqlite`, `thread_history_1.sqlite`, `memories_1.sqlite`, `goals_1.sqlite`, `queue_1.sqlite`, `logs_2.sqlite`) + thư mục `sqlite/`. **Không hardlink được** (file `-wal` / `-shm` đi theo đường dẫn, 2 home sẽ có 2 WAL khác nhau cho 1 db = hỏng db). Xem câu hỏi Q2.
- Hàm tạo junction đã có: `apps/shell/src/disk_move_tree.rs:107` `junction(target, link)`. Chuyển xuống `core-desk` để dùng chung, không viết bản 2.

## 2. Hiện trạng code liên quan

| Vùng | Hiện trạng | File |
|---|---|---|
| Spawn pane | web gửi `spawn {preset, cwd, resume, open, session, integrate, shim, launch}`, **không có env / account** | `packages/shared/src/pty.ts:20`, `features/workspace/lib/ptyClient.ts:10,100`, `TermPane.vue:1284` `spawnStart()` |
| Dựng lệnh + env | `resolve()` gọi `preset_command_with`, rồi `child_env` + `spec.env` + `ORRERY_*` | `apps/shell/src/pty.rs:75-139` (env 113-130), `presets.rs:104-131,143-183,185-197` |
| `CLAUDE_CONFIG_DIR` | không bị xoá, pane kế thừa env của process Orrery; chưa có giá trị riêng từng pane | `presets.rs:185` |
| Shim terminal | `claude.cmd` / `codex.cmd` (Win), `claude` / `codex` (POSIX) trong `<mcp_config dir>/shell-shim`, chỉ cho preset `shell` | `apps/shell/src/shim.rs:5,104-132,174-183` |
| Monitor | 1 root: `claude_root` (`sessions/`, `projects/`), 1 `codex_home` | `core-serve/src/config.rs:82-90`, `core-monitor/src/monitor/mod.rs:140` |
| Gắn session vào pane | `<root>/sessions/<pid>.json` + pid sống, pane tìm theo session id | `monitor/reconcile.rs:63-90,321` |
| Hooks / status line | ghi `claude_root/settings.json` (ghi file tạm rồi đổi tên) | `core-desk/src/claude/mod.rs:34-43`, `bridge/mod.rs:66-71` |
| Mẫu status line | `data_dir/statusline/<sessionId>.json`, không có config dir | `core-bridge/src/statusline.rs:41-75` |
| Limit history | `data_dir/limit-history.json`, key chỉ theo cửa sổ `fiveHour` / `sevenDay`, cả máy | `core-store/src/persist/forecast.rs:20-45,165`, `monitor/deps.rs:86` |
| limitHit | `limit_hit_of` từ dòng `usage_limit_reached` | `core-transcript/src/extract.rs:83-91`, `state.rs:72-85`, type `packages/shared/src/types.ts:64-80` |
| Chip chờ reset | `LimitResumeChip.vue`, store `resumeSchedule.ts` (`insertInto`, không Enter) | `features/agent-tools/...` |
| Restart giữ session | `restart(keepSession)`: kill, reset terminal, `workspace.update`, `spawn()` cùng pane | `TermPane.vue:1246-1269`, `workspace.ts:824` `requestRestart` |
| Pane | type `Pane` (`agentSessionId`, `resume`, `launch`...), tạo ở `addPane` | `workspace.ts:95-134,681-683` |
| Limit UI | `extras.ts` giữ 1 `limits` Claude + 1 `codexLimits` | `core/stores/extras.ts:8-9`, `features/usage/PlanLimits.vue` |
| Settings | trang trong `SETTINGS_PAGES`, dòng trong `rawEntries`, lưu `ccm.*` localStorage | `core/lib/uiTypes.ts:13`, `features/settings/components/index.ts:110-217`, `SettingsMenu.vue:392` |
| Phím tắt | `COMMANDS` tự rebind được; `Ctrl+Alt+A` còn trống | `features/shortcuts/bindings.ts:11-37`, `defaults.ts`, `WorkspaceView.vue:1123-1210` |
| Footer | chip theo `planFooterChips` | `WorkspaceFooter.vue:224-260`, `lib/footerChips.ts` |
| Board | card theo terminal, tìm pane bằng `paneByTerminal` | `features/map/components/BoardCard.vue:127-200`, `workspace.ts:616` |
| Phone | `RemotePane` không có account | `packages/shared/src/remote.ts:36-57`, `features/remote/lib/remoteSummary.ts:49-75` |

## 3. Mô hình dữ liệu

`<data dir>/accounts/accounts.json` (data dir: `%LOCALAPPDATA%\ccm`, Mac `~/Library/Application Support/ccm`):

```json
{
  "version": 1,
  "claude": { "pick": "auto", "lastPicked": "a1b2", "list": [ { "id": "a1b2", "email": "x@y.z", "addedAt": 0, "plan": "max" } ] },
  "codex":  { "pick": "system", "lastPicked": "system", "list": [] }
}
```

- `id`: 8 ký tự ngẫu nhiên; home = `<data dir>/accounts/claude/<id>/home`.
- `system` là account ảo "máy này" = `CLAUDE_CONFIG_DIR` của process Orrery nếu có, ngược lại `~/.claude`. Email đọc bằng `claude auth status --json` không đặt biến.
- `pick`: `auto` | `system` | `<id>`. Pane lưu account **đã giải** (id thật), không lưu `auto`.
- File trỏ cho shim: `<data dir>/accounts/claude.active` chứa 1 dòng đường dẫn home (rỗng = system). Rust ghi lại mỗi khi `pick` đổi, hoặc khi `auto` chọn ra account khác.
- Email chỉ đọc lại khi thêm / đăng nhập lại / mở trang Accounts (không gọi CLI mỗi lần mở pane).

## 4. Dựng home (provisioning)

Ký hiệu: `D` = home gốc (`~/.claude`), `H` = home account.

### 4.1 Claude: riêng / chung

| Cách | Mục |
|---|---|
| **Riêng** (file thật trong `H`) | `.credentials.json`, `.claude.json`, mọi mục bắt đầu bằng `.` (`.last-*`, cờ hook...), `statsig/`, `cache/`, `daemon/`, `daemon.lock`, `daemon.status.json`, `channels/`, `ide/`, `debug/`, `telemetry/`, `backups/`, `policy-limits.json*`, `remote-settings.json*`, `mcp-needs-auth-cache.json`, `mcp-health-cache.json`, `paste-cache/` |
| **Chung, junction** | mọi thư mục khác của `D`: `projects/`, `sessions/`, `session-env/`, `todos/`, `plans/`, `tasks/`, `jobs/`, `file-history/`, `shell-snapshots/`, `skills/`, `agents/`, `commands/`, `plugins/`, `hooks/`, `memory/`, `state/`, `jin/`, `jin-library/`... (thư mục mới xuất hiện sau này cũng tự junction) |
| **Chung, hardlink** | file chỉ ghi nối thêm: `history.jsonl` |
| **Chung, import** | `CLAUDE.md` trong `H` = 1 dòng `@<D>/CLAUDE.md` (đường dẫn tuyệt đối); file `.md` khác ở gốc `D` (`RTK.md`, `GLOSSARY.md`): hardlink |
| **Chung, đồng bộ** | `settings.json`, `settings.local.json`, `keybindings.json`, `.claude.json` (xem 4.3) |
| **Bỏ qua** | `*.bak*`, `*.ccm-backup`, `*.orrery-bak`, `*.tmp*` |

Đã xác minh (v116-WP-1, `.planning/wp/v116-WP-1-findings.md`): riêng thêm `chrome/`, `cache/`, `remote-settings.json*`, `policy-limits.json*` (theo org, có chữ ký), `daemon/` + `daemon.lock` (khoá theo config dir, bắt buộc riêng), `channels/` (có `.env` bot). Chung: `session-env/`, `jobs/`, `state/`. File lạ ở gốc `D` = riêng; thư mục lạ = junction.

Login: `claude auth login --claudeai` chạy không TTY được, tự mở trình duyệt + nhận callback localhost, không cần dán code; lỗi "Couldn't start the local listener" thì fallback pane có TTY. `claude auth status --json` chưa login thì **exit 1 nhưng vẫn in JSON** (`loggedIn:false`), ~0.3s, và tự tạo `.claude.json` + `backups/` trong home.

### 4.2 Codex

| Cách | Mục |
|---|---|
| Riêng | `auth.json`, `auth.json.lock`, `auth.lock`, mọi mục `.`, `cap_sid`, `installation_id`, `.sandbox*`, `app-server-*`, `*-locks/`, `log/`, `logs_*.sqlite*`, `models_cache.json`, `version.json`, `tmp/`, `.tmp/` |
| Chung, junction | `sessions/`, `archived_sessions/`, `skills/`, `agents/`, `plugins/`, `rules/`, `memories/`, `prompts/`, `themes/`, `attachments/`, `generated_images/`, `automations/`... |
| Chung, hardlink | `history.jsonl`, `session_index.jsonl`, `AGENTS.md`, `RTK.md` |
| Chung, đồng bộ | `config.toml`, `hooks.json` |
| Riêng thêm (v116-WP-1) | `.codex-global-state.*`, `.codex-provisioning-*.guard`, `chrome-native-hosts-v2.json`, `secrets/`, `sandbox.*.log`, `process_manager/`, `node_repl/`, `browser/`, `computer-use/`, `tui-thread-reference-capabilities/`, `rollout-migrations/`, `ambient-suggestions/`, `packages/`, `vendor_imports/`, `visualizations/`, `pets/`, `code-review-plugin/`, `cache/` |
| Riêng (Q2 chốt a) | `state_5.sqlite`, `thread_history_1.sqlite`, `memories_1.sqlite`, `goals_1.sqlite`, `queue_1.sqlite` (+ `-wal`, `-shm`), `sqlite/`: mỗi account 1 bản, không link. Đã xác minh: home mới tự dựng sqlite và backfill từ `sessions/` chung (1266 rollout chưa xong sau 45s); `codex exec resume <id>` tìm thấy thread, id giữ nguyên. Khi thêm account Codex: chạy nền 1 lệnh nhẹ để backfill sớm, trang Accounts ghi "đang chuẩn bị lịch sử". Resume giải nén `.jsonl.zst` thành `.jsonl` tại chỗ: monitor đọc rollout phải chịu cả 2 |

### 4.3 Đồng bộ file JSON / TOML (thay cho link)

Lý do: Orrery (`bridge`, `sensitive-deny`, extensions) và Claude Code ghi kiểu file tạm + đổi tên, việc này thay luôn link bằng file thường, hardlink / symlink đều đứt.

- Module `core-desk/src/accounts/sync.rs`, logic thuần, có unit test.
- Mỗi cặp (`D/f`, `H/f`) lưu bản gốc lần đồng bộ trước ở `<data dir>/accounts/claude/<id>/base/<f>`.
- Gộp 3 bên theo **key cấp 1**; riêng `projects` và `mcpServers` gộp theo **từng key con**. Hai bên cùng đổi 1 key: file có `mtime` mới hơn thắng, ghi 1 dòng log (chỉ tên key).
- Key loại khỏi đồng bộ `.claude.json` (chốt theo 91 key thật, v116-WP-1): hằng `CLAUDE_JSON_EXCLUDE_KEYS` + `CLAUDE_JSON_EXCLUDE_PATTERN` trong `core-desk/src/accounts/sync.rs`. Giữ kiểu **loại trừ** (key lạ mặc định dùng chung) theo K1; WP-1 đề xuất allowlist an toàn hơn nhưng trái K1, nên không dùng.
- Parser giữ **thứ tự key + key trùng** (dùng `serde_json` `preserve_order` + đọc thô theo token cho map `projects`); key không đổi thì giữ nguyên byte.
- Thời điểm chạy: (1) trước mỗi lần spawn pane bằng account đó; (2) watcher `notify` trên `D/f` và `H/f` của account có pane đang chạy, debounce 1s; (3) mở trang Accounts.
- Ghi: file tạm + đổi tên, đọc lại kiểm; lỗi parse 1 bên thì **không ghi**, giữ bản cũ, báo 1 dòng trong trang Accounts.
- TOML (`config.toml`): gộp theo bảng cấp 1 và `[projects."<path>"]`.

### 4.3b Plugin, skill, workflow dùng chung (chủ nhân chốt 07/12)

Mục tiêu: cài / bật / tắt plugin, skill, workflow, slash command, agent, hook ở account nào thì mọi account thấy y hệt, kể cả bộ jin-workflow (`~/.claude/jin`).

| Thứ | Nằm ở | Cách dùng chung |
|---|---|---|
| Skill | `skills/`, `plugins/cache/*/skills` | junction |
| Plugin đã cài | `plugins/` (`installed_plugins.json`, `known_marketplaces.json`, `cache/`, `marketplaces/`, `data/`) | junction cả thư mục |
| Plugin bật / tắt | `settings.json` `enabledPlugins` | đồng bộ (4.3) |
| Workflow | `workflows/` (user), `.claude/workflows/` trong project | junction (thư mục mới cũng tự junction); project thì vốn chung |
| Slash command, subagent, output style | `commands/`, `agents/`, `output-styles/` | junction |
| Hook | `settings.json` `hooks`, `hooks/`, hook của plugin | đồng bộ + junction |
| MCP user scope, MCP của plugin | `.claude.json` `mcpServers`, plugin | đồng bộ (4.3) + junction |
| Bộ jin (`jin/`, `jin-library/`, `RTK.md`, `GLOSSARY.md`, `CLAUDE.md`) | gốc `D` | junction / hardlink / import |
| Codex skill, plugin, rule, agent | `skills/`, `plugins/`, `rules/`, `agents/`, `hooks.json`, `config.toml` | junction + đồng bộ |

Chỗ dễ hỏng và cách chặn:
- **Đường dẫn tuyệt đối trong file plugin.** Cài plugin từ account B thì Claude Code ghi `installPath` / `installLocation` dạng `<H>/plugins/...` vào `installed_plugins.json`, `known_marketplaces.json`. Đường dẫn này vẫn chạy được qua junction nhưng hỏng khi gỡ account B. Bước sync đổi tiền tố `<H>/plugins` → `<D>/plugins` trong 2 file đó (chỉ trường đường dẫn, giữ nguyên phần còn lại), test có file mẫu.
- **Hook / statusline ghi đường dẫn theo `$CLAUDE_CONFIG_DIR`** (vd `"$CLAUDE_CONFIG_DIR/jin/hooks/x.js"`): vẫn chạy vì `jin/` trong `H` là junction về `D`.
- **`CLAUDE_PLUGIN_ROOT`** do Claude Code tự tính từ `installPath`: sau khi đổi tiền tố vẫn trỏ đúng.
- Kiểm thử đợt 8: cài 1 plugin giả + 1 skill + 1 workflow từ account B, mở pane account A thấy đủ (`claude plugin list`, file skill tồn tại qua đường dẫn A), gỡ account B rồi mở lại A vẫn chạy.

### 4.4 Tự sửa link (self-heal)

Trước mỗi spawn: duyệt `D` (1 cấp), so với `H`:
- Thư mục chung chưa có trong `H` hoặc bị thay bằng thư mục thật → nếu thư mục thật rỗng thì xoá, tạo junction; không rỗng thì gộp file vào `D` (không ghi đè file trùng tên, đổi tên `<name>.from-<id>`), rồi junction.
- Hardlink đứt (`file_index` khác nhau) → nối phần dòng mới của `H/f` vào `D/f` (theo dòng, bỏ dòng trùng), rồi link lại.
- Mất < 50 ms với 40 mục; đo trong test.

## 5. Spawn theo account

1. `packages/shared/src/pty.ts:20`: thêm `account?: string` vào `spawn`.
2. Web: `Pane.account?: string` (`workspace.ts:95`), `AgentOpen.account` (`:681`), `addPane` nhận account (mặc định = account giải từ `pick`), layout lưu kèm, `spawnStart()` gửi `account`.
3. Shell `pty.rs` `resolve()` (sau dòng 114): preset `claude` / `codex` có `account` khác `system`:
   - gọi `accounts::prepare(provider, id)` = self-heal + sync, trả `home`;
   - set `CLAUDE_CONFIG_DIR=<home>` hoặc `CODEX_HOME=<home>`;
   - xoá `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, `AWS_BEARER_TOKEN_BEDROCK`, `ANTHROPIC_CUSTOM_HEADERS` (khi chứa `authorization` / `x-api-key` / `bearer`), `OPENAI_API_KEY` cho Codex;
   - account không còn / chưa đăng nhập → `fail("account")`, web hiện "Account x@y.z cần đăng nhập lại" + nút.
4. Account `system`: giữ nguyên hành vi hiện tại (không set, không xoá gì thêm).
5. Shim (`shim.rs`): `claude.cmd` / `claude` đọc `$ORRERY_ACCOUNTS_DIR/claude.active` mỗi lần chạy; có đường dẫn thì set `CLAUDE_CONFIG_DIR`. User đã tự set `CLAUDE_CONFIG_DIR` khác giá trị Orrery inject (`ORRERY_INJECTED_CLAUDE_DIR`) thì giữ của user. Tương tự `codex`.
6. Lệnh agent (`presets.rs:104-131`) không đổi.

## 6. Đăng nhập thêm

1. Rust `accounts::add(provider)`: tạo `id`, home, dựng link (mục 4), chạy **ẩn** `claude auth login --claudeai` với `CLAUDE_CONFIG_DIR=<home>` (Windows `CREATE_NO_WINDOW`), trình duyệt tự mở.
2. Mỗi 2s gọi `claude auth status --json` với home đó, max 5 phút. `loggedIn: true` → lấy `email`, `subscriptionType` → ghi `accounts.json`, emit `accounts.changed`.
3. Email trùng account đã có → xoá home mới (chỉ phần riêng + gỡ link), báo "Đã có x@y.z".
4. Huỷ / quá 5 phút → kill process, xoá home mới.
5. Nếu CLI in ra yêu cầu dán code (không mở được callback) → fallback: mở pane nhỏ chạy đúng lệnh đó cho chủ nhân dán. Đợt 1 thử trên máy để biết có cần không.
6. Codex: `codex login` với `CODEX_HOME=<home>`, chờ `<home>/auth.json`, đọc email từ `id_token`.
7. "Đăng nhập lại": chạy lại bước 1 với home cũ.

## 7. Gỡ account

- Chặn khi còn pane đang chạy bằng account đó.
- `claude auth logout` / `codex logout` với home đó (Q4 chốt: có logout; Mac: xoá luôn slot Keychain). Logout lỗi (mất mạng) vẫn xoá file local, báo 1 dòng.
- Xoá **chỉ** các mục riêng theo danh sách 4.1, rồi `remove_dir` từng junction (xoá link, không đi vào trong). Không dùng `remove_dir_all` trên `H`. Cuối cùng `remove_dir(H)`; còn sót thì để lại + log.
- Unit test: dựng `D` giả có file, gỡ account, kiểm `D` còn nguyên từng byte.

## 8. Đổi account (C1, C2, C3)

### 8.1 Luật chọn account đích (dùng chung C1, C2, C3)

Thứ tự lọc trên danh sách account đã đăng nhập (trừ account hiện tại của pane):
1. Bỏ account đang hết quota: có `limitHit` chưa qua `resetsAt`, hoặc mẫu status line `usedPct >= 100` chưa qua `resetsAt`.
2. Có số liệu 5h: chọn `usedPct` thấp nhất (bằng nhau thì 7d thấp hơn).
3. Không có số liệu: account kế tiếp trong danh sách (thứ tự thêm vào).
4. Không còn account nào → không có đích, nút / phím tắt báo "Không còn account nào còn quota".

Logic thuần ở `features/accounts/lib/pickAccount.ts` (+ bản Rust cho `auto` ghi file trỏ), unit test đủ nhánh.

### 8.2 C1: hết quota, 1 click

- `LimitResumeChip.vue`: có `hit` + có đích → thêm nút "Tiếp tục bằng x@y.z" cạnh "Schedule continue".
- Bấm = `switchPane(paneKey, accountId)` (mục 8.4) rồi `insertInto(paneKey, t('accounts.continueText'))` khi pane `running` và prompt sẵn sàng (cùng điều kiện `resumeSchedule.fire()`), không Enter. Huỷ lịch `resumeSchedule.cancel(paneKey)` trước.
- Toast trên pane: "Đã chuyển sang x@y.z".

### 8.3 C2: phím tắt + palette

- `bindings.ts` `COMMANDS` thêm `{t: 'accountNext'}`; `defaults.ts` win `Ctrl+Alt+A`, mac `⌘⌥A`; xử lý `case 'accountNext'` ở `WorkspaceView.vue:1123+` cho pane đang focus.
- Palette (`CommandPalette.vue`): `c:accountPick` "Đổi account cho pane mới…", `c:accountContinue` "Tiếp tục pane này bằng…" (mở danh sách email).
- Điều kiện như 8.4; không đạt thì toast lý do, không làm gì.

### 8.4 `switchPane(paneKey, accountId)`

1. Điều kiện: preset `claude` / `codex`; agent status `idle` / `waiting` hoặc có `limitHit`; có session id.
2. Chặn trùng: monitor có process sống khác (`sessions/<pid>.json` cùng session id, pid không thuộc pane này) → toast "Session đang mở ở nơi khác".
3. `workspace.update(paneKey, {account: accountId})`, rồi `requestRestart(paneKey, keepSession=true)` (đi đúng `restart(true)` ở `TermPane.vue:1246`, lệnh `--resume <id>`).
4. Không gửi prompt (ngoài phần điền sẵn của C1).

### 8.5 C3: "Tự chọn"

- `pick: "auto"`: pane mới lấy account theo 8.1 (không trừ account hiện tại).
- Số liệu Claude: `core-bridge/src/statusline.rs` `record()` thêm `configDir` (đọc env `CLAUDE_CONFIG_DIR` của process status line, rỗng = system). `sidefiles.rs:53-61` `latest_limits` gom theo `configDir` → map sang account id.
- `limit-history.json` → `{ version: 2, byAccount: { "<id>": { fiveHour, sevenDay } } }`; bản v1 đọc thành `byAccount.system`.
- Codex: `token_count.rate_limits` gán vào account của pane sở hữu thread (theo `codexSessionId` → pane → account); thread mở ngoài Orrery → `system`.
- Shared type: `PlanLimits` thêm `byAccount?: Record<string, PlanLimits>` (field mới, client cũ bỏ qua).
- Status line bridge chưa cài → chỉ dùng `limitHit`; trang Accounts hiện 1 dòng "Cài status line bridge để Tự chọn theo % quota" + nút mở mục cài sẵn có (không tự cài).

## 9. UI (theo wireframe gọn)

| Chỗ | Việc | File |
|---|---|---|
| Cài đặt | trang mới `accounts` trong `SETTINGS_PAGES`; `PageAccounts.vue`: nhóm Claude / Codex, dòng = chấm trạng thái + email + nhãn ("máy này", "3 pane", "5h 12%", "đăng nhập lại"); mục "✦ Tự chọn" đầu nhóm; "+ Đăng nhập thêm"; chuột phải: Đăng nhập lại, Gỡ | `uiTypes.ts:13`, `settings/components/index.ts`, `SettingsMenu.vue:392`, test `index.test.ts:164` |
| Footer | chip `accountClaude` / `accountCodex` (chỉ hiện khi ≥ 2 account), bấm mở menu như wireframe | `WorkspaceFooter.vue`, `footerChips.ts` |
| Mở pane | `LaunchPicker.vue` thêm hàng chọn account khi ≥ 2 account (mặc định theo `pick`) | `LaunchPicker.vue:297-304` |
| Tab + header pane | chip email (ẩn khi chỉ có 1 account); menu `PaneMore` thêm "Tiếp tục bằng" + danh sách | `WorkspaceView.vue:1898-1990`, `TermPane.vue:467-550,1798-1821` |
| Board | chip email trên card (qua `paneByTerminal`); chuột phải "Tiếp tục bằng" | `BoardCard.vue:154-166` |
| Hết quota | nút trong `LimitResumeChip` | `LimitResumeChip.vue:70-87` |
| Feature | `features/accounts/` (`index.ts`, `README.md`, `stores/accounts.ts`, `lib/pickAccount.ts`, `components/*`, `i18n/accounts-v116.ts`) | |
| i18n | en + vi, snapshot `keys.{en,vi}.txt` | `i18n/en.ts`, `vi.ts` |

Trạng thái luôn = icon + chữ + màu; màu qua token; không `·` trong chuỗi UI.

## 10. Desk channel

`core-desk/src/accounts/{mod.rs, store.rs, provision.rs, sync.rs, login.rs, remove.rs, pick.rs}`, mỗi file ≤ 400 dòng, đăng ký ở `core-desk/src/lib.rs:203-231`:

| Channel | Vào | Ra |
|---|---|---|
| `ccm:accounts-list` | - | `{claude: {pick, list[{id,email,plan,loggedIn,panes}]}, codex: ...}` |
| `ccm:accounts-add` | `{provider}` | `{id}` rồi sự kiện `accounts.login {id, state: waiting|done|failed|duplicate}` |
| `ccm:accounts-relogin` | `{provider, id}` | như trên |
| `ccm:accounts-cancel` | `{provider, id}` | - |
| `ccm:accounts-pick` | `{provider, pick}` | - (ghi file trỏ) |
| `ccm:accounts-remove` | `{provider, id}` | lỗi `busy` nếu còn pane |

Web type ở `core/lib/desktop.ts`, chạy lại `scripts/gen-desk-shim.mjs`. Token / nội dung file đăng nhập không bao giờ ra channel.

## 11. Bảo mật, dữ liệu

- `agent_data/rules.rs:77,113`: thêm `accounts/*/home/.credentials.json`, `accounts/*/home/auth.json` vào nhóm bí mật, không dọn được.
- Disk manager (`core-desk/src/disk/mod.rs:129-131`): khi quét `data dir`, junction trong `accounts/*/home` **không** đi theo (tránh đếm 2 lần + tránh xoá nhầm data chung). Kiểm `disk` walker bỏ qua reparse point.
- Phone / push / Telegram: không gửi email, không có nút "Tiếp tục bằng" (Q1 chốt: không làm). `RemotePane` không đổi.
- Log: chỉ id account, không email, không đường dẫn file đăng nhập.

## 12. Tuyệt đối không được phá

1. Không 2 process cùng resume 1 session.
2. Không ghi vào `D/.credentials.json`, `oauthAccount` / `userID` của `~/.claude.json`, `~/.codex/auth.json`.
3. Gỡ account không bao giờ đi theo junction xoá data chung.
4. Không link file sqlite.
5. Account `system` = hành vi y như bản hiện tại; chỉ có 1 account thì UI không đổi gì.
6. Không gửi prompt (C1 chỉ điền sẵn).

## 13. Đợt + model subagent

Không chạy cargo trên máy này (chủ nhân test Rust máy khác); web chạy typecheck + vitest.

| Đợt | Việc | Model | Phụ thuộc |
|---|---|---|---|
| 1 | Xác minh: login ẩn có cần dán code không; tên key `.claude.json` cần loại; `channels/` `daemon/` riêng hay chung; Codex resume khi sqlite riêng (Q2). Ghi vào `docs/claude-code-integration.md`, `docs/codex-integration.md` | sonnet | - |
| 2 | Rust `accounts`: store, provision, self-heal, sync 3 bên, gỡ an toàn + unit test (junction / hardlink Win, symlink Mac) | opus | 1 |
| 3 | Spawn theo account (`pty.ts`, `pty.rs`, xoá env auth) + shim đọc file trỏ | sonnet | 2 |
| 4 | Login ẩn + channel `ccm:accounts-*` + desk shim | sonnet | 2 |
| 5 | Web `features/accounts`: trang Cài đặt, footer chip, LaunchPicker, chip tab / header / Board | sonnet | 3, 4 |
| 6 | `switchPane` + C1 + C2 | sonnet | 5 |
| 7 | C3: status line `configDir`, `limit-history` v2 theo account, `PlanLimits.byAccount`, Codex theo pane | sonnet | 3 |
| 8 | E2E: account giả (home có `.credentials.json` giả), mở pane kiểm env, sync key, gỡ account giữ `D`, transcript giả `usage_limit_reached` → nút C1, "Tự chọn" chọn đúng | sonnet | 6, 7 |
| 9 | Review sâu Rust `accounts` (xoá, sync, link) | opus | 2-4 |

Mỗi đợt: cập nhật `.code_index/` + `_meta.md`, `node scripts/index-check.mjs`; không commit.

## 14. Rủi ro

| Rủi ro | Giảm |
|---|---|
| Claude Code bản mới thêm file riêng tư ở gốc config, mặc định bị coi là chung | danh sách riêng theo mẫu; log mục mới lần đầu thấy; trang Accounts có "Mục mới chưa phân loại" |
| Sync ghi đè thay đổi của user | 3 bên + base, key cấp con cho `projects` / `mcpServers`, lỗi parse không ghi |
| `auth status` chậm (spawn node ~0.5-1s) | chỉ gọi khi thêm / đăng nhập lại / mở trang, không gọi mỗi spawn |
| Mac Keychain hỏi quyền khi login home mới | chủ nhân test máy nhà (checklist QA Mac) |
| Hook / status line của chủ nhân ghi cứng `~/.claude` | vẫn đúng vì data chung nằm ở `~/.claude`; cờ dạng `.caveman-active` thành riêng từng account (chấp nhận) |

## 15. Câu hỏi còn treo

Đã chốt hết (07/12):
- Q1 App điện thoại: **không** hiện account, không có "Tiếp tục bằng".
- Q2 Codex: **(a)** vẫn làm, sqlite riêng từng account, còn lại chung.
- Q3 Terminal ngoài Orrery: **không** theo account; shim chỉ trong pane shell của Orrery, không sửa PATH hệ thống.
- Q4 Gỡ account: **có** `claude auth logout` / `codex logout`.
Mặc định đã chọn, không hỏi: trang Accounts luôn hiện trong Cài đặt (để có nút "+ Đăng nhập thêm"); pane khôi phục sau khi mở lại app giữ account cũ; chip / chọn account chỉ hiện khi ≥ 2 account.
