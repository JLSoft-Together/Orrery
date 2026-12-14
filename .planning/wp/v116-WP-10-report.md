# v116-WP-10 - Review độc lập tính năng nhiều account (commit 23af8523 + 8eebc3d4)

Reviewer chỉ đọc + chạy test, không sửa code, không git ghi.

## Test

- `apps/core`: `cargo test -p core-desk -j 4 accounts` -> **66 passed, 0 failed** (0 dòng `FAILED`).
- `apps/shell`: `cargo test -j 4 pty` -> **34 passed, 0 failed** (0 dòng `FAILED`).

## Kết luận theo 8 mục soát

| # | Mục | Kết quả |
|---|---|---|
| 1 | Xoá không đi theo junction / symlink | **Đạt.** `remove.rs` dùng `symlink_metadata`, gặp link thì chỉ gỡ link (`remove_link`), không đệ quy vào; std Windows coi junction (`MOUNT_POINT`) là symlink. Test `accounts_remove_keeps_shared_data` (snapshot D trước/sau bằng nhau, >= 6 link gỡ, có file read-only) và `accounts_remove_home_that_is_link_only_unlinks` chứng minh. |
| 2 | Không ghi credentials / `oauthAccount` / `auth.json` máy | **Đạt phần chính**: `.credentials.json`, `auth.json` là `Private`, không bao giờ link / copy / ghi. `oauthAccount` nằm trong `CLAUDE_JSON_EXCLUDE_KEYS`, snapshot lọc key loại trừ nên không sinh op nào -> giữ nguyên ở `~/.claude.json`. Ghi `~/.claude.json` thật (khi không có `CLAUDE_CONFIG_DIR`) ở `prepare.rs:52 sync_items` -> `sync.rs` `write_verified` -> `claude::write_atomic` (tmp + rename). Parse lỗi / key trùng -> skip, không ghi. Còn vấn đề race + tmp trùng tên + xoá hàng loạt, xem F1-F3. |
| 3 | Token không lọt | **Đạt.** Output `claude auth login` chỉ giữ trong RAM, chỉ dò chuỗi `local listener`; `id_token` parse trong process, chỉ trả email + plan; channel `list` chỉ trả `id/email/plan/loggedIn/homeKey`; `eprintln` chỉ có tên file, lý do, lỗi IO. |
| 4 | Env spawn | **Đạt cho pane agent** (test `no_account_or_system_leaves_the_env_exactly_as_before`, `a_removed_account_opens_with_the_system_login_and_says_so`). Lỗ ở login/status ẩn và shell pane, xem F4, F5. |
| 5 | Login ẩn | **Đạt phần chính**: cancel / deadline 300s -> `kill_tree` (`taskkill /T /F`) + `wait`, backfill codex `kill_tree` sau 180s. Thiếu dọn khi app thoát, xem F8. |
| 6 | Shim `.active` injection | **Không thấy injection khả thi**: POSIX đọc bằng `read -r`, luôn trong ngoặc kép; `.cmd` dùng `set /p` + `"%__orr_acc%"` trong ngoặc kép, `%` không bị expand lần 2, `"` không hợp lệ trong đường dẫn Windows. File do Orrery tự ghi trong data dir. Có vấn đề mã hoá ký tự, xem F9. |
| 7 | 2 pane cùng account spawn cùng lúc | `pty.rs:189` `resolve` chạy trong `answer(&mut Panes)` nên trong shell các lần prepare/sync **tuần tự**. Race còn lại là với process khác cùng ghi file (Claude đang chạy, `claude_hooks`, store từ thread login), xem F1, F2, F6. |
| 8 | `agent_data/rules.rs` nhóm bí mật | **Không cần thêm.** `agent_data` chỉ quét root D (`roots_from_env`: `~/.claude`, `~/.codex`), không liệt kê data dir Orrery; backup GitHub dùng allowlist `FILE_SECTION` + `notes/`, không chạm `accounts/`. Không có đường nào đưa `accounts/*/home/.credentials.json` ra UI / backup. |

