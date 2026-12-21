# mac P5.13: menu tab, đổi tên tab, đóng pane bận, launch template / Recent / cảnh báo limit, chọn agent (WP-08.P5.13 mac)

Report: `.planning/native-ui/wp/MAC-P5.13-report.md`. Đường dẫn tính từ `apps/mac/Sources/`. Không thêm FFI mới: toàn bộ logic thuần Swift, kiểm bằng XCTest.

| Mục spec | File | Ghi chú |
|---|---|---|
| TAB-005 đổi tên | `FeatureWorkspace/Model/TabName.swift` (`TabName.clean` max 60, `renameTab`, `PaneTab.renamed` chặn `retitle` đè, `PaneTab.autoTitle` + `resetTabName` cho mục menu "Đặt lại tên tab", `autoTitle` nil thì lấy `TabName.automatic` (shell, Changes / Files / Log; session để `retitle` lần refresh sau); `SavedTab.renamed / autoTitle` optional nên layout cũ vẫn đọc được), `Views/TabMenu.swift` (`TabRenameField`), `WorkspaceModel.renamingTabId` | double click tab hoặc "Đổi tên tab" trong menu; Enter lưu, Esc huỷ; F2 chưa nối (KeyMonitor do gói khác giữ) |
| TAB-006 menu tab | `Model/TabMenuPlan.swift` (`TabMenuPlan.make` thuần, `tabMenuContext`), `Views/TabMenu.swift` (`TabMenu.entries`), `WorkspaceView.swift` (`kitContextMenu`) | mở, đổi tên, chuyển vào group khác (max 5, thiếu thì mục disabled kèm lý do), zoom / bỏ zoom, dim, đóng, đóng các tab khác |
| TAB-007 nút "..." | `OrreryUI/Kit/Tabs.swift` (`Tab(onMore:onDoubleTap:)`) | "..." hiện khi hover, trước nút X |
| CLS-002 đóng pane bận | `Model/CloseFlow.swift` (`plan`, `listing` max 5 dòng + "+N"), `Router/AppModel+CloseFlow.swift` (`requestClose`, hook `closeTabs`), `AppModel+Tips.swift`, `AppModel.closeFocusedTab` | bận = status `working`; qua `.confirm` overlay, nút "Đóng N pane"; đóng các tab khác cũng đi qua đây |
| AGC-001 chọn agent nhận | đã xoá ở MAC-FIX-B5 (code chết, không caller; mac chưa có drop file toàn cửa sổ, `AppShell/Drop/FileDrop.swift` cũng chưa gắn) | nối lại khi có luồng drop / handoff: bản win ở `apps/win/src/features/launch/agent_choice.rs`; bản Swift cũ xem git history |
| LCH-003, 004 template | `FeatureLaunch/Model/LaunchTemplate.swift` (`LaunchTemplates.clean` khớp `clean_template` core: tên 30, max 12, bỏ field prompt từ FIX-B5, quyền / effort theo agent; `LaunchTemplateStore` key `ccm.mac.launch.templates.v1`; `LaunchTemplateDraft`), `Views/NewSessionExtras.swift` (`templatesGroup`, `LaunchTemplateForm`) | lệnh = `claude --model X --permission-mode Y --effort Z` (codex: `-m`, `-s`); model id mac không nhận `:` vì `AgentCommand.isSafe`; quyền claude: default / plan / acceptEdits / dontAsk / auto ("manual" cũ migrate về default, không có bypassPermissions); template không ép model thì giữ model đang chọn trong sheet (`LaunchTemplate.command(fallbackModel:)`); 1 `LaunchTemplateStore` do `AppModel.launchTemplates` giữ |
| LCH-002 cảnh báo limit | `Model/LaunchExtras.swift` (`LaunchLimits.soon`, 30 phút theo `forecast.fullAt` của 5h / 7d), `NewSessionModel.soon`, `Router/AppModel+Launch.swift` (`makeNewSession` truyền limits) | chỉ chữ, không chặn mở |
| LCH-006 Recent | `LaunchRecent` (max 8, key `ccm.mac.launch.recent.v1`), `NewSessionModel.recent` | ghi trong `AppModel.launch` (`LaunchRecent.record`, `LaunchRequest.project`) sau khi mở thật trên máy local; chỉ hiện project còn trong danh sách |
| PRJ-005 mở thư mục | `Router/AppModel+Launch.swift` (`browseProject`), `AppModel+Projects.swift` | mục cuối "Mở thư mục..." trong palette project, `NSOpenPanel`, mở tab shell tại thư mục |
| Token | `OrreryUI/Theme/Dim+Launch.swift` | `recentRow`, `chipMin` |

Chưa làm (xem report): account chip (LCH-010), spring load tab, flash tab, yêu thích Recent.

Test: `Tests/FeatureWorkspaceTests/P513TabFlowTests.swift`, `Tests/FeatureLaunchTests/LaunchExtrasTests.swift`.

## FIX-B5

