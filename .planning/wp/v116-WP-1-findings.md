# v116-WP-1 findings: xác minh CLI cho Accounts

Máy: Windows 11, Claude Code 2.1.332 (`claude.exe` 384 MB, bundle Bun, grep được bằng `rg -a`), Codex 0.169.0 (node wrapper + native). Ngày 07/12/2026.
Không in giá trị bí mật. Không chạy login. Không đổi `~/.claude`, `~/.codex` (đã kiểm: `sessions/` vẫn 1266 file). Thư mục tạm `%TEMP%\v116wp1` đã dọn (gỡ junction bằng `cmd /c rmdir` trước).

## Q1. Login ẩn có cần dán code không?

**Kết luận: KHÔNG cần dán code ở luồng bình thường, kể cả không TTY.** CLI mở listener localhost nhận callback, tự mở trình duyệt, tự nhận code. Dán code chỉ là đường phụ.
Mức chắc chắn: **cao** (đọc code hàm `authLogin` + class OAuth trong binary; chưa chạy thật theo luật).

Bằng chứng (chuỗi trong bundle, `rg -a -U`):
- Class OAuth `startOAuthFlow`: `this.authCodeListener = new A; o = await this.authCodeListener.start()` (listener HTTP localhost, `port: o`), tạo 2 URL: `f = url isManual:true` và `g = url isManual:false` (redirect về localhost). Mở trình duyệt bằng `await $l(g)` (URL localhost). Có `useManualRedirect: !v` khi đổi code lấy token, `v = hasPendingResponse` (đã nhận callback tự động).
- Listener không dựng được: `catch(h){ ... if(!r?.onCallbackListenerUnavailable || EMFILE/ENFILE) throw new oFo(h); r.onCallbackListenerUnavailable() }`; `oFo` = "Couldn't start the local listener that receives the browser sign-in. Try again."
- Handler `claude auth login` (`async function $t({email,sso,console,claudeai,...})`): 
  - `onCallbackListenerUnavailable` chỉ được truyền khi `process.stdin.isTTY` (`...process.stdin.isTTY&&{onCallbackListenerUnavailable:()=>{w=!0}}`). `w` = chế độ chỉ dán code.
  - Không có TTY và listener chết: ném lỗi `oFo`, không rơi sang dán code.
  - Ở chế độ thường in: `Opening browser to sign in…` + `If the browser didn't open, visit:\n<URL>` + prompt `Paste code here if prompted > `. URL in ra là URL **manual** (trang hiện code), không phải URL localhost; người dùng mở URL này thì phải dán code.
  - Chế độ `w` (TTY + listener chết) in: "The browser can't return the sign-in to Claude Code automatically. After you sign in, paste the code shown." + `Paste code here > `.
  - Đọc stdin bằng readline theo từng dòng (`r.on("line")` -> `handleManualAuthCodeInput`) kể cả khi không TTY. Stdin đóng (null): `r.once("close")` chỉ reject khi `(w || E)` với `E = stdin.isTTY && stdout.isTTY`; không TTY thì `w` và `E` đều false nên **không bị huỷ**, vẫn chờ callback.
- Còn có đường khác: biến `CLAUDE_CODE_OAUTH_REFRESH_TOKEN` + `CLAUDE_CODE_OAUTH_SCOPES` (bắt buộc đi cùng) cho `claude auth login` đổi refresh token thành login, không mở trình duyệt, in `Login successful.` (dành cho máy không UI; Orrery không dùng được nếu chưa có refresh token).
- `--claudeai` / `--console` / `--sso` / `--email <email>` có trong help; `--gateway-json` ẩn.
- Thoát: in `Login successful.` rồi `process.exit(0)`; lỗi in `Couldn't log in: ...`, exit 1. Credentials ghi vào `<CLAUDE_CONFIG_DIR>/.credentials.json` (hàm trả `storagePath` = `join(configDir, ".credentials.json")`).

