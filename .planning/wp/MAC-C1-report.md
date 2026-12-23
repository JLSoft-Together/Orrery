# MAC-C1: báo cáo

Đường dẫn tính từ `apps/mac/`.

## 1. Tab trong dialog

- `Sources/OrreryUI/Kit/Select.swift:25,31,52,64,89,137`: `KitSelect`, `KitCombobox` là stop mở menu; menu neo dưới ô, `KitSelect.present` thay được trong test. `Kit/MenuSpot.swift` (mới): view neo.
- `Sources/OrreryUI/Focus/DialogRing.swift:9,13,84-212`: stop có `opensMenu`, `openMenu()`; `DialogKeys.swift:19-95`: Return / Enter / mũi tên xuống mở menu, `DialogLayerView` + `.kitKeyLayer()`.
- `Kit/CommandPalette.swift:175,244`, `FeaturePalette/PaletteView.swift:42`: palette là lớp trên cùng, Tab không lọt xuống dialog.
- Stop mới: `Kit/Controls.swift:74` (toggle), `ListRow.swift:45-127`, `Cards.swift:87`, `Accordion.swift:32`, `Popover.swift:85`, `Dialog.swift:181`, `CheckKit.swift:11,41` (`SizedDialog` có ring).
- `kitFocusable` cho control SwiftUI thuần trong `FeatureRun`, `FeatureGit`, `FeatureLaunch`, `FeatureSettings/{SetupViews,Shortcuts}`, `FeatureUsage`, `FeatureAgentTools/Attach`, `Router/AgentChoice.swift`. `DeviceCaptureView.swift:47` đổi `Menu` sang `KitMenuButton`. `QueueDialog.swift:62` dòng queue không là stop.
- Test: `Tests/OrreryUITests/DialogLayerTests.swift` (select, toggle, dialog chồng dialog, palette trên dialog), `Tests/SceneSnapshotTests/{DialogAudit,DialogStopSceneTests}.swift`, `SceneHarness.swift:103` kiểm mọi scene.
- Đỏ trước: `testSelectAndSwitchAreTabStops`, `testPaletteOverADialogKeepsTabAwayFromTheDialog`. `testTabStaysInTheTopDialog` xanh sẵn.

| Dialog (scene) | Stop |
|---|---|
| adopt-confirm, m12-reinstall, pair-enable, pair-noapp, tele-done, shortcuts | 2 |
| agent-extensions / agent-notes / agent-perm | 23 / 5 / 6 |
| device-install | 3 |
| git-checkpoint-worktree-hunks / git-checkpoints / git-pr / git-push | 6 / 9 / 11 / 5 |
| git-turn-review / git-worktrees / git-wt-compare / restore-picker | 10 / 13 / 7 / 5 |
| m12-git-range / m12-worktree-cleanup / n6-compact / n6-devtools | 5 / 6 / 5 / 5 |
| pair-accounts / ask-away (+ confirm) / code / done / noapk | 8 / 7 (2) / 7 / 6 / 3 |
| recovery-bug / restore / setup, setup-phone-raise | 3 / 4 / 3 / 2 |
| run-apk / build / config / emulators / env / i18n | 5 / 5 / 28 / 4 / 6 / 4 |
| run-import / release / release-check / shots / toolchain / libs / scripts | 3 / 7 / 2 / 6 / 4 / 4 / 3 |
| tele-found / more / start / token | 4 / 12 / 3 / 3 |
| text-compare / usage-project-picker / confirm / drafts / layouts | 6 / 14 / 2 / 1 / 7 |
| device appData / capture / files / perf / uiTest (trạng thái tải, lỗi) | 2 / 4 / 5 / 2 / 4 |
| new-session / queue / recap / secret-guard / session-note / update / whats-new | 14 / 3 / 3 / 3 / 4 / 1 / 39 |

## 2. Tab Files agent mở

- `FeatureWorkspace/Model/WorkspaceLayout.swift:28`, `SavedLayout.swift:17,45,130`, `WorkspaceLayout+External.swift:32`: `file` lưu cùng tab; layout cũ không có field vẫn đọc.
- `Router/AppModel+AgentFiles.swift:48,77,100,111`: ghi path khi agent mở, `reopenSavedFiles`, `followFile`; tab khôi phục được tính khi tái dùng tab. Gọi ở `AppModel+Editor.swift:85`, `AppModel+Workspace.swift:28`; `FilesPane.swift:29`.
- `FeatureFiles/Views/FilesView.swift:289,299`: lỗi đọc ghi tên file, có nút thử lại; tab không đóng.
- Test: `Tests/AppShellTests/AgentFileRestoreTests.swift` (4 test; 2 test mở lại đỏ trước).

## 3. Huỷ thoát sau khi chuyển vào Applications

- `AppShell/Core/Relaunch.swift:55-77`: huỷ không mất lệnh mở bản mới, restart sau đó mở bản ở Applications.
- `AppShell/AppController+Move.swift:5,44,53`: `MoveDoors`, hộp thoại nói rõ đường dẫn + nút mở lại; `AppController+Quit.swift:10,51,53`; `AppController.swift:31`.
- Không chạy lại copy; bản gốc chỉ vào Trash khi relaunch chạy thật.
- Test: `Tests/AppShellTests/MoveCancelTests.swift` (5 test, env giả; test restart đỏ trước). `RelaunchTests.swift:69` chặn hộp thoại thật.

Chuỗi mới (en + vi): `files.failed.named`, `move.done.title|detail|reopen|later`.

## Kiểm (số thật)

- `swift build --build-tests -j 4`: pass.
- `full-test.sh`: 2540 test, 0 fail, 20/20 bundle. Không đổi ảnh baseline.
- `native-arch-check`: 0 vi phạm. `lint-ui-strings` 3 lỗi và `lint-feedback` 1 lỗi đều ở `apps/win/.../pane_sync.rs` (có sẵn). `index-check`: 1 lỗi `CLAUDE.md` quá cỡ (có sẵn).

## CHƯA KIỂM

- Bàn phím thật, VoiceOver (stop của `ListRow` là overlay).
- NSMenu thật: mũi tên, Enter, Esc chỉ đóng menu, focus về ô (mới kiểm qua presenter giả).
- Dialog không render trong test: stash, stashes, new branch, template editor, agent choice, cmd history, prompt picker, plan board. Dialog device mới soát ở trạng thái tải / lỗi.
- Palette mở khi dialog Settings đang hiện: z-order của Settings nằm trên palette.
- Hộp thoại chuyển app và việc mở lại thật (không chạy app). Chọn "Để sau" thì chỉ còn Restart trong Settings mở bản mới, không có nút thường trực.
- e2e chưa chạy.

## Commit message đề xuất

```
fix(mac): tab reaches every dialog control, agent file tabs survive relaunch, cancelled move can reopen

- selects, combo boxes, menus, rows and toggles join the dialog tab ring; palette keeps tab on top
- persist the file of agent-opened Files tabs and show a clear error when it is gone
- after a cancelled quit, offer to reopen the copy already in Applications without copying again
```
