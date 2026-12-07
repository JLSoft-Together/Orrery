# v116-WP-1 báo cáo: DONE

- Đã tạo: `.planning/wp/v116-WP-1-findings.md` (chi tiết + bằng chứng), file này; append mục Nhật ký trong `.planning/wp/v116-WP-1.md`. Không sửa file nào khác, không git.
- Tiêu chí: 4/4 đạt (5 câu có bằng chứng + mức chắc; không in token/email/giá trị; không mở trình duyệt, `~/.claude` `~/.codex` nguyên vẹn (sessions vẫn 1266 file), thư mục tạm đã dọn, junction gỡ bằng rmdir trước; có đề xuất danh sách cho §4.1 / 4.2 / 4.3).
- Kiểm thử: không áp dụng.

## Kết luận 5 câu
1. Login ẩn: KHÔNG cần dán code. `claude auth login` dựng listener localhost, tự mở trình duyệt, tự nhận callback; đọc stdin theo dòng chỉ là đường phụ. Rơi vào chế độ chỉ dán code khi stdin/stdout là TTY và listener chết; không TTY mà listener chết thì báo lỗi "Couldn't start the local listener". Stdin null không làm huỷ. URL CLI in ra là URL manual (có code), không phải URL localhost. Chắc chắn: cao (đọc code trong binary, chưa chạy thật). Còn có đường `CLAUDE_CODE_OAUTH_REFRESH_TOKEN` + `CLAUDE_CODE_OAUTH_SCOPES`.
2. `.claude.json` có 91 key cấp 1; phân loại đủ trong findings. Loại: `oauthAccount`, `userID`, `machineID`, `hasAvailableSubscription`, mọi `cached*`/`*Cache*`, `groveConfigCache`, `passesEligibilityCache`, `overageCreditGrantCache`, `modelAccessCache`, `orgModelDefaultCache`, `metricsStatusCacheByPrincipal`, `penguinModeOrgEnabled`, `managedSettingsNoticeSeenOrg`, `feedbackSurveyState`... Regex trong PLAN bỏ sót nhiều key. Chắc chắn: trung bình-cao.
3. `channels/` (chứa .env bot) riêng; `daemon/` + `daemon.lock` riêng bắt buộc (khoá/pid theo config dir); `chrome/` riêng; `remote-settings.json*`, `policy-limits.json*` riêng (theo org, có chữ ký); `session-env/` chung (bundle xếp cùng nhóm skills/agents), `jobs/` (pins.json) chung, `state/` chung. `.device-keys.json` luôn ở `~/.claude`, không theo CONFIG_DIR. Chắc chắn: cao với daemon/policy/remote/session-env, trung bình-cao còn lại.
4. Codex: sqlite riêng + `sessions/` chung dùng được. Home mới tự dựng sqlite và backfill từ `sessions/` (583 dòng sau 15 s, chưa xong sau 45 s với 1266 rollout). `codex exec resume <id> ping` tìm thấy thread (thread id giữ nguyên), lỗi 401 chỉ ở bước gọi API; id giả báo `no rollout found for thread id`. `codex resume` TUI cần TTY nên không test được. Resume giải nén `.jsonl.zst` thành `.jsonl` tại chỗ. Chắc chắn: trung bình (ca "backfill chưa xong + resume ngay" chưa chứng minh).
5. `claude auth status --json` home rỗng: exit 1 nhưng vẫn in JSON (`loggedIn:false`, `authMethod:"none"`, `apiProvider`, `analyticsDisabled`, `projectsDirectory`, `configDirectory`, `loginExpiresAt:null`, `consoleProfileSignInOffered:true`), 313-360 ms, và tạo `.claude.json` + `backups/` trong home. `codex login status` home rỗng: exit 1, chữ `Not logged in`, 170 ms, không tạo file. Chắc chắn: cao.

## Đề xuất sửa PLAN (chi tiết ở findings)
- §4.1: giữ riêng cho `daemon/`, `daemon.lock`, `daemon.status.json`, `channels/`, `chrome/`, `policy-limits.json*`, `remote-settings.json*`, `backups/`, `cache/`...; chung (junction) `session-env/`, `jobs/`, `state/`; xoá dòng "mục không chắc"; file gốc lạ thì riêng.
- §4.3: danh sách key loại ở findings; đồng bộ theo allowlist, key lạ giữ nguyên từng home (thay cho regex một mình).
- §4.2: giữ (a); thêm vào Riêng: `.codex-global-state.*`, `.codex-provisioning-*.guard`, `chrome-native-hosts-v2.json`, `secrets/`, `process_manager/`, `node_repl/`, `browser/`, `computer-use/`, `*-locks/`, `sandbox.*.log`, `cache/`, `packages/`...; khởi tạo nền sqlite khi tạo account; core đọc rollout phải chịu cả `.jsonl.zst` và `.jsonl`.
- Login: spawn ẩn + deadline chờ + nút huỷ (kill cây process), fallback pane TTY; đọc `auth status --json` bất kể exit code.

## Ngoài phạm vi cần main xử lý
- Cập nhật `docs/claude-code-integration.md`, `docs/codex-integration.md` và PLAN theo findings (main gộp).
- Cần 1 lần test tay có chủ nhân: login thật `--claudeai` với CLAUDE_CONFIG_DIR tạm (xem trình duyệt mặc định, callback localhost), và `codex resume` TUI trên home mới khi backfill chưa xong.
- Chưa xác minh: biến `BROWSER` có ảnh hưởng cách CLI mở trình duyệt hay không.