Hệ quả cho PLAN: spawn `claude auth login --claudeai` ẩn (no window, stdin null) với `CLAUDE_CONFIG_DIR=H`, chờ exit code 0 + dòng `Login successful.` (deadline chờ ví dụ 5 phút, kill khi huỷ). Trình duyệt mở bằng trình duyệt mặc định của hệ thống (không có cờ chọn profile, chưa xác minh `BROWSER` env). Nếu Orrery muốn tự mở URL thì dùng URL **localhost** (CLI không in ra), nên không khả thi: để CLI tự mở. Phương án dự phòng: pane terminal chạy `claude auth login` có TTY để user dán code.
Chưa xác minh bằng chạy thật: hành vi khi trình duyệt mặc định không chấp nhận callback localhost (tường lửa). Cần test tay 1 lần ở đợt triển khai (chủ nhân đăng nhập thật).

## Q2. Key cấp 1 của `.claude.json` (91 key, không in giá trị)

Parser thô theo token (không dùng JSON.parse để chịu key trùng trong `projects`). Danh sách key thật:

**Định danh theo account (loại khỏi đồng bộ, luôn riêng)**
`oauthAccount`, `userID`, `machineID`, `hasAvailableSubscription`, `subscriptionNoticeCount`, `claudeCodeFirstTokenDate`, `firstStartTime`, `managedSettingsNoticeSeenOrg`, `penguinModeOrgEnabled`

**Cache / trạng thái theo account hoặc org (loại)**
`cachedGrowthBookFeatures`, `cachedGrowthBookFeaturesAt`, `cachedFeatureFlags`, `cachedFeatureFlagsAt`, `cachedExperimentFeatures`, `cachedExperimentData`, `groveConfigCache`, `passesEligibilityCache`, `overageCreditGrantCache`, `cachedExtraUsageDisabledReason`, `clientDataCacheSlots`, `additionalModelOptionsCache`, `additionalModelOptionsAnsweredAt`, `additionalModelCostsCache`, `modelAccessCache`, `orgModelDefaultCache`, `autoCompactWindowsCache`, `metricsStatusCacheByPrincipal`, `cachedArtifactRoster`, `passesUpsellSeenCount`, `hasVisitedPasses`, `passesLastSeenRemaining`, `remoteControlUpsellSeenCount`, `feedbackSurveyState`, `cachedChromeExtensionInstalled`, `claudeAiMcpEverConnected`, `mcpNeedsAuthNoticed`, `fable51OrgPickMoveDone`

Regex đề xuất trong PLAN (`cache|statsig|growthbook|subscription|eligib|grove|overage|passes|clientData`) bắt được phần lớn nhưng **thiếu**: `userID`, `machineID`, `oauthAccount` (đã liệt kê riêng), `modelAccess`, `orgModelDefault`, `additionalModel*` (có "Cache" nên bắt được trừ `additionalModelOptionsAnsweredAt`), `metricsStatusCacheByPrincipal` (bắt được), `feedbackSurveyState`, `penguinModeOrgEnabled`, `managedSettingsNoticeSeenOrg`, `claudeAiMcpEverConnected`, `mcpNeedsAuthNoticed`, `hasAvailableSubscription` (bắt được bởi "subscription"), `fable51OrgPickMoveDone`, `firstStartTime`, `claudeCodeFirstTokenDate`, `*UpsellSeenCount`.
=> Nên đổi sang **danh sách tên chính xác + regex** (`/cache|growthbook|featureflags|eligib|grove|overage|passes|clientdata|subscription|org|account|machine|userid|oauth|upsell|survey|modelaccess|additionalmodel/i`), và quan trọng hơn: **mặc định "chung" chỉ cho allowlist**, mọi key lạ thì riêng (an toàn hơn), xem Đề xuất.

