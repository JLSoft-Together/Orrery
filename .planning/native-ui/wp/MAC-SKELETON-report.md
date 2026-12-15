# MAC-SKELETON: khung app macOS SwiftUI theo wireframe Orca (2026-12-15)

Nguồn: `.planning/native-ui/wireframe-orca/index.html` (4 màn, đã duyệt), `SPEC-06-mac-swiftui.md` §1 / §4 / §5.1, `SPEC-04-design-system.md` §1 / §5 / §6A, `.planning/PLAN-orca-ui.md`. Index: `.code_index/mac.md`.

## Đã làm

- `apps/mac`: `Package.swift` (package `OrreryKit`, swift-tools 6.0, macOS 15, Swift 6 strict) với target `OrreryBridge`, `OrreryUI`, `FeatureRail`, `FeatureWorkspace`, `FeatureTerminal`, `Router`, `AppShell` + 4 test target. `project.yml` XcodeGen: app `Orrery` bundle `dev.ccm.orrery.shell`, ký ad-hoc, không hardened runtime. App target chỉ `App/main.swift` + `App/AppDelegate.swift` (AppKit lifecycle, `NSHostingView`).
- Nguồn dữ liệu: protocol `SessionSource`; `DevCoreSource` (WS `/ws` của `orrery-core serve --dev`, snapshot + event tăng dần, lệch `seq` thì gửi `resync`, backoff 1/2/5/10/15 s); `FixtureSource` (mẫu giống wireframe). Reducer thuần `MonitorState` (patch `null` xoá field, event / status lạ không làm vỡ). Cache snapshot ở `Caches/<bundle>/monitor-snapshot-v1.json`: mở app hiện cache trước, WS nối nền.
- Kit `OrreryUI` (design system, tên theo SPEC-04 §5): token `Space` / `Radius` / `Size` / `IconSize` / `Elevation` 3 mức + flat / `Surface` / `TypeStyle` / `Tone`; widget `KitText`, `KitIcon` + `Icon`, `KitButton` (primary, secondary, ghost, danger), `IconButton`, `Chip`, `Tag`, `CountBadge`, `KeyHint`, `Meter`, `StatusIcon`, `StatusBadge`, `StatusDot`, `ListRow`, `SectionLabel`, `KitList`, `Panel`, `Hairline`, `Tab`, `TabStrip`, `Segmented`, `SplitDivider`, `PopoverCard`, `MenuButton`, `KitTextField`, `PromptBox`, `EmptyState`, `Shimmer`, `ShimmerRows`, `CommandPalette`. `CommandId` là 1 nguồn cho menu, palette, KeyHint. Feature chỉ ghép kit + token; `scripts/mac-arch-check.mjs` chặn style thô trong `Feature*` / `Router`.
- Theme: `orrery-light`, `orrery-dark`, `galaxy` (giá trị lấy từ `apps/web/src/themes.css`), đổi qua menu View > Theme, palette, nút Settings (tạm = theme kế), `⌘,`. Không gradient, không blur / material.
- Màn: rail cây máy > project > branch > session (status icon + chữ + màu, model tag, tuổi; subagent mở bằng chevron, fold lưu prefs), mục đầu Search / Cần bạn (đếm) / Tasks, chân Settings / Help; tab strip pill; workspace split (max 4 nhóm, seam 1 px kéo được, đôi click chia đều); pane header (máy / project / branch, StatusBadge, Terminal | Chat, `⌃.`, menu …); terminal SwiftTerm 1.99.6 chạy login shell ở cwd session (thiếu thì home), sống khi đổi tab; chat view dựng từ activity (prompt, tool gom nhóm, subagent, thẻ Cần bạn) + composer chỉ xem; command palette `⌘K`; empty state + shimmer; status bar (quota Claude / Codex, kết nối, RAM, terminal, session, máy).
- String Catalog en + vi (`OrreryUI/Resources/Localizable.xcstrings`, 92 khoá). Font code JetBrains Mono (woff2 có sẵn trong repo, 3 subset nối bằng cascade list, kèm OFL); chữ UI dùng font hệ thống như wireframe.
- Mượt: không chặn khung đầu (cache rồi WS), list dùng `LazyVStack` id ổn định, rail / chat tính ngoài `body`, kéo seam tắt animation, spinner tôn trọng Reduce Motion.
- `.gitignore`: `apps/mac/*.xcodeproj/`, `.build/`, `build/`, `DerivedData/`, `.swiftpm/`, `App/Info-*.plist`.

## Test

- `xcodebuild … -scheme Orrery -configuration Debug -jobs 4 build test`: BUILD + TEST SUCCEEDED, 36 test, 0 fail (OrreryBridgeTests 15, OrreryUITests 9, FeatureRailTests 5, FeatureWorkspaceTests 7). Gồm parse snapshot thật chụp từ serve dev + demo-fixture (`Tests/OrreryBridgeTests/Fixtures/dev-core-snapshot.json`, đã bỏ path máy), patch / gap / stale / direct, cache round trip, contrast chữ và status ≥ 4.5 / 3 cả 3 theme, catalog đủ en + vi, font bundle nạp được, shortcut không trùng, rail tree + fold, layout split / close / equalize, chat timeline.
- `node scripts/mac-arch-check.mjs`: 54 file, 0 vi phạm. `node scripts/index-check.mjs` sạch.
- Không có snapshot test ảnh (chưa thêm swift-snapshot-testing).

## Chạy thử

- Serve dev riêng: `orrery-core serve --dev`, `CCM_PORT=4417` (4317 đang là app Orrery thật của chủ nhân), `CCM_DATA_DIR` + `CLAUDE_CONFIG_DIR` tạm, `CCM_VERIFY_PROCESSES=0`, stdin giữ mở bằng `tail -f /dev/null |` (serve thoát khi stdin EOF); `node scripts/demo-fixture.mjs --root=<tạm>`. App nối `ORRERY_DEV_CORE_URL=ws://127.0.0.1:4417/ws`, status bar báo Live, rail hiện 5 session demo + subagent.
- Screenshot QA (chụp trong app bằng `cacheDisplay`, máy không cấp quyền Screen Recording cho `screencapture`): ở scratchpad phiên `mac-skeleton/mac-orrery-light.png`, `mac-orrery-dark.png`, `mac-galaxy.png`, không đưa vào repo. Đã dừng serve, fixture, app; xoá ảnh tạm, cache snapshot demo, pref theme.

## Lệch so với wireframe

1. Terminal: `cacheDisplay` không chụp lớp Metal của SwiftTerm; ảnh dark / galaxy thấy prompt, ảnh light thấy nền xám nhạt trong khung tối. Chưa kiểm bằng mắt trên màn thật.
2. Theme `orrery-light` giữ terminal tối (token `well` của theme web); wireframe vẽ terminal sáng.
3. Status color theo theme Orrery (working cam, waiting vàng), wireframe dùng xanh / cam.
4. Chưa có: hàng máy remote và role (O11), worktree tách khỏi branch, Inbox Cần bạn dạng màn riêng (màn 3; hiện chỉ nhảy tới session chờ đầu tiên), hộp chọn máy khi tạo session (màn 4), menu trả lời / nút trong khung câu hỏi, Jump palette `⌘J` riêng, sao Galaxy tĩnh.
5. Chat: WS dev không có transcript, chỉ có activity (tên tool, ít khi có path); composer chỉ xem, chưa gửi (gửi cần ngoại lệ core principle + FFI).
6. Terminal pane của session là shell mới ở cwd session, không gắn PTY thật của agent.
7. Titlebar dùng titlebar hệ thống (C9) + chip `⌘K` / `⌃.` bên phải; wireframe ghi `Ctrl+K` / `Ctrl+J`.
8. Phím mũi tên trong palette có thể bị `TextField` nuốt (Enter chạy mục đầu được); chưa kiểm tay.

## Chuyển sang FFI