Plural "%d pane": 2 cặp key `ws.close.busy.title|confirm` và `.one` (chọn trong `AppModel+CloseFlow`), không dùng variations xcstrings vì `L.f` dùng `String(format:)`. `AppModel.presentConfirm` bỏ qua khi đã có overlay (CloseFlow, bulk close, Orbit stop / close panes). `visibleSideTab` bỏ: `SideRightSlot` chỉ giữ `.task(id:) keepCurrentSide`. `showNewSession` / `launch` chuyển sang `AppModel+Launch.swift` (AppModel.swift còn 290 dòng). Nút "..." tab luôn có accessibilityAction. `TermFit.computed` đọc qua lock.

## P5.13b (WP-08.P5.13b)

Report: `.planning/native-ui/wp/MAC-P5.13b-report.md`. Không FFI mới.

| Mục spec | File | Ghi chú |
|---|---|---|
| TAB-008 "+N" | `FeatureWorkspace/Model/TabOverflow.swift` (`plan`: số tab hiện = `(width - chip) / (min + gap)`, tab active luôn hiện, ít nhất 1), `Views/TabOverflowChip.swift` (chip `+N`, menu liệt kê tab ẩn, tone waiting / error khi có tab ẩn cần bạn), `WorkspaceView.swift` (`stripWidth` từ `TabStrip(onWidth:)`), `OrreryUI/Kit/Tabs.swift`, `Theme/Dim+TabOverflow.swift` | `TabStrip` bỏ `ScrollView`: tab co giãn 88..220 theo chiều rộng như Chrome (trước đây ôm chữ); width 0 (chưa đo) = hiện hết |
| TAB-005 F2 | `AppShell/Menu/KeyMonitor.swift` (`KeyDecision.renameTab`, `with(renameTab:)`), `Router/AppModel+TabRename.swift` (`renameFocusedTab`) | F2 không mod, không đang gõ chữ / modal / capture / Settings. Cướp F2 cả khi terminal focus (agent không dùng F2; htop / mc mất F2) |
| LCH-005 mặc định theo project | `FeatureLaunch/Model/LaunchProjectDefaults.swift` (`ProjectDefault`: path, agent, model, template id; key `ccm.mac.launch.projectDefaults.v1`, MRU max 60), `NewSessionModel+Extras.swift` (`applyProjectDefault`, chạy khi đổi project và cuối init) | ghi trong `AppModel.launch` sau khi mở thật (local, không ghi khi resume). "Quyền" nằm trong template nên lưu template id; template đã xoá thì bỏ chọn. Áp mặc định KHÔNG ghi đè pref agent / model toàn cục (`applyingDefault`) |
| LCH-007 Tiếp tục session | `Model/LaunchResume.swift` (`LaunchResumeItem`, `LaunchResume.view` 8 hàng + "xem thêm" max 40, `LaunchHooks`), `Views/NewSessionResume.swift` (`resumeGroup`), `Router/AppModel+Launch.swift` (`resumeList(for:)`) | nguồn = `history.data.all` (feed đã ended có `cwd` + `sessionId`), lọc `!live` + cwd thuộc project, qua `HistoryResumePlan` (id an toàn + core resume state). Chưa có feed: shimmer. Rỗng: ẩn nhóm. Bấm hàng mở pane chạy `claude --resume <id>` / `codex resume <id>`, không gửi prompt; đã mở thì focus pane cũ. Provider feed ended không có: mặc định claude (như trang Lịch sử) |
| LCH-008 mở nhanh | `Model/LaunchQuick.swift` (`LaunchQuick.rows`, `action`), `Views/NewSessionResume.swift` (`quickGroup`), `AppModel+Launch.swift` (`launchQuick`) | Mở file (tool Files), Thay đổi + Git log (chỉ khi project là repo: `worktrees.table.lookup`), Duyệt thư mục (`NSOpenPanel`), Home (shell tại `~`); Dev URL + Trình duyệt disabled "Chưa có"; máy remote disabled "Chỉ máy này" |
| LCH-006 "Dùng gần nhất" | `Views/NewSessionExtras.swift` (`Tag` trên hàng Recent đầu) | yêu thích: chưa có nguồn favorites, treo |

Test: `Tests/FeatureWorkspaceTests/TabOverflowTests.swift`, `Tests/FeatureLaunchTests/LaunchP513bTests.swift`, `Tests/AppShellTests/P513bShellTests.swift`.

## MAC-B14D (LCH-010 account chip)

Không FFI mới. LCH-010: `Model/LaunchAccounts.swift` (parse `ccm:accounts-list`, chỉ loggedIn), `NewSessionModel+Accounts.swift` (`showAccounts` local và > 1 account, `ensureAccount`), `Views/NewSessionExtras.swift` (`accountGroup`), `AppModel+Launch.swift` (`pickLaunchAccount`), `LaunchHooks.accounts / pickAccount`. Pick chạy trong `prepare()` trước khi mở, chỉ khi khác pick hiện tại; lỗi thì `launch.accountFailed`, sheet giữ nguyên. Resume không đổi account. Test: `LaunchAccountsTests`.