**Chung (đồng bộ 3 bên)**
- Dữ liệu dự án / cấu hình người dùng: `projects` (gộp theo key con), `mcpServers` (gộp theo key con), `githubRepoPaths`, `skillUsage`, `pluginUsage`, `pluginUsageLspGraceAppliedIds`, `agentLastUsed`, `lastPlanModeUse`, `claudeCodeHints`, `lspRecommendationIgnoredCount`, `codeReviewLastEffort`, `autoModeEnvSetup`, `hasResetAutoModeOptInForDefaultOffer`, `autoPermissionsNotificationCount`, `chromeExtension`, `claudeInChromeDefaultEnabled`, `hasCompletedClaudeInChromeOnboarding`, `gitForWindowsLauncher`, `installMethod`
- UI / onboarding: `hasCompletedOnboarding`, `lastOnboardingVersion`, `theme`-kiểu (`showExpandedTodos`, `showSpinnerTree`, `hasSeenTasksHint`, `tipsHistory`, `tipsHistoryByCommand`, `tipLifetimeShownCounts`, `promptQueueUseCount`, `hasIdeOnboardingBeenShown`, `ideHintShownCount`, `effortCalloutV2Dismissed`, `unpin*LaunchEffort` (3 key), `hasUsedAgentsFleet`, `hasOpenedAgentsView`, `hasUsedBackslashReturn`, `hasSeenAutoDefaultNotice`, `remoteDialogSeen`, `fullscreenUpsellSeenCount`, `announcementImpressions`, `seenNotifications`, `lastShownEmergencyTip`, `lastReleaseNotesSeen`, `closedIssuesLastChecked`)
- Bookkeeping máy / bản cài (theo máy, chung giữa account cùng máy): `numStartups`, `autoUpdates`, `autoUpdatesProtectedForNative`, `changelogLastFetched`, `migrationVersion`, `officialMarketplaceAutoInstallAttempted`, `officialMarketplaceAutoInstalled`, `opusProMigrationComplete`, `sonnet1m45MigrationComplete`

Ghi chú: các key onboarding / tips không quan trọng; đồng bộ chúng không gây hại nhưng cũng không cần. Rủi ro lớn nhất là key chứa định danh tổ chức (`*Org*`, `penguinModeOrgEnabled`, `managedSettingsNoticeSeenOrg`) và cache theo plan.
Bằng chứng thêm: `.claude.json` của home trống do `claude auth status --json` tạo ra (Q5) chỉ chứa key khởi tạo; `userID`/`oauthAccount` do CLI sinh ra khi đăng nhập. Mức chắc chắn phân loại: **trung bình-cao** (theo tên key; chưa đối chiếu từng key trong bundle).

## Q3. Thư mục trong `~/.claude`

