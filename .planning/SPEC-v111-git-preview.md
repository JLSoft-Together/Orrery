# SPEC v111: Git + PR, Preview, Xuất session (7 mục, chủ nhân chọn 23/11)

Nhánh `feat/new_feat_2311`. Nguồn: `.planning/RESEARCH-2311-proposals.md` (mục "Chủ nhân chốt"), wireframe `.planning/wireframes/v111-proposals.html`. Plan chia gói: `.planning/PLAN-2026-11-23-v111.md`.

Luật chung: không gọi LLM, không tự submit prompt (chỉ prefill / attachments), token GitHub không bao giờ ra frontend hay log, mọi chuỗi UI qua vue-i18n (en, vi, không dùng `·` và em dash), màu qua token, status = icon + chữ + màu, không comment trong code.

## G1. PR + CI + Merge PR (M-L)

Nền có sẵn: `core-desk/src/github/api.rs:21` `get` (GET-only, ureq, PlatformVerifier), `api.rs:59` `github_repo_of`, `github/mod.rs` `resolve` / `access_of` / `token`, `preview/gate.rs:79` `confirm`, `PushDialog.vue`, `LogPane.vue`.

Rust (`core-desk/src/github/`):
- `api.rs`: thêm `send(method, base, token, route, body, timeout)` cho POST / PUT / PATCH / DELETE; đọc body cả khi lỗi 4xx (lấy `message` GitHub, che token); dùng chung 1 `ureq::Agent` (OnceLock).
- `pulls.rs` mới: `find_pr(owner, repo, head)`, `create_pr {base, head, title, body}`, `merge_pr {number, method: merge|squash|rebase, sha}` (gửi `sha` để không merge nhầm commit mới), `delete_ref heads/<branch>`.
- `ci.rs` mới: `ci_status(owner, repo, sha)` = gộp `GET /commits/{sha}/check-runs` + `GET /commits/{sha}/status`, trả `{state: pending|success|failure|neutral|none, runs: [{name, state, url, jobId}]}`; `job_log_tail(jobId, lines=60)` qua `GET /actions/jobs/{id}/logs` (redirect, max 2 MB, che secret bằng `core-transcript` `mask_secrets`).
- Theo dõi CI (`ci_watch.rs`): đăng ký khi push từ Orrery xong hoặc tạo / merge PR từ Orrery. Mỗi 30s hỏi 1 lần, max 60 phút, dừng ngay khi mọi run xong, chạy cả khi app ở nền. Không theo dõi nhánh không push từ Orrery. Max 8 nhánh cùng lúc.
- CI xong: gửi event `ci.done {root, branch, pr?, state, failed: [names]}` -> toast + OS notification (gộp theo v109), Telegram (nút Mở PR), push điện thoại (theo luật rời máy N phút, che secret, cắt 120 ký tự).
- Kênh IPC mới: `ccm:gh-pr` (find / create / merge), `ccm:gh-ci` (status / log / watch / unwatch). Mọi kênh gọi `resolve` để lấy account đúng repo; access `none` -> lỗi `gh.noAccess`.
- Quyền PAT: classic `repo`; fine-grained: Pull requests RW, Contents RW (merge, xoá nhánh), Actions R, Checks R, Commit statuses R. Thiếu quyền -> 403 -> UI ghi "Token thiếu quyền <x>", link Settings -> GitHub.

Web:
- `features/git/components/PrPanel.vue` (mới) trong Git Log / Changes: không có PR -> nút "Tạo PR"; có PR -> `#42`, trạng thái, list check (chấm + tên + thời gian), job lỗi bấm mở 60 dòng cuối log (mono, cuộn), nút "Gửi lỗi cho agent" (prefill vào pane agent của project / worktree, chọn pane nếu > 1), nút Merge, nút "Mở trên GitHub".
- Tạo PR dialog: base = default branch (đổi được, list nhánh remote), head = nhánh hiện tại (chưa push -> hỏi push trước, dùng `PushDialog` có sẵn), title = subject commit cuối, body = Markdown từ S1 (dạng ngắn: prompt + file đã sửa) sửa được. PR thường, không Draft.
- Merge: chọn merge / squash / rebase (nhớ lựa chọn theo repo), checkbox "Xoá nhánh remote" bật sẵn; native confirm liệt kê `#42 -> master (squash), xoá nhánh feat/x`. Merge xong: nếu nhánh là worktree -> mở hỏi G2 dọn worktree.
- Rail: chấm CI cạnh tên project (pending vàng xoay chậm khi motion bật, đỏ, xanh 10 phút rồi ẩn). Pane header Git: chip `CI ✓ / ✕ / …`.
- Không hiện gì nếu remote không phải github.com hoặc chưa có account.