## Phát hiện

Định dạng: `file:line — mức — vấn đề — cách sửa`. Đánh dấu **[nghi ngờ]** khi chưa chứng minh bằng test / hành vi CLI thật.

### F1. `apps/core/crates/core-desk/src/claude/mod.rs:186` — vừa — tmp cố định `<file>.ccm-tmp`, không `sync_all`
`accounts/sync.rs:356` ghi `~/.claude.json`, `~/.claude/settings.json` qua `claude::write_atomic`, tên tmp cố định `.ccm-tmp`. `claude_hooks/mod.rs:103,115` cũng ghi `settings.json` cùng hàm, cùng tên tmp. 2 writer chạy chồng nhau (thread khác / process core với process shell): A `fs::write(tmp)` truncate rồi ghi, B truncate cùng tmp, A rename -> file thật có thể là nội dung dở của B. `write_verified` phát hiện parse lỗi nhưng file máy đã bị ghi đè, không có backup (`backup=false`) để khôi phục. Ngoài ra `fs::write` không `sync_all` trước rename (mất điện có thể để lại file rỗng). Race hẹp, chưa tái hiện **[nghi ngờ về tần suất]**, đường code đã kiểm.
Sửa: tmp duy nhất (`.{pid}.{counter/random}.tmp`), `sync_all` trước rename; với `~/.claude.json` của máy giữ 1 bản `.orrery-bak` trước lần ghi đầu mỗi phiên hoặc khi verify fail thì restore từ bản đọc được.

### F2. `apps/core/crates/core-desk/src/accounts/sync.rs:330` — vừa — TOCTOU khi Claude đang chạy cùng ghi file
Kiểm mtime rồi mới ghi D, H, base; giữa 2 bước Claude (pane system hoặc pane account) có thể ghi `~/.claude.json` -> thay đổi của Claude bị ghi đè. Nặng hơn **[nghi ngờ, phụ thuộc Claude có đọc lại file trước khi lưu không]**: nếu Claude ghi lại từ bản trong RAM cũ, key Orrery vừa thêm vào D biến mất trong khi base đã ghi có key đó -> lần sync sau hiểu là "D đã xoá" và xoá luôn key bên H (mất cấu hình user vừa thêm, ví dụ 1 `mcpServers` mới).
Sửa: ghi D/H ngay sau re-check và so lại nội dung (không chỉ mtime) ngay trước rename; base chỉ cập nhật khi cả D và H đọc lại khớp bản vừa ghi; cân nhắc không cho `Remove` lan sang bên kia trong cùng phiên nếu key vừa được chính Orrery copy sang (lưu "pending copy" trong base).

### F3. `apps/core/crates/core-desk/src/accounts/sync_merge.rs:72` (+ `merge` dòng 111) — vừa — không có chặn "xoá hàng loạt"
`decide`: D == base, H thiếu key -> `Remove` sang D. Nếu H/.claude.json của account bị Claude reset về mặc định (trường hợp Claude báo config hỏng, tạo backup rồi viết file mới) hoặc user lỡ xoá nội dung còn `{}`, lần sync kế xoá toàn bộ key không loại trừ ở `~/.claude.json` máy: `projects`, `mcpServers`, `hasCompletedOnboarding`... Test `delete_propagates_and_excluded_stay_per_side` xác nhận xoá lan sang D; không có test / guard cho trường hợp H gần rỗng. File rỗng / chỉ khoảng trắng thì an toàn (coi như vắng).
Sửa: nếu 1 bên mất >= N key (ví dụ > 50% hoặc mất cả `projects`/`mcpServers`) so với base thì skip `mass_delete` + log, hoặc coi bên đó như vắng (seed lại từ bên kia); thêm test.