| Mục | Nội dung thấy (chỉ tên) | Kết luận | Bằng chứng / chắc chắn |
|---|---|---|---|
| `channels/` | `discord/{.env, access.json, inbox/}` | **Riêng** (chứa `.env` bí mật bot; thuộc plugin channel, không phải Claude account nhưng không nên junction) | trong bundle chỉ thấy `channels` là trường manifest plugin; cao |
| `daemon/` | `attach-journal`, `dispatch/`, `pty-pids/`, `control.key`, `pipe.key` | **Riêng, bắt buộc** (socket / pid / khoá của supervisor theo config dir) | bundle: `daemon.lock` ở `rt()` = config dir, `HKt() = join(a(),"pty-pids")`, `D2() = join(rt(),"daemon.lock")`; cao |
| `daemon.lock`, `daemon.status.json` | supervisorPid, workers... | **Riêng** | cao |
| `chrome/` | `chrome-native-host.bat` (gọi `claude.exe --chrome-native-host`) | **Riêng** (script do CLI sinh, đăng ký native host ở trình duyệt; không chứa bí mật, an toàn nếu để mỗi home sinh lại) | trung bình |
| `session-env/` | 1048 thư mục theo session id | **Chung (junction)** | bundle liệt kê `session-env` cùng `skills`, `agents`, `commands`... trong tập "thư mục dùng chung kiểu config" `g=[commands,agents,output-styles,skills,workflows,routines,themes,rules,session-env,uploads,mcp-skill-archives,usage-data,mcp-discovery-cache]`; cao |
| `jobs/` | `pins.json` (object) | **Chung** | bundle: `Q() = join(Qq(),"pins.json")`, `Qq()` = jobs dir trong config dir; dữ liệu pin job theo người dùng không gắn account; trung bình-cao |
| `state/` | `mcp-discover-verdicts.json` | **Chung** (verdict MCP discover theo máy, không gắn account) | bundle: `w(rt(),"state","mcp-discover-verdicts.json")`; trung bình-cao |
| `remote-settings.json`, `.signature.json`, `.synced-at` | file rỗng key | **Riêng** (managed settings theo org/account, có chữ ký + `iat`) | bundle: `["remote-settings.json","policy-limits.json"].map(...signature-iat.json)`; cao |
| `policy-limits.json` (+ `.signature*`, `.stamp.json`) | keys: `restrictions, compliance_taints, monitoring_notice, defaults` | **Riêng** (theo org/plan) | bundle `TUs="policy-limits.json"` + các lý do `token_no_organization`, `account_not_member`; cao |
| `ide/`, `telemetry/`, `backups/`, `cache/`, `paste-cache/` | `cache/`: `model-catalog`, `changelog.md`, `my-closed-issues.json`; `backups/`: `.claude.json.backup.<ms>` | **Riêng** (backups chứa bản sao `.claude.json` có định danh) | cao |
| `.device-keys.json` | (không thấy trong `~/.claude` hiện tại) | CLI luôn đọc `homedir()/.claude/.device-keys.json`, **không theo `CLAUDE_CONFIG_DIR`**; không cần xử lý | bundle: `I6n(){return ot(Wn(),".claude",J$e)}`; cao |

Phát hiện thêm: `.caveman-active.<pid>.<ts>` (47 file rác, do hook caveman) khớp luật "mục bắt đầu bằng `.`" = riêng, nên không junction; `deepseek-setup/`, `context-mode/`, `homunculus/`, `metrics/`, `dist/`, `downloads/` là dữ liệu cài đặt / hook của chủ nhân: chung (junction) theo luật "mọi thư mục khác"; ngoại lệ có thể là `downloads/`, `metrics/` nhưng không bí mật.

## Q4. `codex resume` khi sqlite riêng

Mức chắc chắn: **trung bình** (không có TTY nên không chạy được TUI `codex resume`; kiểm bằng `codex exec resume`, và không dùng junction cho lần chạy có prompt để khỏi ghi vào `~/.codex`).

Lệnh đã chạy (CODEX_HOME tạm, không auth.json):
1. `codex resume <id>` không TTY: `Error: stdin is not a terminal`, exit 1 (TUI cần TTY; không kết luận được từ đây).
2. Home 1: junction `sessions/` -> `~/.codex/sessions` (1266 file, 6.3 GB, đa số `.jsonl.zst`). Chạy 15 giây rồi 30 giây: Codex tự tạo `state_5.sqlite`, `thread_history_1.sqlite`, `goals_1`, `logs_2`, `memories_1`, `queue_1` (+ wal/shm) **ngay lần chạy đầu**; bảng `backfill_state` có `status=running`, `threads` có **583 dòng sau 15 s, chưa xong sau 45 s** (backfill quét `sessions/` theo thứ tự đường dẫn, id mục tiêu (rollout 10/11) chưa vào bảng). Tức: sqlite riêng được **dựng lại từ `sessions/` chung** nhưng mất vài chục giây tới vài phút với kho lớn.
3. Home 2 (không junction): `sessions/2026/11/10/rollout-...-<id>.jsonl.zst` copy 1 file. `codex exec resume <id> ping`: **tìm thấy thread** (không báo "not found"), in header (`session id` mới của lượt chạy), rồi tới bước gọi model và lỗi `401 Unauthorized: Missing bearer or basic authentication` (nên chưa đăng nhập chỉ lộ ra ở lúc gọi API, không chặn việc mở thread). Sau lần resume: `threads` có đúng 1 dòng với **id gốc** (thread id giữ nguyên), rollout trong home này bị **giải nén thành `.jsonl`** (file `.zst` thành `.jsonl`).
4. `codex exec resume 11111111-2222-4333-8444-555555555555 ping`: `thread/resume failed: no rollout found for thread id ... (code -32600)`, exit 1. Đây là thông báo thật khi không có thread.
5. `codex exec resume` **có tồn tại** (`codex exec resume [SESSION_ID] [PROMPT]`, `--last`, `--all`; prompt `-` đọc stdin); không có prompt thì in `No prompt provided via stdin.` và exit 1. `codex resume` hỗ trợ session id (UUID) hoặc **thread name**.
6. Cảnh báo lặp mỗi lần chạy với CODEX_HOME dưới `%TEMP%`: `could not create PATH aliases: Refusing to create helper binaries under temporary dir` (chỉ vì tạm; home thật dưới `%LOCALAPPDATA%\orrery` hoặc tương tự thì không bị).