1. Thêm target `OrreryFFI` (Swift 5 mode, mã UniFFI sinh) + `Frameworks/OrreryCore.xcframework` + pre-build `scripts/mac-core.mjs` theo SPEC-06 §1.3 / §1.4.
2. Viết `FfiSource: SessionSource` (hoặc thay `MonitorStore.apply` bằng `FrameDto` của SPEC-02 B4): `VmObserver.onFrame` -> `AsyncStream`, lệch rev gọi `vm.resync()`. `MonitorState` / `MonitorWire` khi đó chỉ còn cho test hoặc bỏ.
3. `SourceFactory.make` chọn FFI; `DevCoreSource` giữ cho `ORRERY_SOURCE=dev`.
4. Terminal: `TerminalRegistry` đổi từ `LocalProcessTerminalView` sang `TerminalView` + `TermHubFfi` (byte qua C ABI `orrery_term_*`, SPEC-06 §2.5), pane session gắn PTY thật.
5. i18n: SPEC-06 chọn bảng i18n từ Rust (`i18n_table`); String Catalog hiện tại là tạm, `L.s` là chỗ đổi duy nhất.
6. Theme: `Themes.swift` thay bằng `theme_resolve` / `themes.json` (SPEC-04 §1.8), giữ API `Palette` / `Tone` / `Surface`.
7. Menu: `MainMenu` đổi sang `menu_spec(locale)`; `CommandId` map sang id registry phím tắt.

## Round 2 (2026-12-15)

### Đã làm

1. Terminal theo theme: token `TerminalPalette` (nền, chữ, con trỏ, vùng chọn, 16 ANSI) nằm trong `Palette.terminal`. `orrery-light` có terminal sáng như wireframe (nền `#fbfbfc`, ANSI tối đọc được trên nền sáng); dark / galaxy giữ terminal tối. `TerminalRegistry` đọc token này, không còn `well` / `wellInk` rời.
2. Galaxy (đổi theo chủ nhân, bỏ mục sao): nền đen thuần `#000000` cho canvas, chrome, surface, sunken, terminal; `raised` `#0b0b0e` cho popover / dialog; hairline nâng lên alpha 0.11 / 0.18 để còn thấy seam. Không sao, không trang trí. Chữ ink / ink2 trên raised ≥ 4.5:1 (có test).
3. Inbox "Cần bạn" (`FeatureInbox`): trang cấp app, mở từ hàng Cần bạn ở rail hoặc `⌘I`. Header có số đang chờ, lọc Tất cả / theo máy. Gom theo session (máy, role, project / branch, tên session). Card: xin quyền, câu hỏi (nút lựa chọn), đang chờ (chưa biết menu), lỗi, xong có thay đổi (số file +/-). Nút Mở pane, Bỏ qua.
   - Ngoại lệ 6, không tự trả lời: chỉ `InboxModel.answer` gọi `AnswerSink`, và chỉ chạy từ nút chủ nhân bấm. Chỉ nhận lựa chọn có trong card, 1 lần cho mỗi câu hỏi, cần máy online + role chat / full (bảng role SPEC-11 §3), câu hỏi hết hạn thì từ chối. Cập nhật state, lọc, bỏ qua không bao giờ gửi (có test đếm số lần gọi sink).
   - Chưa có pane input: local nối WS dev trả `unavailable`, card hiện "Chưa gửi, mở pane để trả lời ở đó". Fixture dùng `RecordingAnswerSink`.
4. Palette: `⌘J` jump palette riêng (session mọi máy kèm status icon màu, worktree, trang Cần bạn), `⌘K` chỉ còn lệnh + theme. Sửa phím mũi tên: `KitTextField` dựng trên `KeyField` (NSTextField, delegate `control(_:textView:doCommandBy:)` đổi `moveUp` / `moveDown` / trang / Enter / Esc thành `FieldKey`), nên field editor không nuốt mũi tên. `PaletteCursor` thuần (vòng đầu cuối, trang 8, clamp), list tự cuộn tới dòng chọn, hover đổi dòng chọn.
5. Cây rail: máy > project > worktree > session > subagent. `WorktreeResolver` gộp worktree về project: `<repo>-wt/<branch>` (cách core tạo), `.claude/worktrees/<tên>`, `.codex/worktrees/<hash>/<repo>` (gộp theo tên repo), file `.git` có `gitdir: …/.git/worktrees/…` (chỉ máy local, có cache). Worktree phụ có tag `worktree`, checkout chính đứng trước. Máy ghép (fixture: mac-mini LAN role full, win-pc relay offline role chat) có dot online / stale / offline + `RoleBadge`; máy offline gập mặc định. Id dòng máy ghép có tiền tố `<máy>|`, fold lưu `ccm.mac.rail.collapsed.v2`.
6. Session mới (`FeatureLaunch`, `⌘N`, menu File, palette): 1 dialog floating, chọn máy (local; máy ghép online role full chọn được nhưng nút Tạo khoá vì chưa có SPEC-11; offline / role view / chat mờ), project (menu từ cwd đang có), agent Claude / Codex / Shell (nhớ lựa chọn), chân dialog ghi "mở ở dạng terminal, ⌃. sang chat". Tạo = mở tab terminal ở cwd chạy `claude` / `codex` rồi về login shell (`-i -c "<cmd>; exec '<shell>' -l"`, chỉ nhận tên lệnh chữ / số / `-`). Enter tạo, Esc đóng.
7. Title bar gọn: cửa sổ `fullSizeContentView`, title ẩn, toolbar rỗng `.unifiedCompact` để đèn giao thông nằm giữa thanh; SwiftUI vẽ `TitleBarView` (chrome, hairline, title giữa, hint `⌘K lệnh` / `⌘J nhảy`). Cao và lề trái đo từ cửa sổ (`contentLayoutRect`, nút zoom), đo lại khi vào / ra full screen. Bỏ `NSTitlebarAccessoryViewController`.
8. Kit thêm: `Card(tint:)`, `CodeBlock`, `FilterChip`, `ToneChip`, `FlowRow`, `PageHeader`, `DialogCard`, `FieldGroup`, `OptionCard`, `MenuField`, `MachineDot`, `RoleBadge`, `KeyField` / `FieldKey`, `PaletteCursor`, `KitButton(key:)`, `TypeStyle.nsFont`, size `pageHead` / `dialog` / `option` / `radio` / `trafficLights`. Feature chỉ ghép kit + token.
9. Chuỗi: 58 khoá mới en + vi (147 khoá), bỏ `title.toggle`, `rail.machine.*`.

### Test

- `xcodebuild -project Orrery.xcodeproj -scheme Orrery -configuration Debug -jobs 4 -derivedDataPath build/DD -skipPackagePluginValidation build test`: BUILD + TEST SUCCEEDED, 63 test, 0 fail (7 bundle: OrreryBridge 15, OrreryUI 12, FeatureRail 12, FeatureWorkspace 7, FeatureInbox 8, FeatureLaunch 3, FeatureTerminal 3).
- Test mới: contrast terminal + ANSI cả 3 theme, terminal sáng theo theme, galaxy đen thuần; `FieldKey` từ selector, coordinator, mũi tên qua field editor thật của `NSTextField` trong `NSWindow`; `PaletteCursor`; cây worktree / máy ghép / fold máy offline / resolver 6 ca; Inbox thứ tự, role, không gửi khi không bấm, gửi 1 lần, lựa chọn lạ bị từ chối, câu hỏi hết hạn, `unavailable` cho thử lại, lọc + bỏ qua; session mới chọn máy / chặn / nhớ agent; args terminal.
- `node scripts/mac-arch-check.mjs`: 70 file, 0 vi phạm. `node scripts/index-check.mjs`: không lỗi ở file mac (7 lỗi còn lại là path `apps/shell` / term-core của agent khác).
- Chưa có snapshot test ảnh tự động (chưa thêm swift-snapshot-testing); QA ảnh bằng DebugSnapshot.

### Chạy thử