Test: Rust unit với `CCM_GH_API` trỏ server giả (pattern đang có), parse check-runs / status gộp, mask log, merge gửi `sha`; web vitest cho `PrPanel` state map; E2E `v111-pr` dùng GitHub giả.

## G2. Worktree tự setup và tự dọn (S-M)

Nền: `apps/shell/src/worktree.rs` (`add` :122, `remove` :150), `wtcopy.rs:72` `copy_setup_files` (mặc định `.env*`, `**/google-services.json`), `preview/worktrees.rs` `merge_branch(.., keep)`, `WorktreeMenu.vue`.

- File `.orrery/worktree.json` ở gốc repo chính: `{ "copy": [".env*", "**/google-services.json"], "setup": ["npm install"], "cleanup": ["docker compose down"] }`. Không có file -> giữ mặc định copy như cũ, không setup.
- Tạo worktree: copy theo `copy`; có `setup` -> mở pane shell mới trong tab worktree, gõ và chạy lệnh (chủ nhân thấy log, ngắt được; lệnh trong file của repo nên native confirm lần đầu cho mỗi repo + mỗi khi nội dung `setup` đổi, lưu hash đã duyệt). Xong báo bằng shell done (OSC 633) sẵn có.
- Nút "Tạo .orrery/worktree.json từ gợi ý" trong WorktreeMenu: đoán theo `package.json` (npm / pnpm / yarn theo lockfile), `pubspec.yaml` (`flutter pub get`), `Cargo.toml` (bỏ qua, không cần), gradle (bỏ qua). Mở file trong editor để chủ nhân sửa, không tự commit.
- Dọn: sau merge worktree (`ccm:wt-merge` thành công, không `kept`) hoặc sau G1 merge PR -> hộp hỏi "Xoá worktree + nhánh <x>?" (Xoá / Giữ). Xoá: chạy `cleanup` (timeout 120s, kill tree) trong thư mục worktree, đóng pane thuộc worktree, `git worktree remove`, `git branch -d` (không `-D`; chưa merge thì báo, không xoá). Worktree còn thay đổi chưa commit -> không xoá, báo.

Test: Rust parse config (thiếu field, sai kiểu, glob), hash duyệt; shell `worktree.rs` test remove bị chặn khi dirty; web test gợi ý theo lockfile.

## G3. Checklist trước khi merge (S)

- Lưu data app theo worktree: `CCM_DATA_DIR/checklists/<hash root>.json` `{items: [{id, text, done, by: owner|agent, at}], check: {script, state, at, head}}`. Không ghi vào repo.
- UI trong WorktreeMenu, trên nút Merge: list việc (tick được, thêm dòng, xoá), dòng script check (chọn từ `detect_scripts`, mặc định `qa` nếu có) + nút "Chạy check" (chạy trong pane shell, kết quả lấy từ mã thoát OSC 633). Kết quả gắn với `HEAD`; commit mới -> chuyển "cũ, chạy lại".
- Nút Merge không chặn cứng: còn việc chưa xong / check chưa pass -> chip "còn N việc" + native confirm ghi rõ, vẫn merge được.
- MCP `orrery`: `todo_add {text}`, `todo_done {id}`, `todo_list` theo worktree của pane đang gọi (từ token pane -> cwd). Agent không xoá được việc của chủ nhân.

Test: Rust store + MCP parse / handler (`tests_tools.rs`); web test trạng thái "cũ" khi HEAD đổi.

## G4. Commit này do session nào làm (M)

Nền: `ToolSpan {terminalId, start, end, path, access}` (`packages/shared/src/types.ts:474`), `lib/turnEdits.ts` (`editPaths`, key `ccm.turnEdits`), `LogCommit {hash, time, ...}` (`packages/shared/src/gitlog.ts:30`), ChatView (`features/chat/ChatView.vue`, item `{seq, at, turn}`).

- Lưu lịch sử sửa file theo lượt ra Rust (không chỉ localStorage): `CCM_DATA_DIR/edits/<hash root>.jsonl` mỗi dòng `{sessionId, agent, label, turn, start, end, paths}`; giữ 30 ngày, max 5 MB / repo.
- Ghép: commit `c` có danh sách file `F` (đã có `CommitFile`). Ứng viên = lượt có `end` trong khoảng `[c.time - 6h, c.time + 2 phút]` và phần chung `paths ∩ F` khác rỗng. Điểm = |giao| / |F|. ≥ 0.8 -> chip đậm; 0.3-0.8 -> chip mờ + `?`; < 0.3 -> không hiện. Nhiều session -> tối đa 2 chip + `+N`.
- Git Log: chip `Claude api` / `Codex web` sau subject. Bấm -> mở Chat view của session đó, cuộn tới lượt (`turn`), nếu session đã đóng thì mở chat chỉ đọc từ transcript.
- ChatView thêm prop `focusTurn` + hàm cuộn tới `seq` đầu của lượt (cần op `ccm:chat` `seek {turn}` trả trang chứa lượt đó).
- Không ghi trailer / note vào commit. Commit tay không có lượt khớp -> không chip.

