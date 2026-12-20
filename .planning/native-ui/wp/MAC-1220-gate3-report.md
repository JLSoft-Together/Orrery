# MAC-1220 Gate 3 report (HEAD 7f09525e)

## Lệnh và kết quả
- `cargo test --locked -j 4 -p ffi-swift` (apps/core): 121 pass / 0 fail (98+3+3+4+3+2+8+0). Không dựng lại core.
- `swift build --build-tests -j 4` (apps/mac): xanh, 0 error. `SettingsPagesNotify.swift:13` compile được (sửa 19:18 nằm trước build 19:2x).
- `swift test --skip-build --no-parallel` (ORRERY_FONTS_DIR=assets/fonts): mọi target xanh trừ OrreryUISnapshotTests, 4 fail / 28 test: CodeViewSnapshotTests.testCodeViewSyntax (dark, light), GitDiffSnapshotTests.testGitDiffInline (dark, light). Khớp danh sách biết trước, không đỏ nào khác.
- Sau ghi baseline mới: chạy lại 2 class, 3 test, 0 fail.
- `npm run qa -- --no-native`: 31 file đổi, 0/0 pass (không có bước nào áp dụng).
- `node scripts/index-check.mjs`: ok 142 file, 0 lỗi.
- `node scripts/mac-arch-check.mjs`: 41 vi phạm (baseline 28): TĂNG 13.

## Xử lý đỏ
- 4 snapshot: so ảnh cũ/mới bằng mắt. Nội dung đúng, chỉ khác số đo (row 18 -> 19, các dòng dãn 36 -> 37pt) và diff tint 3 mức (gutter có tint, dòng thêm/xoá đậm hơn). Đổi cố ý, không hồi quy. Đã ghi baseline mới (chờ duyệt).

## Baseline mới chờ duyệt (chưa commit)
apps/mac/Tests/OrreryUISnapshotTests/__Snapshots__/
- CodeViewSnapshotTests/testCodeViewSyntax.orrery-dark.png, .orrery-light.png
- GitDiffSnapshotTests/testGitDiffInline.orrery-dark.png, .orrery-light.png

## Hồi quy mac-arch-check
Đếm theo commit: 26e42780 = 28, 0136b644 = 34 (+6), 7f09525e = 41 (+7). Vi phạm mới (raw-style `.font(` / `RGBA(`):
- FeatureGit/Views/ChangesFileRow.swift: `.font(` x4
- FeatureGit/Log/GraphCellLayout.swift: `RGBA(` x1
- FeaturePalette/ScopeChips.swift: `.font(` x1
- FeatureRail/Views/AppRailView.swift: `RGBA(` x1, `.font(` x1
- FeatureWorkspace/Views/PaneHead.swift: `.font(` x2
- FeatureWorkspace/Views/RightSidePanel.swift: `RGBA(` x1, `.font(` x2
Chưa sửa (ngoài phạm vi gate, cần quyết định token hay ignore).

## File đổi
4 PNG baseline ở trên, và file report này. Không đụng code.