- Fixture: `ORRERY_SOURCE=fixture ORRERY_SNAPSHOT_SCENES=workspace,inbox,jump,newSession ORRERY_SNAPSHOT_THEMES=orrery-light,orrery-dark,galaxy ORRERY_DEMO_LAYOUT=1 ORRERY_SNAPSHOT_QUIT=1`, 12 ảnh.
- WS dev: `orrery-core serve --dev` cổng 4417 (data / config tạm, `CCM_VERIFY_PROCESSES=0`, `tail -f /dev/null |`), `demo-fixture.mjs --root=<tạm>` chạy trước serve (serve khởi động trước thì không watch được `sessions/`), app `ORRERY_PEERS=fixture`: nối Live 4 session demo + máy ghép mẫu. Đã dừng serve, fixture, `tail`, app; xoá data tạm; xoá pref theme.
- Đo pixel ảnh: title bar có đèn giao thông, galaxy đen thuần ở title / rail / canvas / status, viền pane terminal light là `#fbfbfc`. Lõi terminal là lớp Metal nên `cacheDisplay` không chụp được (giống round 1), chưa kiểm bằng mắt trên màn thật.

### Còn thiếu

1. Trả lời thật vào pane: cần pane input của core native (FFI / `TermHubFfi`); hiện local báo chưa gửi. Menu lựa chọn thật (`ws.menu`) chưa có ở WS dev, nên session local chỉ có card "Đang chờ bạn" + Mở pane; card có nút chỉ từ fixture.
2. Máy ghép: dữ liệu fixture; SPEC-11 (client Noise, `peers.json`, role từ máy kia) chưa nối. Tạo session / terminal bytes trên máy ghép chưa có (EmptyState trong pane).
3. Title bar: chip `⌘K` / `⌘J` chỉ hiển thị, bấm không mở (vùng titlebar thuộc AppKit); muốn bấm được thì chuyển thành `NSToolbarItem`.
4. Worktree từ `git worktree list` thật (pty `wt.list`) chưa dùng; resolver theo đường dẫn + file `.git`. Tạo worktree mới trong dialog (wireframe màn 4) chưa làm.
5. Model picker trong dialog (wireframe có `opus 4.7`, `Alt+M`) chưa làm; agent mở với model mặc định của CLI.
6. Gom thông báo, nút "Review with Codex", "Xem diff" trong card xong chưa làm (chỉ Mở pane / Bỏ qua).
7. Kiểm bằng mắt: hook giới hạn số ảnh đọc trong phiên, round này QA ảnh bằng đo pixel; cần chủ nhân xem 12 ảnh ở scratchpad.

## Round 3 (2026-12-15)

### Đã làm

1. Session mới: chọn model theo agent cạnh ô Agent như wireframe (Claude: mặc định CLI / opus / sonnet / haiku qua `--model`; Codex: mặc định / gpt-5-codex / gpt-5 qua `-m`; Shell không có model), `⌥M` đổi model, nhớ model theo từng agent (`ccm.mac.launch.model.v1.<agent>`). Lệnh dựng ở `LaunchAgent.command(model:)`, chỉ nhận model trong danh sách; `AgentCommand.isSafe` (token chữ / số / `-._`, cách 1 dấu cách) thay luật cũ của terminal.
2. Card xong có thay đổi (máy local): Xem diff (mở tab Changes), Review with Codex (mở tab terminal chạy `codex review --uncommitted` ở cwd session, chỉ khi chủ nhân bấm, ngoại lệ 9), Bỏ qua. Máy ghép giữ Mở pane + Bỏ qua. Tab Changes (`FeatureGit`): list file (chữ M / A / D / R / U / ! có tone + nhãn a11y) + diff unified chỉ đọc (`CodeLines` 2 gutter, nền xanh / đỏ theo token), đếm +/-, Làm mới, nút Review with Codex. Nguồn `GitSource`: `ProcessGitSource` chỉ chạy `status --porcelain=v1 -z`, `diff` (từ top-level repo, untracked dùng `--no-index`), `worktree list --porcelain`, `rev-parse --show-toplevel`; `GIT_OPTIONAL_LOCKS=0`, chạy nền, timeout 10s, diff max 4 MB, max 2000 file. Fixture dùng `SampleGitSource`.
3. Title bar: `⌘K lệnh` / `⌘J nhảy` là `NSToolbarItem` (view `TitleHint`) bấm được, hover có nền; dựng lại khi đổi ngôn ngữ.
4. Worktree từ `git worktree list --porcelain`: `WorktreeIndex` (OrreryBridge) hỏi nền 1 lần cho mỗi cwd local chưa biết, cache bảng `WorktreeTable` (tra theo path dài nhất), làm mới khi app được focus (cách nhau tối thiểu 5s). Rail dùng bảng này trước, luật path cũ là dự phòng.
5. Thông báo (`FeatureNotify`, O13): `NotifyTracker` chỉ báo khi chuyển sang Cần bạn / Lỗi / Xong có diff (lần đầu chỉ ghi mốc), `NotifyPolicy` max 3 thông báo / phút / project, phần bị giữ gộp thành "+N cập nhật khác" ở thông báo sau. `UNUserNotificationCenter`: id `session:<máy>/<id>` (mỗi session 1 thông báo, cái mới thay cái cũ), thread `project:<path>` (gom theo project), nút duy nhất Mở pane (mở cửa sổ + pane, chủ nhân bấm). Chỉ khi app chạy nền và bật trong Settings; xin quyền ở lần gửi đầu. Fixture / chế độ chụp ảnh không đăng ký.
6. Files (`FeatureFiles`, tab mở từ `⇧⌘E`, palette, menu pane): cây project lazy (mở thư mục mới đọc, max 20k dòng, ẩn `.git` / `.DS_Store`, thư mục trước, sắp xếp tự nhiên), viewer chỉ đọc mono (≤ 2 MB, nhận biết binary / quá lớn), tìm trong file (`FindBar`: không phân biệt hoa thường, max 5000 kết quả, "x / y", Enter / ↓ kế, ↑ trước, Esc xoá, tô kết quả + kết quả hiện tại, cuộn tới). List ảo hoá bằng `LazyVStack`; đọc / tách dòng / tìm chạy nền.
7. Settings (cửa sổ riêng, `⌘,`, nút Settings ở rail, menu app): theme, ngôn ngữ (Theo hệ thống / English / Tiếng Việt, đổi ngay: `L.language` đổi bundle `.lproj`, dựng lại root view, menu, toolbar), cỡ chữ terminal 10-22 (áp cả terminal đang mở), agent mặc định (cùng pref với dialog Session mới), bật / tắt thông báo. Pref `ccm.mac.lang.v1`, `ccm.mac.term.fontSize.v1`, `ccm.mac.notify.enabled.v1`. "Đổi theme kế" vẫn có trong menu / palette, bỏ phím tắt.
8. Snapshot test: swift-snapshot-testing 1.19.7 build sạch; `OrreryUISnapshotTests` chụp gallery kit + `CodeLines` cho 3 theme (6 ảnh gốc trong `Tests/OrreryUISnapshotTests/__Snapshots__/`), thêm đo pixel galaxy đen thuần.
9. Yêu cầu thêm của chủ nhân: thụt cây rail còn 1 token `Space.treeIndent` = 10 pt (cũ 14) cho mọi cấp máy > project > worktree > session > subagent; chevron nằm trong `Size.foldSlot`, hit cao bằng hàng; guide dọc thẳng tâm chevron cấp cha (`TreeMetrics`, trước lệch 6 pt). Tag model nằm ở slot `extra` của `ListRow`, tự ẩn trước khi title bị cắt (`TitleFirstLayout`), tuổi luôn giữ. Windows hiện đặt tên `Size::INDENT` (14); bên mac dùng `Space.treeIndent` theo đề xuất, cần agent Windows đổi cùng tên.
10. Kit thêm: `CodeLines` + `CodeLine`, `FindBar`, `TitleHint`, `KeyAction`, `KitToggle`, `KitStepper`, `SettingsRow`, `Tag(tone:mono:)`, `TreeMetrics`, icon mới, token `Space.treeIndent`, `Size.foldSlot` / `filesTree` / `changesList` / `gutter` / `codeRow` / `findField` / `settings` / `toolbarHint`. Feature chỉ ghép kit + token.
11. Chuỗi: 70 khoá mới en + vi (217 khoá).

