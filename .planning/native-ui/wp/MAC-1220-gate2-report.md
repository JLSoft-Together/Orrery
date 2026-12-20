# MAC-1220 gate 2: test toàn bộ app mac (HEAD 957e22d4)

## Lệnh và kết quả

| Lệnh | Kết quả |
|---|---|
| `JIN_MAX_THREADS=4 node scripts/mac-core.mjs` | up to date (core đã dựng, gồm `git_diff_notes.rs`) |
| `cargo test --locked -j 4 -p ffi-swift` (apps/core) | 121 pass, 0 fail (98 + 3 + 3 + 4 + 3 + 2 + 8) |
| `swift build --build-tests -j 4` (apps/mac) | Build complete, exit 0 |
| `swift test --skip-build` (serial, `ORRERY_FONTS_DIR=assets/fonts`), lần 1 | 12 test case đỏ, 59 ảnh lệch, toàn snapshot |
| Ghi baseline mới (xem dưới), `swift test --skip-build` lần 2 | exit 0, 0 đỏ |
| `node scripts/index-check.mjs` | ok 139 file, 0 lỗi |
| `node scripts/mac-arch-check.mjs` | exit 1, 28 vi phạm raw-style, có sẵn (xem dưới) |

Lần 2 theo target (pass / fail): AppShellTests 145/0, FeatureAgentToolsTests 31/0, FeatureDiskTests 30/0, FeatureFilesTests 5/0, FeatureGitTests 65/0, FeatureInboxTests 14/0, FeatureLaunchTests 7/0, FeatureNotifyTests 94/0, FeatureOrbitTests 36/0, FeaturePaletteTests 22/0, FeatureRailTests 58/0, FeatureRunTests 63/0, FeatureTerminalTests 41/0, FeatureUsageTests 17/0, FeatureWorkspaceTests 78/0, OrreryBridgeTests 151/0, OrreryUISnapshotTests 28/0, OrreryUITests 223/0, SceneSnapshotTests 13/0. Tổng 1121 test, 0 fail (E2EBridgeTests passed, số test trong bundle đó không nằm trong tổng này).

## Test đỏ lần 1 và nguyên nhân

Cả 12 case là snapshot lệch pixel, không có assert logic nào đỏ.

- `FeatureGitTests.GitLogSnapshotTests.testGitLog` (orrery-dark, orrery-light): đổi số đo cố ý (token Orca d199bf29, kit Orca 957e22d4). Không phải hồi quy.
- `SceneSnapshotTests` (11 case): `DataSceneTests` testDevices / testDisk / testJump / testPalette / testSettingsGeneral / testSettingsRemote, `GitSceneTests.testGitLog`, `MonitorSceneTests` testBoard / testInbox / testOrbitGrid / testRail. Baseline `Tests/SceneSnapshotTests/baseline/` chưa được ghi lại sau 2 commit trên (git sạch trước khi chạy). Mức lệch khớp thay đổi cố ý: khung shell (titlebar 36pt, status bar 24pt) lệch 0.4 đến 2.5% pixel; dialog Jump / Palette (kit dialog, field, palette mới) lệch 12 đến 13%. Không thấy ca nào lệch kiểu hỏng layout (thiếu view, crash).
- Chập chờn: không. Đỏ đều và lặp lại giống nhau; lần 2 sau khi ghi baseline xanh hết.
- Có sẵn từ trước: không có test đỏ nào ngoài nhóm snapshot trên.

## Baseline mới, chờ chủ nhân duyệt

65 file PNG sửa tại chỗ (uncommitted), không file mới:
- `ORRERY_SNAP_RECORD=1 swift test --skip-build --filter SceneSnapshotTests`: 63 file trong `apps/mac/Tests/SceneSnapshotTests/baseline/`.
- `SNAPSHOT_TESTING_RECORD=failed` cho `GitLogSnapshotTests/testGitLog`: 2 file `apps/mac/Tests/FeatureGitTests/__Snapshots__/GitLogSnapshotTests/testGitLog.orrery-{dark,light}.png`.
Từ chối thì `git checkout -- apps/mac/Tests` trả lại baseline cũ (test sẽ đỏ lại). Nên mở vài ảnh (dialog-jump, dialog-palette, rail, git-log) duyệt bằng mắt trước khi commit; con không chụp / xem ảnh theo rule hạn chế screenshot.

## mac-arch-check

28 vi phạm raw-style (`.frame(width: N)`, `.font(`, `spacing: N`, `.padding(.x, N)`) ở FeatureDisk, FeatureGit, FeatureUsage, FeatureWorkspace Canvas, Router Shell. Kiểm bằng worktree tại 81bcd387 (đã xoá): cũng 28 vi phạm (653 file), nên không có vi phạm mới, nợ sẵn từ trước.

## File đổi

- Mới: report này.
- Sửa: 65 PNG baseline kể trên. Không sửa code. Các file `.planning` modified / untracked khác có sẵn từ trước, không phải của lượt này.
- Đã xoá: log tạm trong scratchpad, worktree 81bcd387. Không chụp ảnh.