### F4. `apps/core/crates/core-desk/src/accounts/status.rs:66` (`env_for`), dùng ở `login.rs:110`, `channels.rs:208` — vừa — login / status / logout ẩn không bỏ biến auth
`env_for` = toàn bộ env process + `CLAUDE_CONFIG_DIR`/`CODEX_HOME`, không gọi bộ lọc như `account_env::drop_auth_env`. Nếu Orrery được mở với `ANTHROPIC_API_KEY` / `CLAUDE_CODE_OAUTH_TOKEN` / `OPENAI_API_KEY` / `CODEX_API_KEY`: `claude auth status --json` của mọi account báo `loggedIn: true` theo env -> login mới (`fresh`) poll 2s là `Done` ngay, kill tiến trình login, `upsert` account email rỗng mà chưa hề đăng nhập; danh sách hiện mọi account "đã đăng nhập". Đã kiểm bằng đọc code, chưa chạy CLI thật.
Sửa: chuyển bộ lọc biến auth vào core-desk (`accounts::env`) và dùng chung cho `env_for` + `account_env.rs`; status của `system` giữ env nguyên.

### F5. `apps/shell/src/shim.rs:38` / `:95` (+ `store.rs:207` `write_active`) — vừa — shell pane dùng account qua `.active` nhưng bỏ qua prepare/sync và không bỏ biến auth
`.active` được `Store::save` ghi mỗi lần đổi pick, nên wrapper đang chạy thật: gõ `claude` trong shell pane (có shim) sẽ chạy với `CLAUDE_CONFIG_DIR=<home account>` nhưng không qua `prepare_for_spawn` (thư mục mới trong D chưa được link, settings / `.claude.json` chưa sync) và env shell pane vẫn còn `ANTHROPIC_API_KEY`... (auth env thắng đăng nhập account). Kết quả khác pane agent cùng account.
Sửa: wrapper gọi 1 lệnh nhẹ của Orrery (hoặc MCP / file cờ) để prepare trước khi exec, hoặc shell pane cũng chạy prepare cho account `.active` lúc spawn; wrapper `unset` các biến auth khi đã áp account (POSIX `unset`, `.cmd` `set "ANTHROPIC_API_KEY="`).

### F6. `apps/core/crates/core-desk/src/accounts/store.rs:198` + `apps/core/crates/core-desk/src/util.rs:98` — vừa — store load-modify-save không khoá, tmp trùng trong cùng process
`upsert` (thread login, `login.rs:147`), `set_pick`, `set_last_picked`, `remove_entry` (thread channel) đều load -> sửa -> save, không mutex. Chạy chồng nhau -> mất cập nhật (ví dụ account vừa login xong biến mất khỏi `accounts.json`, home còn nằm đó, pane spawn ra `accountMissing`). `util::write_atomic` tmp = `.{pid}.tmp`, 2 thread cùng process đụng cùng tmp -> có thể rename file dở -> `load` thấy hỏng -> trả rỗng -> lần save sau ghi đè danh sách rỗng (có bản `.broken` nhưng không tự khôi phục). Race hẹp **[nghi ngờ về tần suất]**.
Sửa: `Mutex` tĩnh quanh mọi load-modify-save của `Store` (hoặc file lock nếu cả core lẫn shell cùng ghi); tmp duy nhất mỗi lần ghi.

### F7. `apps/core/crates/core-desk/src/accounts/prepare.rs:19` — thấp — `settings.json` sync nguyên khối, `env` trong đó có thể chứa biến auth
`settings.json` đồng bộ với `SyncRules::default` (không loại key nào). Nếu `~/.claude/settings.json` có `env.ANTHROPIC_API_KEY` / `apiKeyHelper`, mọi account nhận lại auth đó, vô hiệu việc bỏ biến auth ở pane. Ngoài ra `mcpServers` (thường có token trong `env`/`headers`) được sao chép vào `accounts/<p>/<id>/base/.claude.json` dạng rõ trong data dir Orrery (cùng quyền user, nhưng tăng số bản sao bí mật).
Sửa: loại `apiKeyHelper` và các key auth trong `env` khi sync `settings.json` (hoặc cảnh báo trong UI); base chỉ cần lưu fingerprint (hash) mỗi key thay vì giá trị.