### Test

- `xcodebuild … -skipPackagePluginValidation build test`: BUILD + TEST SUCCEEDED, 94 test, 0 fail (12 bundle, thêm FeatureGitTests, FeatureFilesTests, FeatureNotifyTests, OrreryUISnapshotTests).
- Test mới: parse status `-z` (rename, conflict, untracked, staged), worktree porcelain, diff rows + số dòng, `WorktreeTable` (path sâu nhất, merge), lệnh git chỉ đọc, `ProcessGitSource` trên repo tạm (kể cả gọi từ thư mục con), `WorktreeIndex` hỏi nền; lệnh launch + model + chặn lệnh lạ; `ChangesModel` (giữ file chọn khi làm mới, lỗi -> thông báo); cây file lazy (không đọc lại), mở + tìm (CRLF, nhiều kết quả / dòng, vòng trước / sau), binary / quá lớn, `LocalFileSource` thật; tracker / policy / gom / notifier tôn trọng Settings + foreground; Settings lưu + đổi ngôn ngữ đổi chuỗi; rail ưu tiên `git worktree list`; model picker vòng + nhớ theo agent; args terminal có model / review; `TreeMetrics`.
- `node scripts/mac-arch-check.mjs`: 97 file, 0 vi phạm. `node scripts/index-check.mjs`: không lỗi ở file mac (32 lỗi còn lại là path `apps/shell` của agent khác).

### Chạy thử

- Fixture 3 theme x 6 cảnh (workspace, inbox, newSession, changes, files, settings): 18 ảnh. Đo pixel: galaxy đen thuần 86-93 % ảnh, toolbar ⌘K / ⌘J có trong vùng title bar, tab Changes có nền diff xanh / đỏ, Files khác workspace 26 %.
- WS dev: `orrery-core serve --dev` cổng 4417 (data / config tạm, `CCM_VERIFY_PROCESSES=0`, `tail -f /dev/null |`) + `demo-fixture.mjs --root=<tạm>`; app `ORRERY_DEMO_ROOT=apps/mac`: Changes đọc git thật của repo (676 file), Files mở `Package.swift` tìm "target". Lần đầu diff rỗng vì path của `git status` tính từ top-level còn diff chạy ở thư mục con; đã sửa (diff chạy từ `rev-parse --show-toplevel`) + thêm test. Đã dừng serve, fixture, `tail`, app; cổng 4417 trống; xoá data tạm, pref theme / model.
- Không mở được ảnh để xem bằng mắt (hook giới hạn số ảnh đọc trong phiên); QA bằng đo pixel.

### Còn thiếu

1. Diff / Files / Review cho máy ghép: chưa có kênh (SPEC-11); nút ẩn, pane hiện EmptyState.
2. Ghi chú theo dòng trên diff gửi agent (O10), stage / commit, highlight cú pháp (tree-sitter ở Rust, SPEC-08a P6) chưa làm; viewer xuống dòng, không cuộn ngang.
3. Tạo worktree mới trong dialog Session mới (wireframe màn 4) chưa làm; `WorktreeIndex` chỉ đọc.
4. Thông báo: chưa có loại cảnh báo security (không gom); chưa kiểm hộp xin quyền thật trên máy (chế độ chụp tắt notifier). App ký ad-hoc, có thể cần bật tay trong System Settings.
5. Danh sách model là tĩnh theo alias CLI; chưa đọc `modelNames` từ core.
6. Settings chưa có Help, phím tắt tuỳ chỉnh, tài khoản (FTR-007).

## Round 4 (2026-12-15)

### Đã làm

