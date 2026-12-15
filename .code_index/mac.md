# mac: app macOS native SwiftUI (`apps/mac`, khung sớm)

Khung app native mac theo wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`). Cấu trúc theo SPEC-06 §1 (AppKit lifecycle + `NSHostingView`, package `OrreryKit` feature + tầng, XcodeGen, macOS 15, Swift 6 strict). Kit / token: `mac-kit.md`. Report: `.planning/native-ui/wp/MAC-SKELETON-report.md`.

## Đường vào

- `cd apps/mac && xcodegen generate`; build + test: `xcodebuild -project Orrery.xcodeproj -scheme Orrery -configuration Debug -jobs 4 -derivedDataPath build/DD -skipPackagePluginValidation build test`.
- Luật: `node scripts/mac-arch-check.mjs` (file ≤ 400 dòng, model ≤ 300, không comment, `Feature*` / `Router` không style thô).
- Env: `ORRERY_SOURCE=fixture` (máy ghép, câu hỏi, git / file mẫu), `ORRERY_PEERS=fixture`, `ORRERY_DEV_CORE_URL`, `ORRERY_THEME`; Debug: `ORRERY_SNAPSHOT_DIR` / `_THEMES` / `_SCENES` (`workspace,inbox,jump,palette,newSession,changes,files,settings`) / `_QUIT`, `ORRERY_DEMO_LAYOUT=1`, `ORRERY_DEMO_ROOT` / `_FILE` / `_QUERY` (`AppShell/DebugSnapshot.swift`).

## Target và file chính

| Path | Vai trò |
|---|---|
| `OrreryBridge/SessionSource.swift`, `DevCoreSource.swift`, `MonitorEvent.swift`, `MonitorState.swift`, `MonitorStore.swift` | nguồn WS dev / fixture, reducer thuần, store + cache snapshot |
| `OrreryBridge/Machines.swift` | `MachineInfo`, `PeerRole`, `PendingQuestion`, `AnswerSink`, `MachineHub`, `SessionRef` |
| `OrreryBridge/Prefs.swift` | key pref chung (`Prefs.launchAgent`, `launchModel(agent)`, `terminalFontSize`, `language`, `notifications`), `LaunchAgent` + `models` + `command(model:)`, `AgentCommand.isSafe` / `codexReview` |
| `OrreryBridge/Git/` | protocol `GitSource` (status, diff, worktrees), `ProcessGitSource` (chỉ `status` / `diff` / `worktree list` / `rev-parse`, `GIT_OPTIONAL_LOCKS=0`, chạy nền, timeout 10s, diff từ top-level), `SampleGitSource`, `GitParse` (porcelain `-z`, worktree porcelain), `DiffParse`, `WorktreeTable` + `WorktreeIndex` (cache theo path, hỏi nền 1 lần, `refreshAll` khi app focus, cách 5s) |
| `OrreryBridge/Files/FileSource.swift` | `FileSource` (list, read có limit), `LocalFileSource` (nền, bỏ `.git`), `SampleFileSource`, `FileSort.classify` (binary / quá lớn); `LoadPhase` / `LoadFailure` dùng chung |
| `FeatureRail/` | `RailTree.build(worktrees:)`: `git worktree list` thắng luật path; `WorktreeResolver`, `RailFlatten`, `RailRow.model` (tag ẩn trước khi cắt title), `RailModel` |
| `FeatureWorkspace/` | `WorkspaceLayout` (tab session / shell / `changes` / `files`, `openTool` dedupe theo source + cwd), `ChatTimeline`, menu pane có Files / Changes |
| `FeatureInbox/` | card theo session; card xong có thay đổi (local): Xem diff, Review with Codex, Bỏ qua |
| `FeatureLaunch/` | `NewSessionModel` (máy, project, agent, model theo agent, `⌥M` đổi model), `NewSessionSheet` |
| `FeatureGit/` | `ChangesModel` (status, diff chọn file, parse nền, token chống trả lời cũ), `ChangesView` (list file + `CodeLines` 2 gutter, nút Review with Codex) |
| `FeatureFiles/` | `FileTreeState` (lazy, max 20k dòng), `TextSearch` (max 5000), `FilesModel` (mở file ≤ 2 MB, tìm nền, Enter / ↓ sau, ↑ trước, Esc xoá), `FilesView` |
| `FeatureSettings/` | `SettingsModel` (theme, ngôn ngữ, cỡ chữ terminal 10-22, agent mặc định = `Prefs.launchAgent`, bật thông báo), `SettingsView` |
| `FeatureNotify/` | `NotifyTracker` (chỉ chuyển trạng thái sang waiting / error / done có diff, lần đầu chỉ ghi mốc), `NotifyPolicy` (max 3 / phút / project, phần bị giữ gộp vào thông báo sau), `Notifier`, `UserNotificationPoster` (id `session:<máy>/<id>`, thread `project:<path>`, nút duy nhất Mở pane) |
| `FeatureTerminal/TerminalRegistry.swift` | `LocalProcessTerminalView` theo tab, `args(command:shell:)` qua `AgentCommand.isSafe`, `fontSize` áp cả terminal đang mở |
| `Router/AppModel.swift` (+ `+Machines`, `+Palette`, `+Tools`) | 1 chỗ chạy `CommandId`; `openTool`, `viewDiff`, `reviewWithCodex`, model theo tab cho Changes / Files, `notifyInputs`, `languageRevision` |
| `AppShell/` | `AppController` (cửa sổ, notifier, focus -> worktree refresh, đổi ngôn ngữ dựng lại menu / toolbar), `TitleToolbar` (`NSToolbarItem` ⌘K / ⌘J bấm được), `SettingsWindow`, `MainMenu`, `DebugSnapshot` |

## Bất biến

- Feature không import feature khác; `Router` ghép.
- Không network / git chặn khung đầu: cache snapshot trước; git, file, worktree chạy nền.
- Git chỉ đọc: không lệnh nào ghi repo (test `testOnlyReadOnlyGitCommands`).
- Ngoại lệ 9: `codex review --uncommitted` chỉ mở khi chủ nhân bấm (card Inbox hoặc ChangesView), tab terminal riêng.
- Không tự trả lời (ngoại lệ 6): Inbox `answer` chỉ từ nút; thông báo không có nút trả lời.
- Thông báo chỉ khi app chạy nền + bật trong Settings; fixture / snapshot không đăng ký.
- Lệnh mới: `CommandId` + `cmd.<id>` + nhánh `AppModel.perform`. `⌘K` lệnh, `⌘J` nhảy, `⌘N` session mới, `⌘I` Cần bạn, `⇧⌘E` Files, `⇧⌘G` Changes, `⌘,` Settings.
- Máy ghép: terminal / diff / file chưa có (EmptyState hoặc ẩn nút).
