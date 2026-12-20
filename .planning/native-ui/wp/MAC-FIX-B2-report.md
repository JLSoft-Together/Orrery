# MAC-FIX-B2

Sửa theo MAC-1220-batch2-review.md.

- MED 1: startLine nil dùng dòng 1 (core cần Int), note text rỗng bị bỏ ở Swift (cũng sửa LOW included). `CommentsModel.send` prompt rỗng thì note lỗi `comments.empty` (en + vi), không insert.
- MED 2: `.bare` cho PaneOverviewView, find bar Controls.swift, rename Monitor.swift. Giữ `.bordered`: PromptPickerDialog, LayoutsDialog, GroupFrameView, rail / git log / usage / disk / orbit / history (không có khung riêng).
- TitleBarView: title header gộp (`.combine` + isHeader), HStack nên title nhường chỗ 2 hint.
- WindowDragArea: fallback `AppleMiniaturizeOnDoubleClick`.
- MainMenu: `palette` đã có trong menu Go qua core slot; thêm test `testPaletteHasGoMenuItem`, không đổi code.
- Dialog 680 và bỏ hairline: giữ.

Test mới: DiffNotesTests (3), DimTokenTests (legacy key), MainMenuTests (palette Go).
Kết quả: FeatureGitTests 68, AppShellTests 146, FeatureWorkspaceTests 78 xanh. OrreryUITests 224: 2 lỗi SplitDiffModelTests.testSyncMapsThroughFragment (file SplitDiffModel của gói D1, không thuộc B2).
SceneSnapshotTests: 15 lỗi, toàn palette / git-diff vi / git-log (gói D1 đang sửa); không scene nào của B2 đổi, không ghi baseline mới. Chờ duyệt baseline: không có.