Hệ quả:
- Phương án (a) "sqlite riêng + `sessions/` chung" **dùng được**: resume theo id tìm rollout qua thư mục `sessions/` (thông báo lỗi nói "no rollout found", không phải "not in sqlite"), tuy chưa chứng minh được ca "backfill chưa xong + resume ngay" (cần TTY / chạy thật ở đợt triển khai).
- Chi phí lần đầu: mỗi home account mới backfill 1266 file (>45 s CPU/IO nền). Nên **chạy `codex exec` hoặc 1 lệnh khởi tạo nền khi tạo account** (cho sqlite dựng sẵn), không đợi lần đầu mở pane.
- Rủi ro: resume **giải nén `.jsonl.zst` -> `.jsonl`** tại chỗ trong `sessions/` (ở home 2 là thư mục riêng; qua junction sẽ thay đổi file dùng chung). Core Orrery đọc transcript Codex phải xử lý cả hai đuôi (nếu chưa).
- `session_index.jsonl` chỉ có 12 dòng (`id, thread_name, updated_at`): hardlink chung đúng như PLAN.

## Q5. Trạng thái khi home chưa đăng nhập

- `CLAUDE_CONFIG_DIR=<thư mục rỗng> claude auth status --json`: **exit 1**, stdout JSON:
  `loggedIn: false`, `authMethod: "none"`, `apiProvider: "firstParty"`, `analyticsDisabled: false`, `projectsDirectory`, `configDirectory`, `loginExpiresAt: null`, `consoleProfileSignInOffered: true` (không có `email`, `subscriptionType`).
  Thời gian: **360 ms** (lần 1), **313 ms** (lần 2). Phụ tác dụng: CLI tạo `.claude.json` và `backups/` trong home rỗng (vì vậy kiểm trạng thái không phải thao tác thuần đọc; chỉ chạy trên home của account, không chạy trên thư mục lạ).
- Đã đăng nhập (đã biết từ brief): thêm `email`, `subscriptionType`, `loginExpiresAt`...
- `CODEX_HOME=<thư mục rỗng> codex login status`: **exit 1**, in `Not logged in` (chữ, không JSON). Thời gian **170 ms**. stderr thêm cảnh báo PATH aliases nếu home dưới `%TEMP%`. Không tạo file nào trong home rỗng.

## Đề xuất sửa PLAN

### §4.1 Claude
- Thêm vào **Riêng**: `channels/` (đã có), `daemon/`, `daemon.lock`, `daemon.status.json` (đã có), `chrome/`, `ide/`, `cache/`, `telemetry/`, `backups/`, `paste-cache/`, `.device-keys.json` không cần.
- Chuyển sang **Chung (junction)**: `session-env/`, `jobs/`, `state/` (khớp PLAN hiện tại, giữ).
- `remote-settings.json*`, `policy-limits.json*` (kể cả `.signature.json`, `.signature-iat.json`, `.stamp.json`, `.synced-at`): giữ **Riêng**, ghi rõ vì theo org/account và có chữ ký.
- Dòng "Mục không chắc ... đợt 1 soát lại" xoá, thay bằng bảng Q3.
- Quy tắc mục lạ ở gốc `D`: file gốc không nằm trong bảng nào thì **riêng** (không link) để không rò định danh; thư mục lạ thì junction như PLAN (rủi ro thấp).

