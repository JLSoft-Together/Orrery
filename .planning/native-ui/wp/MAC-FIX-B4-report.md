# MAC-FIX-B4 report

Sửa 3 MED + 8 LOW của `MAC-1220-batch4-review.md`.

## Đã sửa
- MED1 Esc Settings: `KeyContext.settingsSearchFocused` (qua `KeyFocus.fieldID` + `KeyField.identifier`); ô tìm luôn `.settingsBack` (`settingsEscape` xoá chữ trước, rỗng thì thoát); ô khác giữ `.pass`; bỏ `settingsQueryActive`.
- MED2 `ChangesModel.load`: `loadGen` + `numstatTask`; stats gán ngay khi numstat về; huỷ ở catch và khi load mới; lượt cũ không đè lượt mới.
- MED3 `toolModels`: `keepSide` chỉ drop phần đuôi, không drop tab vừa keep; thêm `AppModel.visibleSideTab` (keep trước khi tạo model) dùng trong `SideRightSlot`.
- LOW: DelayedHover (reset shown + pop cursor theo cờ `inside`), PaneFocusDim (lớp phủ màu nền terminal thay `.opacity`, tắt khi zoom / 1 group hiện / không group focus), TermFit cache (fontName, pointSize), ShortcutsPage hint từ `CommandId`, RailRowView `rail.worktree.meta`, DiffNotes regex `:0( |$)`, toggleSideRight toast `side.blocked`.
- `AppController.swift` không đụng (380). `AppModel.swift` không đổi. mac-arch-check: không file nào của gói này trong danh sách vi phạm (tổng 26 vs 25 do WIP của gói khác: TabMenu, GroupFrameView...).

## Test
Mới: `AppShellTests/FixB4Tests` (6), `FeatureGitTests/ChangesLoadOrderTests` (3), `DiffNotesHunkTests`, `FeatureTerminalTests/TermFitCacheTests`, `ChatOrcaTests.PaneFocusVeilTests`; sửa `SettingsFixB3Tests`.
Cây chính đang vỡ build do WIP gói khác (`AgentChoiceDialog`, `NewSessionModel`), nên chạy trên bản copy HEAD + file của gói này: build OK, `swift test --skip-build --no-parallel` 1287 case pass, 1 fail `MacUiTests` do copy thiếu `ui.rs` (không liên quan). Không đổi snapshot.
DelayedHover là `private`, không có test trực tiếp.

## Chuỗi mới (en + vi)
`side.blocked`, `rail.worktree.meta` trong `OrreryUI/Resources/Localizable.xcstrings`.

## Chạy lại trên cây chính (sau khi build hết vỡ)
`ORRERY_FONTS_DIR=<repo>/assets/fonts swift build --build-tests -j 4` OK; `swift test --skip-build --no-parallel`: 1312 case, 0 fail. Theo target: SceneSnapshot 14, OrreryUI 240, OrreryUISnapshot 28, OrreryBridge 151, FeatureWorkspace 108, FeatureUsage 17, FeatureTerminal 48, FeatureRun 63, FeatureRail 62, FeaturePalette 22, FeatureOrbit 36, FeatureNotify 106, FeatureLaunch 20, FeatureInbox 14, FeatureGit 86, FeatureFiles 5, FeatureDisk 30, FeatureAgentTools 31, E2EBridge 58, AppShell 173 (đều 0 fail). Snapshot mới / đổi: không có.
`npm run qa -- --no-cargo --no-native`: 4/6; 2 FAIL là lint repo-wide (own-timer, ui-strings) ở file ngoài gói.