1. Git ghi (SPEC-08a P7 phần nhỏ): `GitSource` thêm method ghi (stage / unstage file, apply hunk stage / unstage / discard, discard file, commit, switch branch, worktree add) và đọc (diff theo side Unstaged / Staged, branches). `ProcessGitWrite.swift` chạy git từ top-level repo ở luồng nền, không qua shell, path luôn sau `--`, stderr thành `GitError.rejected` hiện ở banner; commit timeout 60s, worktree 130s. Tab Changes: nút stage / unstage từng file (tag `partial` khi stage một phần), Stage hết / Bỏ stage hết, nút theo hunk (Stage hunk, Bỏ hunk khi xem Unstaged; Bỏ stage hunk khi xem Staged), chọn Unstaged / Staged khi file stage một phần, ô commit (⌘↩, placeholder "Commit vào <branch>"), menu branch ở toolbar. Mọi lệnh ghi chỉ chạy từ nút chủ nhân bấm. Bỏ thay đổi file / hunk và đổi branch khi còn thay đổi phải qua `ConfirmCard` (hunk có preview max 12 dòng).
2. Ghi chú theo dòng gửi agent (O10): bấm số dòng để chọn, Shift-bấm mở rộng, ô ghi chú ngay dưới dòng (Enter lưu, Esc huỷ), card ghi chú gắn dưới dòng cuối (xoá được, tag `cũ` khi snippet không còn trong diff). Thanh ghi chú: đếm, Xoá hết, Send to agent (1 đích thì nút, nhiều đích thì menu; đích = tab claude / codex của mình cùng project + session cùng project). Prompt: snippet max 4 dòng x 200 cột, tổng max 6000 ký tự, phần dư ghi "(N more notes not included)". Lưu theo repo `ccm.mac.diffComments.v1.<repo>`, max 100. Gửi qua `PaneInput` (OrreryBridge): tab của mình dán thật bằng `pasteText` của SwiftTerm (bracketed khi app bật, bỏ ESC và newline cuối, không bao giờ Enter); session của core dùng `LoggingPaneInput` (chỉ ghi log, thanh báo "chưa nối pane input"). Chỉ chạy khi bấm.
3. Syntax highlight nhẹ (không tree-sitter): `OrreryUI/Syntax/` cho swift, kotlin, rust, ts, js, json, markdown, yaml (keyword, string, comment, number, type, function, key; block comment / chuỗi `"""` / template ` nhiều dòng / fence markdown). State đầu mỗi dòng tính nền 1 lần lúc mở file / parse diff (2 MB < 3s trong test, thực tế nhanh hơn nhiều), tô màu từng dòng khi dòng hiện ra (LazyVStack), dòng > 4000 byte không tô. Màu `Palette.syntax` theo bộ xcode của web (light / dark), comment light chỉnh tối hơn để đạt ≥ 4.5:1 trên sunken và surface cả 3 theme (có test).
4. Worktree mới trong Session mới: toggle "Worktree mới" + ô tên branch (kiểm `GitRefName`: không `-` đầu, `..`, khoảng trắng, `.lock`, `HEAD`...), hiện path `<repo>-wt/<branch>` (`/` thành `-`, cách core tạo). Bấm Tạo mới chạy `git worktree add` (branch có sẵn thì checkout, chưa có thì `-b`), lỗi git hiện ở chân dialog, xong mở terminal agent ở worktree mới và làm mới bảng worktree.
5. Settings: nav trái 4 trang. General (như cũ), Phím tắt (chỉ xem, lấy từ `CommandId` + phím trong hộp thoại / pane; ghi rõ đổi phím làm sau), Account (placeholder Claude / Codex: "Máy này", nút Thêm khoá), Trợ giúp và giới thiệu (version, build, macOS, phím chính, license JetBrains Mono / SwiftTerm / snapshot-testing / Orca). Nút Help ở rail và menu Help mở thẳng trang này. Cửa sổ Settings 720 x 500.
6. Thông báo security: session chuyển sang waiting mà `waitingFor` có "permission" (hoặc câu hỏi kind permission) thành kind `security`: bỏ qua giới hạn 3 / phút / project, không gộp (id riêng mỗi lần, thread `security`), mức time-sensitive + âm thanh; vẫn chỉ nút Mở pane, vẫn tôn trọng bật / tắt trong Settings và chỉ khi app chạy nền.
7. Wrap / cuộn ngang: chip "Xuống dòng" ở toolbar Files và Changes, tắt thì dòng không xuống, cuộn ngang (nền tint vẫn phủ hết bề rộng), lưu `ccm.mac.code.wrap.v1` dùng chung.
8. Theo phản hồi chủ nhân giữa round: kit `ResizableSplit` + `SidebarToggle` (tên để Windows dùng lại): panel trái mặc định 220, min 160, max 45 % bề rộng, seam 1 px + `SplitDivider` (vùng kéo 8, double-click về mặc định), width và trạng thái ẩn lưu `ccm.mac.split.v1.<id>.*`, nút ẩn / hiện + `⌥⌘B`. Áp cho Changes (`changes`) và Files (`files`). Path dài: tên file + thư mục mờ cắt giữa, tooltip path đầy đủ (list file, header diff, header viewer).
9. Theo rule chủ nhân giữa round: không có chỗ nào tự mở Changes / file khi session xong lượt. Thêm chip "Xem thay đổi (N)" ở header pane của session local khi không còn working và có diff, chỉ mở khi bấm; thông báo xong có diff (máy local) thêm nút "Xem thay đổi" cạnh Mở pane; card Inbox giữ nút cũ.
10. Kit thêm: `ConfirmCard`, `InlineNote`, `KitTextArea`, `KitMenuButton`, `ResizableSplit`, `SidebarToggle`, `SplitMetrics`, `CodeLineStyle`, `CodeLines` có selection / `below`, `Shortcut.keyEquivalent`, icon mới, token `Size.settingsNav` / `textArea` / `commentField`. Feature chỉ ghép kit + token.
11. Chuỗi: 101 khoá mới en + vi (318 khoá). Không sửa `Package.swift`, `apps/core`, `apps/shell`, `apps/win`, `apps/android`.

### Test

- `xcodebuild -project Orrery.xcodeproj -scheme Orrery -configuration Debug -jobs 4 -derivedDataPath build/DD -skipPackagePluginValidation build test`: BUILD + TEST SUCCEEDED, 124 test, 0 fail (OrreryBridge 29, OrreryUI 26, Rail 14, Notify 11, Git 9, Inbox 8, Launch 7, Workspace 7, Files 5, Terminal 5, Snapshot 3).
- Test mới: git ghi trên repo tạm thật (stage 1 hunk -> partial, bỏ stage hunk, stage file, commit, discard untracked, worktree add, switch, tên `--orphan` bị chặn, branch thiếu báo lỗi git), tách hunk + patch, kiểm tên branch, parse branch / commit, lệnh ghi tách khỏi lệnh đọc; model Changes: đọc không bao giờ ghi, stage toggle + commit, discard file / hunk và switch cần xác nhận (huỷ thì không ghi), ghi chú chọn / mở rộng / lưu / persist / prompt / gửi 1 lần khi gọi send / không gửi khi rỗng, cap 6000 + stale; worktree trong dialog (tên sai, path, chỉ gọi git khi bật, lỗi git); security bypass + id riêng + vẫn theo Settings, nút Xem thay đổi chỉ cho local; trang Settings + list phím từ `CommandId`; paste không có newline cuối; syntax 8 test; `SplitMetrics`; snapshot mới `testSyntaxNotesAndConfirm` 3 theme.
- `node scripts/mac-arch-check.mjs`: 121 file, 0 vi phạm. `node scripts/index-check.mjs`: không lỗi ở file mac (2 lỗi còn lại ở `shell-disk.md` của agent khác).

### Chạy thử

- Fixture (`ORRERY_SOURCE=fixture`, cảnh mới `comments`, `confirm`, `worktree`, `settingsShortcuts`, `settingsHelp`; Files mở `SyntaxTokenizer.swift` tìm "spans"), galaxy + orrery-light. Ảnh ở `/private/tmp/claude-501/s/735000351143/scratchpad/mac-r4/`: 4 ảnh chính `mac-galaxy-comments.png`, `mac-orrery-light-confirm.png`, `mac-galaxy-files.png`, `mac-orrery-light-worktree.png` (thêm `mac-orrery-light-settingsShortcuts.png`).
- Đo pixel (hook chặn mở ảnh trong phiên): galaxy nền đen thuần chiếm phần lớn ảnh; màu keyword syntax có trong diff và file viewer cả 2 theme; ảnh confirm có scrim + nút danger; ảnh comments có nền tint diff + màu accent của dòng chọn / card ghi chú. Lần chạy đầu ảnh light-comments bị dính hộp xác nhận còn lại từ cảnh trước, đã sửa helper debug (huỷ xác nhận trước khi dựng cảnh) và chụp lại.
- Đã thoát app, không mở cổng nào; xoá pref theme và ghi chú fixture trong domain `dev.ccm.orrery.shell`.

### Còn thiếu

1. Gửi ghi chú vào session của core: cần pane input native (FFI / `TermHubFfi`); hiện chỉ tab agent do app mở là dán thật, session khác chỉ ghi log.
2. Hunk cho file untracked / conflict chưa có (chỉ stage cả file); chưa có split diff, word diff, sửa ghi chú, amend, huỷ commit đang chạy, secret guard trước commit, push / fetch / tạo branch rời.
3. Syntax: chưa có raw string Swift `#"..."#`, interpolation, block comment lồng nhau; state trong diff tính nối tiếp cả dòng cũ và mới (gần đúng).
4. Cuộn ngang: gutter cuộn theo code (chưa ghim).
5. Thông báo time-sensitive cần entitlement; app ký ad-hoc sẽ rơi về mức thường. Chưa kiểm hộp xin quyền thật.
6. Phím tắt chưa đổi được; Account chỉ là placeholder.
7. `⌥⌘B` dùng chung cho Files và Changes: nếu cả 2 đang hiện ở 2 nhóm thì chưa xác định panel nào nhận phím. Width lưu theo panel (app có 1 cửa sổ chính).
8. Kiểm bằng mắt: cần chủ nhân xem ảnh ở scratchpad.

## Round 5 (2026-12-15)

### Đã làm

1. Sửa kit theo chủ nhân (làm trước): nền dòng diff / file vuông, phủ hết bề ngang (gutter + code tới mép phải viewport, cả khi tắt wrap và dòng ngắn hơn hoặc dài hơn viewport: `CodeRowMetrics.rowWidth` = max(viewport, dòng rộng nhất)), radius 0, các dòng liền nhau không khe, gutter tint đậm hơn 1.6 lần; dòng chọn / có ghi chú / dòng tìm thấy cũng vuông full width. Nút: mọi control có bo (KitButton 4 kiểu, IconButton, Chip, Tag, Tab, Segmented, MenuButton, KitMenuButton, MenuField, KeyHint, FilterChip, ToneChip, TitleHint, dòng palette) dùng 1 shape cho fill + stroke + clip + contentShape + vòng focus (`KitShape` continuous, `.shapeChrome`), `.focusEffectDisabled()`, không bezel hệ thống. `Menu` của SwiftUI (macOS vẽ bezel riêng, gây 2 vạch dọc) thay bằng nút kit mở `NSMenu` (`KitMenu.pop`). Segmented chọn bằng pill trong, không còn vạch thẳng ở 2 đầu đoạn chọn. Ghi lại toàn bộ ảnh gốc snapshot.
2. Nguồn WS dev (`OrreryBridge`): reducer nhận `tool.span`, `toolSpans.data` (`SpanLog`, max 600 / session, so sánh theo revision cho nhẹ), `usage.reset` / `usage.updated` / `usage.scan` / `usage.roots`, `favorites.updated`; snapshot live thì tự gửi `toolSpans.get`. Lệnh gửi `ClientCommand`: `terminal.alias`, `terminal.dismiss`, `favorite.toggle` (optimistic alias và dismiss session ended). Thêm `processId`, `note`, `completedAt`, `contextPct`, forecast / plan / updatedAt của quota. Parse ISO nhanh `ISOFast` (trước đó formatter chiếm phần lớn thời gian derive).
3. Quỹ đạo (`FeatureOrbit`, rail "Quỹ đạo", `⇧⌘O`, menu View, palette): dòng tóm tắt "N đang chạy, M cần bạn, K lỗi" (icon + chữ + màu); bộ lọc chip Cần bạn / Đang chạy / Rảnh / Đã xong có đếm, lọc agent, lọc máy (khi có máy ghép), tìm bỏ dấu theo tên / project / branch / máy / model; grid (LazyVGrid) hoặc list (LazyVStack), gom theo trạng thái hoặc project (project có Cần bạn lên đầu); session ghim lên đầu, ended cuối; giữ thứ tự khi đang rê chuột trong danh sách (MON-008). Thẻ: provider, tên (bấm đúp đổi tên), tuổi, project / branch / model, dòng trạng thái (lý do chờ + thời gian chờ, tool + thời gian, hoặc file đang sửa / đọc từ `tool.span` mở), chấm subagent theo status (max 5 + số), meter context, nút Xem thay đổi (N) (local, chỉ khi bấm). Thẻ chờ / lỗi có viền + nền tint.
4. Chi tiết session (bấm thẻ, panel phải 440): tên + đổi tên inline, StatusBadge + lý do + thời gian, tag máy / project / branch / model / bắt đầu / context / diff; nút Mở pane, Xem thay đổi, Ghim, Dừng tiến trình (local, WS live, có pid, qua xác nhận), Bỏ khỏi danh sách (session ended). 3 tab: Timeline (lane agent chính + subagent theo cây, thanh thời gian vẽ Canvas + tick mỗi tool span, span lỗi đỏ, số lệnh, thời lượng, tool đang chạy), File (path từ span, Đang sửa trước Đang đọc, đếm), Hoạt động (span + activity, giờ:phút, agent, path, thời lượng / đang chạy, max 300). Mọi list ảo hoá.
5. Usage (`FeatureUsage`, `⇧⌘U`, menu View, palette): thẻ quota Claude / Codex chỉ hiện cửa sổ nguồn gửi (5h / 7 ngày: meter, %, icon + chữ mức Ổn / Cao / Sắp hết, reset sau + giờ, dự báo đầy chỉ khi có `forecast`, plan, cập nhật bao lâu trước; không có số thì ghi rõ chưa có). Token theo transcript: tổng (token, input, output, cache read, cache write, lượt trả lời), bảng theo project (gom theo `usage.roots`, tên lấy từ cwd đang biết, không đoán tên) và theo model; kỳ Hôm nay / 7 ngày / Tất cả (pref `ccm.mac.usage.period.v1`). Không hiện chi phí vì nguồn không gửi.
6. Rail P4.1: menu chuột phải session (Mở pane, Xem trong Quỹ đạo, Đổi tên, Ghim / Bỏ ghim, Gắn sao project, Xem thay đổi, Copy đường dẫn / id, Đóng pane (N) có xác nhận, Dừng tiến trình có xác nhận, Bỏ khỏi danh sách) và project (Gắn / bỏ sao, Files, Changes, Copy đường dẫn); ghim (`SessionPins`, `ccm.mac.pins.v1`, tự dọn session đã mất) lên đầu worktree + icon ghim; project có sao hiện icon sao; đổi tên inline ngay trên hàng (`AliasEdit` dùng chung với Quỹ đạo). Mục Tasks ở rail mở Quỹ đạo.
7. An toàn dừng tiến trình: SIGTERM chỉ khi chủ nhân bấm xác nhận, chỉ máy local, chỉ khi WS đang live (không dùng pid từ cache / stale), `ProcessGuard` chặn pid ≤ 1, pid của app và cha; fixture dùng `RecordingProcessControl` (không gửi tín hiệu thật).
8. Fixture: `ORRERY_FIXTURE_SCALE=30x6` (30 session x 6 agent, span + usage mẫu); fixture thường thêm span, usage, quota forecast, 1 session ended. Debug cảnh mới `orbit`, `orbitList`, `orbitProject`, `orbitDetail`, `rename`, `renameCommit`, `stopConfirm`, `usage`, ghi kèm `state-<cảnh>.txt`.
9. Kit thêm: `KitShape`, `ShapeChrome`, `ControlFace`, `ControlColors`, `KitMenu`, `MenuEntry(disabled:, destructive:, separatorBefore:)`, `kitContextMenu`, `StatusDots`, `TimelineTrack` / `TimelineSpec`, `StatBlock`, `KitGrid`, `InlineRenameField`, `Meter(width:)`, `Card(outline:, selected:, spacing:)`, `CodeRowMetrics`, `CodeRowProbe`, icon mới, token size. Feature chỉ ghép kit + token.
10. Chuỗi: 101 khoá mới en + vi (419 khoá), "Quỹ đạo" (en "Orbit"). `Package.swift` chỉ thêm 2 target `FeatureOrbit`, `FeatureUsage` + 2 test target + dep của `Router`; `project.yml` thêm 2 test target. Không sửa `apps/core`, `apps/shell`, `apps/win`, `apps/android`.

### Test

- `xcodebuild … -skipPackagePluginValidation build test`: BUILD + TEST SUCCEEDED, 158 test, 0 fail (thêm FeatureOrbitTests 11, FeatureUsageTests 5, `MonitorP4Tests` 12, `CodeRowWidthTests` 5, snapshot `testButtonStates`).
- Hiệu năng 30 x 6 (+ 20 span / agent): derive Quỹ đạo + rail khoảng 3 ms / lần (trước parse ISO nhanh: 56 ms); render `OrbitView` 1400 x 900 có panel chi tiết: lần đầu 15-18 ms, mỗi lần cập nhật p50 khoảng 5 ms, p95 khoảng 6 ms (test chặn p50 < 16.7, p95 < 33).
- `node scripts/mac-arch-check.mjs`: 143 file, 0 vi phạm. `node scripts/index-check.mjs`: 65 file, 0 lỗi (đã chuyển 3 dòng cũ của `_meta.md` sang archive cho dưới 8 KB).
- Kiểm nút bằng đo pixel: viền nút secondary là 1 nét theo shape, không có vạch thứ 2 ở 2 đầu.

### Chạy thử

- Fixture 2 theme (galaxy, orrery-light) x 7 cảnh, ảnh ở `/private/tmp/claude-501/s/735000351143/scratchpad/mac-r5/`. Ảnh chính: `mac-galaxy-orbitDetail.png`, `mac-orrery-light-orbit.png`, `mac-galaxy-usage.png`, `mac-orrery-light-stopConfirm.png`.
- WS dev: `orrery-core serve --dev` cổng 4417 (data / config tạm, `CCM_VERIFY_PROCESSES=0`) + `demo-fixture.mjs --sessions=6`: app Live, 6 session, 450+ span, Timeline 10-23 lane, Hoạt động 65-209 sự kiện, usage 6 project đúng tên, quota Codex 5h 18 % / 7 ngày 3 %, Claude chưa có số (đúng nguồn). Đổi tên qua `terminal.alias` khứ hồi thật (core trả alias "QA renamed"). Ảnh `mac-r5/live/`.
- Đã dừng serve, fixture, `tail`, app; cổng 4417 trống; xoá data tạm, cache snapshot, pref theme / orbit / usage / pins. Lưu ý: lệnh dừng dùng `pkill -f "tail -f /dev/null"` nên cũng dừng mọi `tail -f /dev/null` khác trên máy lúc đó.

### Còn thiếu

1. Không có kênh WS cho kill / đóng session của core: "Dừng tiến trình" gửi SIGTERM trực tiếp theo `processId` (local). Máy ghép không đổi tên / dừng / gắn sao được (mục menu tắt).
2. Demo fixture không có path trong span nên tab File trống khi chạy WS dev; fixture app có.
3. Chưa có: board cột dạng strip (MON-003), compact view (MON-032 đến 036), command panel (MON-028), banner vắng mặt / xung đột cổng, snooze, ghi chú session (`terminal.note`), peek rail, chọn nhiều + kéo thả rail, rail 3 chế độ theo bề rộng (đã thay bằng cây O1), chip phone / update / Telegram, chi phí ngày, heatmap / rhythm Usage, đổi tài khoản.
4. Quota chỉ lấy `limits` / `codexLimits` gốc; `byHome` (nhiều tài khoản) chưa hiện.
5. Ngoài test đo bằng Canvas, chưa đo bằng Instruments; app chưa có timer chung cho tuổi (đang làm mới 30 s / lần qua `refresh`).
6. Kiểm bằng mắt: hook giới hạn số ảnh đọc trong phiên, round này QA bằng đo pixel + `state-*.txt`; cần chủ nhân xem ảnh ở scratchpad.

## Round 6 (2026-12-15)

### Đã làm

1. Board (Quỹ đạo > Bảng): 4 cột Đang chạy / Cần bạn / Lỗi / Đã xong (`BoardBuilder`; idle + ended vào Đã xong, `error` vào Lỗi); cột trống thu thành strip 40 px chữ dọc (`VerticalLabel`), bấm mở, nút thu lại khi cột trống đang mở; cột Cần bạn có viền + nền warning. Giữ thứ tự khi rê chuột như grid.
2. Lệnh đang chạy (MON-028): thanh 32 px dưới Quỹ đạo "Lệnh đang chạy: N, lâu nhất <lệnh> <tuổi>", ⌃` hoặc bấm thanh mở bảng (session, lệnh, tool, subagent, tuổi, nút mở pane); dòng đang chờ có icon + chữ Đang chờ; ẩn khi 0 lệnh; pref `ccm.mac.orbit.commands.v1`.
3. Chế độ gọn (⇧⌘M, menu View, palette): ẩn rail + status bar; nhóm Đang chờ chữ lớn (lý do, thời gian chờ, ≥ 5 phút đỏ + icon đồng hồ, session đang hoãn xếp cuối + giờ hết hoãn, nút Hoãn 15 phút / Nhắc lại ngay), Đang chạy, Session khác; bấm dòng mở pane và thoát chế độ gọn; Esc / nút Đầy đủ thoát; trống thì "Mọi thứ yên ổn".
4. Banner vắng mặt (MON-030): app mất active ≥ 2 phút, quay lại thì banner "Trong lúc chủ nhân vắng (N phút)": đang chờ / lỗi / đã xong (chip + tối đa 3 nút mở session), số session mới / kết thúc, subagent xong / lỗi, compact, giới hạn 5h tăng; không có gì thì không hiện. Banner xung đột port (MON-031) từ `resources.conflicts` (15 phút): "Port X đang bị <tên> giữ (pid)", nút Xem (mở chi tiết session giữ port hoặc session lỗi) + Bỏ qua.
5. Hoãn + ghi chú: `terminal.snooze` (15 phút / 1 giờ, chỉ session đang chờ, khớp `since` như core) và `terminal.note` (max 1000) qua WS, optimistic; menu chuột phải session (rail, Quỹ đạo, chế độ gọn) có Thêm / Sửa ghi chú, Hoãn, Nhắc lại ngay; hộp ghi chú (`SessionNoteDialog`, ⌘↩ lưu, Xoá ghi chú). Ghi chú hiện trên thẻ, chi tiết session, peek; Inbox ẩn session đang hoãn. Máy ghép: tắt.
6. Rail: peek khi rê 400 ms (thẻ 288 bên phải rail, không mở pane, không lấy focus: trạng thái, lý do / tool + tuổi, câu hỏi đã mask secret cắt 120 ký tự, tag, ghi chú, hoãn tới, 4 dòng hoạt động cuối, nút Mở); chọn nhiều ⌘ click / ⇧ click, Esc bỏ chọn, thanh "Đã chọn N", menu hàng loạt Ghim / Bỏ ghim / Hoãn / Đóng pane (qua xác nhận); kéo thả đổi thứ tự session ghim trong cùng worktree (`SessionPins.order`, pref `ccm.mac.pins.v2`, đọc v1 cũ); 3 chế độ theo bề rộng rail kéo được (full ≥ 200, compact ≥ 120, icons 56; pref `ccm.mac.rail.width.v1`, đúp chuột về 264); icon hoãn / ghi chú trên hàng.
7. Workspace P5: mở lại pane vừa đóng ⇧⌘T (stack 10, về đúng nhóm / vị trí, shell không chạy lại lệnh agent); bố cục có tên ⌥⌘L (lưu, mở, xoá 2 bước; `ccm.mac.layouts.v1` max 20; session đã mất thì bỏ qua); tổng quan pane ⌃Tab (lưới thẻ theo MRU, lọc, tail terminal 6 dòng, giữ Ctrl rồi thả là chuyển, ⇧⌃Tab lùi, Enter / bấm); chế độ tập trung ⌘. (ẩn rail + status bar, chip Tập trung để thoát); Đi tới project ⌃⌥P (palette: sao, branch, số session, cần bạn, đang mở). Menu "..." của pane có đủ các mục này.
8. 1 timer chung: `AgeClock` (10 s) thay timer 30 s của AppModel và vòng RAM của status bar; mọi nhãn tuổi (rail, Quỹ đạo, Inbox, chi tiết, board, lệnh) dùng `AgeText` / `ClockReader` đọc clock từ environment, dữ liệu dòng giữ ISO nên cây rail / thẻ không đổi theo giờ (không dựng lại list mỗi tick).
9. Kit: `Banner`, `VerticalLabel`, `AgeText`, `ClockReader`, icon + token mới. Chuỗi: 99 khoá mới en + vi. `Package.swift` không đổi.

### Test

- `xcodebuild … -skipPackagePluginValidation build test`: TEST SUCCEEDED, 203 test, 0 fail (mới: `MonitorP6Tests` 5, `BoardTests` 7, FeatureRailTests lên 31, FeatureWorkspaceTests thêm reopen / layout / overview / focus / project). Test hiệu năng Quỹ đạo vẫn xanh.
- `node scripts/mac-arch-check.mjs`: 175 file, 0 vi phạm. `node scripts/index-check.mjs`: 66 file, 0 lỗi.

### Chạy thử

- Fixture 2 theme (galaxy, orrery-light) x 9 cảnh mới (`board`, `compact`, `note`, `away`, `overview`, `layouts`, `projects`, `bulk`, `focus`) ở `/private/tmp/claude-501/s/735000351143/scratchpad/mac-r6/`. Ảnh chính: `mac-galaxy-board.png`, `mac-orrery-light-compact.png`, `mac-galaxy-away.png`, `mac-galaxy-overview.png`.
- WS dev: serve cổng 4417 (data tạm) + `demo-fixture.mjs --sessions=6`: Live 6 session, board running 2 / needs 2 / failed strip / done 2, 5 lệnh đang chạy; hoãn gửi `terminal.snooze` và core trả `snooze.updated`; ghi chú gửi `terminal.note` và core trả lại note "QA note" (`mac-r6/live/state-*.txt`). Đã dừng đúng PID của serve, `tail`, fixture (không pkill theo pattern); cổng 4417 trống; xoá data tạm.

### Còn thiếu

1. Chưa xem ảnh bằng mắt (hook giới hạn số ảnh đọc trong phiên); peek, kéo thả ghim, giữ-thả Ctrl của ⌃Tab chưa chụp / chưa thử bằng chuột thật, cần chủ nhân kiểm tay.
2. Không có toast trong app mac: mở lại pane chỉ qua ⇧⌘T / menu, chưa có toast Hoàn tác; Đi tới project chưa có ⌘↩ mở tab mới, chưa bước P khi giữ ⌃⌥, chưa quên project (Shift+Delete); `ProjectSwitch` / `ProjectMRU` đã có nhưng palette chưa dùng MRU.
3. Bố cục: chưa có "mở khi khởi động", đổi tên chỉ có API (`LayoutStore.rename`), chưa có trong hộp; shell khôi phục không chạy lại lệnh agent (cố ý).
4. Tổng quan pane: `FieldKey` chưa có trái / phải nên chỉ lên / xuống / trang.
5. Chế độ gọn là chế độ trong cửa sổ chính, chưa có cửa sổ phụ từ tray; bấm dòng mở pane trong app, không focus cửa sổ terminal ngoài.
6. Banner vắng mặt chưa có nhóm "lỗi lặp" (chưa có dữ liệu loop ở mac); port conflict chỉ khi core gửi `resources` (sampler chạy ở shell, serve dev không gửi nên chưa thấy banner live).

## Round 7 (2026-12-15)

### Đã làm

1. Gap round 6: toast trong app (`ToastView`, 6 s) + Hoàn tác khi đóng pane; Đi tới project ⌃⌥P xếp theo MRU (`ProjectMRU`), ↩ mở, ⌘↩ mở tab shell mới ở root project, ⇧⌫ quên project (tombstone theo giờ, tự hiện lại khi project có hoạt động mới, toast Hoàn tác), giữ ⌃⌥ bấm P để bước, thả ⌃⌥ là mở; Bố cục: nút "Mở khi khởi động" (sao, `ccm.mac.layouts.start.v1`, chờ dữ liệu max 5 s, chỉ khi workspace trống) + đổi tên ngay trong hộp (báo tên trùng); tổng quan pane ←/→ (khi ô lọc trống), Tab / ⇧Tab; banner vắng mặt có nhóm "Lỗi lặp" (session vào lỗi ≥ 2 lần trong lúc vắng).
2. OS: thông báo core (`notify` / `withdraw`, category theo action); thông báo session chờ có ô Trả lời (`UNTextInputNotificationAction`, ngoại lệ 10: chỉ session local, 1 dòng max 2000, dán + Enter qua `HubPaneInput.reply`); menu bar `NSStatusItem` số session chờ + menu max 8 (bỏ snooze, bấm mở session); dock badge; nảy icon khi số chờ tăng lúc app không active; login item `SMAppService.mainApp` (bundle debug `dev.ccm.orrery.shell.dev` riêng), nối vào `MacUi.loginItem` + Settings; hỏi khi thoát mà còn pane đang chạy (`QuitGuard`). Clipboard ảnh đã có từ WP-06.0.
3. SPEC-08b P8 đến P11 (4 subagent sonnet + ghép Router): kênh `ChannelHub` (`MissingChannels` ở app thật vì FFI chưa có ipc dispatch, `FakeChannels` + fixture ở `ORRERY_SOURCE=fixture`); target mới `FeatureRun` (Run: detect / cấu hình / thiết bị, Chạy / Dừng / Hot reload / restart chỉ khi bấm, log max 5000, crash nhóm + "Gửi cho agent" dán không Enter, lịch sử; Devices: gộp adb + AVD, AVD chạy / lạnh / xoá dữ liệu có xác nhận, Wi-Fi IP + mã 6 số), `FeatureDisk` (Disk: volume, breadcrumb, danh sách + thanh size, treemap squarify, tìm, quét, Thùng rác / xoá vĩnh viễn sau xác nhận; History: heatmap 7x24, thống kê tool, session gần đây từ monitor), `FeatureAgentTools` (plan board tick ghi file thật, prompt picker + biến `{branch}` `{project}` `{cwd}` + nhãn "Chỉ desktop", hàng đợi theo pane chỉ dán + tự điền khi working -> idle, secret guard trước commit); Settings 11 trang + tìm bỏ dấu + nháy hàng; palette 5 scope có đếm (`@` `>` `:` `;`, Tab đổi, khớp bỏ dấu); chip "Trùng file với session khác (N)" ở header pane (menu 3 file, Bỏ qua max 200, Worktree riêng, toast clash mới tắt được); nút hàng đợi ở header pane; chip quota "đầy ~HH:MM" (chỉ khi có `resetsAt` thật). Lệnh + menu Công cụ: Run ⇧⌘R, Devices ⇧⌘D, Disk, History ⇧⌘Y, Plan ⇧⌘B, Prompt ⌘;, Hàng đợi ⇧⌘Q.
4. `project.yml`: `ORRERY_CORE_PREBUILT=1` bỏ bước build Rust (dùng khi agent khác đang sửa `apps/core`). Chuỗi: 337 khoá mới en + vi.

### Test

- `ORRERY_CORE_PREBUILT=1 xcodebuild … build test` (timeout 1500): TEST SUCCEEDED, 346 test pass, 0 fail (mới: `Round7Tests`, `Round7NotifyTests`, `Round7WorkspaceTests`, `Round7KitTests`, `Round7AwayTests`, `FeatureRunTests` 46, `FeatureDiskTests` 22, `FeatureAgentToolsTests` 31, `SettingsPagesTests` 11).
- `node scripts/mac-arch-check.mjs`: 273 file, 0 vi phạm. `node scripts/index-check.mjs`: 0 lỗi.

### Chạy thử

- Fixture galaxy 13 cảnh mới (`run, devices, disk, history, plan, prompts, queue, toast, secret, settingsRemote, projectsR7, paletteScopes, layoutsR7`), kiểm bằng OCR. Giữ 3 ảnh: `/private/tmp/claude-501/s/735000351143/scratchpad/mac-r7/shots/mac-galaxy-paletteScopes.png`, `mac-galaxy-plan.png`, `mac-galaxy-run.png`; ảnh khác + data tạm đã xoá.
- Lỗi tìm ra khi chụp: `ORRERY_SNAPSHOT_QUIT` treo vì hộp hỏi thoát; đã bỏ hỏi ở chế độ snapshot. Chưa QA live core round này (host-core đang bị agent khác sửa, build Rust lỗi).

### Còn thiếu

1. FFI mac chưa có ipc dispatch: mọi trang kênh (Run, Devices, Disk, Settings kênh, prompts core) ở app thật hiện "App native chưa có tính năng này"; prompt dùng bản local.
2. Phản hồi notice của core (action URL, `NoticeReplyEvent`) chưa có đường về core; action http mở trình duyệt, còn lại chỉ đưa cửa sổ lên. Thông báo session chờ có thể trùng thông báo core nếu core cũng gửi.
3. Clash mới chỉ toast trong app (chưa thông báo OS khi cửa sổ không focus). Palette chưa có scope file (`#`), chưa max 5 dòng / nhóm.
4. P8 còn: turn review, overlap, limit resume, attachments, notes, context meter, perm advisor, handoff, compact, session tools, nhập / xuất prompt, sửa mục hàng đợi tại chỗ. P9: release APK / AAB, công cụ thiết bị, sửa cấu hình run. P10: wizard ghép QR, thêm tài khoản. P11: dọn dẹp, file trùng, ứng dụng, di chuyển, lịch quét. `capture` chưa cài.
5. Chưa xem ảnh bằng mắt; menu bar, nảy icon, login item, ô trả lời thông báo cần chủ nhân thử tay.

### Đề nghị API core

1. `CoreHandle::ipc_dispatch(page, channel, args_json) async -> Result<String>` + observer sự kiện `run-event` / `dev-event` / `diskmap-*` (như win dùng `host_core::ipc::dispatch`).
2. `CoreHandle::notice_reply(pane_key, item_id, stamp, text)` và `notice_action(id)` cho phản hồi thông báo.
3. Kênh `files-search` (palette `#`), `prompts-import` / `prompts-export`.
