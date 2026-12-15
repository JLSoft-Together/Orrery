# mac: app macOS native SwiftUI (`apps/mac`, khung sớm)

Khung app native mac theo wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`). Cấu trúc theo SPEC-06 §1 (AppKit lifecycle + `NSHostingView`, package `OrreryKit` feature + tầng, XcodeGen, macOS 15, Swift 6 strict). Kit / token: `mac-kit.md`. Report: `.planning/native-ui/wp/MAC-SKELETON-report.md`.

## Đường vào

- `cd apps/mac && xcodegen generate`; build + test: `xcodebuild -project Orrery.xcodeproj -scheme Orrery -configuration Debug -jobs 4 -derivedDataPath build/DD -skipPackagePluginValidation build test`.
- Luật: `node scripts/mac-arch-check.mjs` (file ≤ 400 dòng, model ≤ 300, không comment, `Feature*` / `Router` không style thô).
- Env: `ORRERY_SOURCE=fixture` (máy ghép, câu hỏi, git / file mẫu), `ORRERY_PEERS=fixture`, `ORRERY_DEV_CORE_URL`, `ORRERY_THEME`; Debug: `ORRERY_SNAPSHOT_DIR` / `_THEMES` / `_SCENES` (`workspace,inbox,jump,palette,newSession,changes,comments,confirm,worktree,files,settings,settingsShortcuts,settingsHelp`) / `_QUIT`, `ORRERY_DEMO_LAYOUT=1`, `ORRERY_DEMO_ROOT` / `_FILE` / `_QUERY` (`AppShell/DebugSnapshot.swift`).

## Target và file chính

| Path | Vai trò |
|---|---|
| `OrreryBridge/SessionSource.swift`, `DevCoreSource.swift`, `MonitorEvent.swift`, `MonitorState.swift`, `MonitorStore.swift` | nguồn WS dev / fixture, reducer thuần, store + cache snapshot |
| `OrreryBridge/Machines.swift` | `MachineInfo`, `PeerRole`, `PendingQuestion`, `AnswerSink`, `MachineHub`, `SessionRef` |
| `OrreryBridge/Prefs.swift` | key pref chung (`Prefs.launchAgent`, `launchModel(agent)`, `terminalFontSize`, `language`, `notifications`), `LaunchAgent` + `models` + `command(model:)`, `AgentCommand.isSafe` / `codexReview` |
| `OrreryBridge/Git/` | protocol `GitSource`: đọc (status có `stageState`, diff theo `GitDiffSide` unstaged / staged, worktrees, branches) + ghi (stage, unstage, apply hunk stage / unstage / discard, discard file, commit, switch, worktree add; extension mặc định ném `unavailable`). `ProcessGitSource` đọc, `ProcessGitWrite.swift` ghi (`writeCommands` tách khỏi `readCommands`, chạy từ top-level, stderr -> `GitError.rejected`, commit 60s, worktree 130s). `GitPatch.swift`: `DiffPatch` (header + hunk -> patch cho `git apply`), `GitRefName` (kiểm tên branch, `worktreePath` = `<repo>-wt/<branch>`). `SampleGitSource` có state trong bộ nhớ. `GitParse`, `DiffParse` (row có `hunk`), `WorktreeTable` + `WorktreeIndex` |
| `OrreryBridge/PaneInput.swift` | `PaneInput` (`insert(text, into: PaneTarget)`), `PaneTarget` `.session` / `.tab`, `LoggingPaneInput` (stub ghi log), `RecordingPaneInput` (test) |
| `OrreryBridge/Files/FileSource.swift` | `FileSource` (list, read có limit), `LocalFileSource` (nền, bỏ `.git`), `SampleFileSource`, `FileSort.classify` (binary / quá lớn); `LoadPhase` / `LoadFailure` dùng chung |
| `FeatureRail/` | `RailTree.build(worktrees:)`: `git worktree list` thắng luật path; `WorktreeResolver`, `RailFlatten`, `RailRow.model` (tag ẩn trước khi cắt title), `RailModel` |
| `FeatureWorkspace/` | `WorkspaceLayout` (tab session / shell / `changes` / `files`, `openTool` dedupe theo source + cwd), `ChatTimeline`, menu pane có Files / Changes |
| `FeatureInbox/` | card theo session; card xong có thay đổi (local): Xem diff, Review with Codex, Bỏ qua |
| `FeatureLaunch/` | `NewSessionModel` (máy, project, agent, model theo agent, `⌥M`; worktree mới: tên branch kiểm `GitRefName`, path `<repo>-wt/<branch>`, `prepare()` chạy `git worktree add` khi bấm Tạo, lỗi git hiện ở chân dialog), `NewSessionSheet` |
| `FeatureGit/` | `ChangesModel` (status, diff theo side, parse + state syntax nền, `hunkOfRow`), `ChangesActions.swift` (mọi lệnh ghi qua `write`, chỉ từ nút; discard file / hunk, switch khi dirty -> `GitConfirm`), `CommentsModel` + `DiffComments.swift` (O10: chọn dòng bằng gutter, Shift mở rộng, ghi chú lưu `ccm.mac.diffComments.v1.<repo>` max 100, stale theo snippet, prompt max 6000 ký tự, snippet 4 x 200, gửi chỉ khi bấm Send to agent, dán không Enter). View: `ChangesView` (toolbar branch menu, wrap, `ResizableSplit` id `changes`, `ConfirmCard`), `ChangesFileList` (stage / unstage từng file, commit box ⌘↩), `ChangesDiffPane` (Unstaged / Staged khi partial, nút hunk, ô ghi chú, `CommentCard`), `CommentBar` |
| `FeatureFiles/` | `FileTreeState` (lazy, max 20k dòng), `TextSearch` (max 5000), `FilesModel` (mở file ≤ 2 MB, state syntax tính nền cùng lúc tách dòng, tìm nền), `FilesView` (`ResizableSplit` id `files`, wrap chip) |
| `FeatureSettings/` | `SettingsModel` (`page` General / Shortcuts / Accounts / Help, theme, ngôn ngữ, cỡ chữ 10-22, agent mặc định, thông báo; `ShortcutEntry.all()` từ `CommandId`, `AboutInfo`), `SettingsView` (nav trái) + `SettingsPages` (Shortcuts chỉ xem, Accounts placeholder, Help / About + license) |
| `FeatureNotify/` | `NotifyTracker` (chỉ chuyển trạng thái sang waiting / error / done có diff, lần đầu chỉ ghi mốc), `NotifyPolicy` (max 3 / phút / project, phần bị giữ gộp vào thông báo sau; kind `security` = xin quyền (waitingFor có `permission` hoặc câu hỏi kind permission) bỏ qua giới hạn và gom: id riêng mỗi lần, thread `security`, time-sensitive), `Notifier`, `UserNotificationPoster` (id `session:<máy>/<id>`, thread `project:<path>`, nút Mở pane; thông báo xong có diff (local) thêm nút Xem thay đổi) |
| `FeatureTerminal/TerminalRegistry.swift` | `LocalProcessTerminalView` theo tab, `args(command:shell:)` qua `AgentCommand.isSafe`, `fontSize` áp cả terminal đang mở, `paste(text, tabId)` qua `pasteText` của SwiftTerm (bracketed khi app bật), `pasteClean` bỏ ESC + newline cuối |
| `Router/AppModel.swift` (+ `+Machines`, `+Palette`, `+Tools`, `+Debug`, `WorkspacePaneInput`) | `paneInput` (tab agent của mình -> dán thật, session -> `LoggingPaneInput`), `commentTargets(repo:)` (tab claude / codex + session cùng project root), `changesContext`, `showHelp`, header pane có `changes` (chip Xem thay đổi, chỉ khi bấm);  1 chỗ chạy `CommandId`; `openTool`, `viewDiff`, `reviewWithCodex`, model theo tab cho Changes / Files, `notifyInputs`, `languageRevision` |
| `AppShell/` | `AppController` (cửa sổ, notifier, focus -> worktree refresh, đổi ngôn ngữ dựng lại menu / toolbar), `TitleToolbar` (`NSToolbarItem` ⌘K / ⌘J bấm được), `SettingsWindow`, `MainMenu`, `DebugSnapshot` |

## Bất biến

- Feature không import feature khác; `Router` ghép.
- Không network / git chặn khung đầu: cache snapshot trước; git, file, worktree chạy nền.
- Git ghi chỉ qua method ghi của `GitSource`, chỉ gọi từ nút chủ nhân bấm; load / chọn / đổi side không ghi (test `testReadingNeverWrites`). Discard file / hunk và switch khi còn thay đổi phải qua `ConfirmCard`.
- O10: ghi chú diff chỉ dán vào pane khi bấm Send to agent, không bao giờ Enter.
- Không tự mở Changes / file khi session xong lượt: chỉ chip Xem thay đổi (N) ở header pane, card Inbox, nút thông báo.
- Syntax: tokenizer nhẹ, state nhiều dòng tính nền 1 lần, tô màu từng dòng khi hiện (LazyVStack); dòng > 4000 byte không tô.
- Ngoại lệ 9: `codex review --uncommitted` chỉ mở khi chủ nhân bấm (card Inbox hoặc ChangesView), tab terminal riêng.
- Không tự trả lời (ngoại lệ 6): Inbox `answer` chỉ từ nút; thông báo không có nút trả lời.
- Thông báo chỉ khi app chạy nền + bật trong Settings; fixture / snapshot không đăng ký.
- Lệnh mới: `CommandId` + `cmd.<id>` + nhánh `AppModel.perform`. `⌘K` lệnh, `⌘J` nhảy, `⌘N` session mới, `⌘I` Cần bạn, `⇧⌘E` Files, `⇧⌘G` Changes, `⌘,` Settings, `⌥⌘B` ẩn / hiện panel trái (Files, Changes).
- Máy ghép: terminal / diff / file chưa có (EmptyState hoặc ẩn nút).