### §4.3 danh sách key loại khỏi đồng bộ `.claude.json` (chốt)
Loại (luôn riêng): `oauthAccount`, `userID`, `machineID`, `hasAvailableSubscription`, `subscriptionNoticeCount`, `claudeCodeFirstTokenDate`, `firstStartTime`, `managedSettingsNoticeSeenOrg`, `penguinModeOrgEnabled`, `claudeAiMcpEverConnected`, `mcpNeedsAuthNoticed`, `feedbackSurveyState`, `fable51OrgPickMoveDone`, `passesUpsellSeenCount`, `hasVisitedPasses`, `passesLastSeenRemaining`, `remoteControlUpsellSeenCount`, `cachedChromeExtensionInstalled`, `additionalModelOptionsAnsweredAt`, và mọi key khớp `/^cached|Cache(ByPrincipal)?$|growthbook|eligib|grove|overage|passes|clientData|modelAccess|orgModelDefault|additionalModel|autoCompactWindows/i`.
Đồng bộ (chung): `projects`, `mcpServers` (theo key con), `githubRepoPaths`, `skillUsage`, `pluginUsage`, `pluginUsageLspGraceAppliedIds`, `agentLastUsed`, `lastPlanModeUse`, `claudeCodeHints`, `chromeExtension`, `claudeInChromeDefaultEnabled`, `hasCompletedClaudeInChromeOnboarding`, `gitForWindowsLauncher`, `installMethod`, `hasCompletedOnboarding`, `lastOnboardingVersion`, và toàn bộ key UI / tips. Chốt cách an toàn: **đồng bộ theo allowlist** (danh sách "chung" ở trên), key lạ chưa biết thì giữ nguyên ở từng home (không đồng bộ).

### §4.2 Codex
- Q2 chốt (a) đúng: sqlite riêng, `sessions/` chung dùng được. Thêm: khởi tạo nền khi tạo account (`codex exec resume`-giả hoặc chạy lệnh nhẹ) để backfill xong sớm; ghi cảnh báo "mất 1 phút+ với kho 1000+ rollout".
- Thêm vào **Riêng** (thư mục / file thấy thật trong `~/.codex` 0.169.0): `.codex-global-state.json*`, `.codex-global-state.sqlite`, `.codex-provisioning-*.guard`, `chrome-native-hosts-v2.json`, `secrets/`, `.sandbox*` (đã có), `sandbox.*.log`, `process_manager/`, `node_repl/`, `browser/`, `computer-use/`, `app-server-control/`, `app-server-daemon/` (có `app-server-*`), `*-locks/` (`mcp-oauth-locks`, `project-metadata-locks`, `thread-writer-locks`), `tui-thread-reference-capabilities/`, `rollout-migrations/`, `ambient-suggestions/`, `packages/`, `vendor_imports/`, `visualizations/`, `pets/`, `code-review-plugin/`, `cache/`.
- `session_index.jsonl` / `history.jsonl` hardlink: giữ.
- Core đọc rollout Codex cần chịu cả `.jsonl.zst` lẫn `.jsonl` (resume giải nén tại chỗ).
- `codex login status` parse chữ: `Not logged in` (exit 1); đăng nhập rồi thì in chữ khác (đã biết); không có JSON.

### §4 phần login (Q1)
- Login ẩn bằng `claude auth login --claudeai` chạy được không TTY, không cần dán code; deadline chờ + nút huỷ (kill cây process); fallback pane terminal có TTY khi lỗi "Couldn't start the local listener".
- Trạng thái đăng nhập: `claude auth status --json` ~0.3 s, **exit 1 khi chưa login nhưng vẫn in JSON hợp lệ** (đọc stdout bất kể exit code); lệnh này ghi `.claude.json` + `backups/` vào home.