Test: Rust ghép (bảng ca: đủ, một phần, khác giờ, nhiều session); web test chip; E2E dùng fixture.

## W1. Nhận dev server, mở preview (S)

- Quét output terminal ở web (`workspace/lib/ptyClient.ts:106` / `TermPane.vue` gần `oscLinks`): regex URL `http(s)://(localhost|127.0.0.1|0.0.0.0|\[::1\]|<LAN ip>):<port>` trên dòng có `Local:` / `ready` / `listening` / `running at` / `Network:` (bỏ qua URL trong log request thường). Chỉ 4 KB đầu mỗi chunk, bỏ ANSI.
- Lần đầu thấy URL trong 1 tab: tự `openBrowser(url, {split: right})` (`workspace.ts:731`, dùng lại pane đã mở cùng URL). Sau đó chỉ chip `localhost:5173 ↗` trên header pane đã in URL.
- Chip mất khi process của pane thoát (procChip) hoặc pane đóng. `0.0.0.0` đổi thành `localhost`.
- Settings -> Workspace: công tắc "Tự mở preview khi thấy dev server" (bật).

Test: vitest bảng log Vite / Next / Flutter web / Angular / webpack / Expo; không bắt URL trong `GET http://localhost:3000/api` log.

## W2. Chọn phần tử trên preview: nâng cấp (M)

Đã có: `BrowserPane.vue:311` `pickElement`, `agentHandoff.ts` `pickerScript` / `asElementPick` gửi selector, tag, class, text, outerHTML.

Thêm:
- Ảnh cắt phần tử: `ccm:guest` `capture` (PNG native) rồi crop theo `getBoundingClientRect` × `devicePixelRatio` + lề 8px, đưa vào `useAttachmentsStore().add` của pane agent (như ảnh paste).
- File component: trong guest đọc Vue dev (`__vueParentComponent.type.__file`, đi lên tối đa 5 cấp) và React dev (`__reactFiber$*` -> `_debugSource {fileName, lineNumber}`); có thì thêm dòng `source: src/components/LoginForm.vue` (đổi thành path tương đối với root project nếu nằm trong root). Không có thì bỏ.
- Computed CSS chính: `color, background-color, font-size, font-weight, line-height, padding, margin, border-radius, display, width, height`, chỉ giá trị khác mặc định của thẻ.
- Prefill: đoạn text như hiện tại + 3 dòng mới, ảnh vào attachments; không submit.
- Dễ thấy: nút "Chọn phần tử" (icon con trỏ) lên thanh địa chỉ Browser pane, phím `Ctrl+Shift+C` khi focus Browser pane; Esc huỷ.
- Mọi giá trị từ guest vẫn qua `asElementPick` (thêm validate `source`, `css`).

Test: vitest `asElementPick` với field mới + giá trị độc; E2E pick trên trang fixture Vite.

## S1. Xuất session thành Markdown (S)

Nền: `core-transcript/src/chat/` (`Body {Me, Ai, Tools, Files, Sys}`, `page.rs`), `mask.rs:279` `mask_secrets`, `telegram/outbound.rs` (`sendDocument`), save dialog `shell/src/files_ipc.rs:165`.

- Rust `chat/export.rs`: đi hết các trang, ra Markdown: tiêu đề (agent, project, nhánh, thời gian), mỗi lượt `### Bạn` + prompt, `### Claude` + trả lời, tool gộp 1 dòng (`Edit 3 file, Bash 2 lần`), cuối bài `## File đã sửa` (từ `Files` / G4). Che secret + home path (`~`). Max 2 MB, quá thì cắt đầu, ghi chú đã cắt.
- Dạng ngắn cho body PR (G1): chỉ prompt (mỗi prompt max 300 ký tự) + file đã sửa.
- UI: nút "Xuất" trên header ChatView + mục trong menu pane agent + Ctrl+K: Chép Markdown, Lưu file `.md` (save dialog), Gửi Telegram (tài liệu `.md`), Dùng làm body PR (mở dialog Tạo PR khi G1 có).
- Kênh `ccm:chat` op `export {target, form: full|short}`.

Test: Rust export từ fixture transcript Claude + Codex (che secret, path, cắt); web test menu.

## Không được phá

- `open_session` / link không submit; app không tự trả lời menu.
- Token GitHub chỉ trong Rust, không vào event / log / Telegram.
- Không polling ngoài CI watch đã chốt (30s, max 60 phút, chỉ nhánh push từ Orrery).
- Xoá worktree / nhánh / merge PR luôn qua native confirm.