### F8. `apps/core/crates/core-desk/src/accounts/login.rs:240` (`start` -> `run_job`) — thấp — tiến trình login ẩn không bị kill khi app thoát
Job chạy trên `std::thread`, không gắn Job Object / shutdown hook. Tắt Orrery giữa lúc đăng nhập -> `claude auth login` (stdin null) còn sống tới timeout riêng của nó, giữ listener localhost; thư mục account `fresh` không bị dọn (store chưa có entry -> rác trong `accounts/<p>/`). Codex `app-server` backfill dùng stdin pipe nên thường tự thoát khi pipe đóng **[nghi ngờ]**.
Sửa: giữ handle child trong `Login`, kill tất cả ở shutdown của desk; lúc khởi động dọn thư mục account không có trong store.

### F9. `apps/shell/src/shim.rs:102` — thấp — `.cmd` `set /p` đọc theo code page console, không phải UTF-8 **[nghi ngờ]**
`.active` ghi UTF-8. Data dir chứa ký tự ngoài ASCII (user profile tiếng Việt, ví dụ `C:\Users\Vũ`) -> `set /p` đọc sai byte -> `if not exist` false -> lặng lẽ chạy bằng account máy. Không phải injection.
Sửa: ghi thêm bản 8.3 short path / `.active.cmd` mã hoá ANSI, hoặc trong wrapper `chcp 65001 >nul` quanh `set /p` rồi trả lại code page cũ.

### F10. `apps/core/crates/core-desk/src/accounts/remove.rs:20` — thấp — bỏ read-only trên file hardlink đổi thuộc tính file dùng chung
`remove_file_any` gặp PermissionDenied thì `set_readonly(false)` rồi xoá. Với file `ShareHardlink` (`history.jsonl`, `*.md`) thuộc tính nằm trên inode chung -> file trong D mất read-only mà user đã đặt. Nội dung D không đổi (test snapshot chỉ so byte).
Sửa: nếu `nlink > 1` (hoặc `same_file` với D) thì chỉ xoá link, khi cần bỏ read-only thì đặt lại read-only cho D sau khi xoá.

### F11. `apps/shell/src/account_env.rs:3` — thấp — thiếu vài biến auth
Chưa bỏ `CLAUDE_CODE_OAUTH_REFRESH_TOKEN` (+ `CLAUDE_CODE_OAUTH_SCOPES`), WP-1 findings dòng 20 đã ghi biến này đổi được thành login. Với Codex chưa xét biến auth nào khác ngoài 2 biến hiện có **[nghi ngờ]**.
Sửa: thêm vào danh sách (đặt danh sách ở core-desk như F4 để dùng chung).

## Không phải lỗi (đã kiểm)

- `prune_dangling` chỉ gỡ link hỏng có target nằm ngay trong D; link lạ giữ lại.
- `absorb_dir` không đi vào symlink / junction con (`is_dir && !is_symlink`).
- `junction()` tính `ReparseDataLength` đúng, kiểm path tuyệt đối có ổ đĩa, `\0`.
- `prepare` từ chối home là link (test `an_account_whose_home_cannot_be_prepared_fails_with_account`).
- `logout` khi gỡ account chạy với `CLAUDE_CONFIG_DIR=<home account>`, có timeout; `system` bị chặn ở `remove` / `relogin`. macOS Keychain: tên service theo config dir là hành vi Claude Code, chưa kiểm trên máy Mac **[nghi ngờ nhỏ]**.
- Code mới không có comment, không `unwrap()` ngoài test, mọi `Command` đều có timeout / deadline.
