# MAC-FIX-B7 report (sửa review batch 7, mac)

Ngày 2026-12-20. Chưa commit, chưa push. Không chạy app thật, không chụp ảnh tạm (chỉ ảnh baseline mới do test snapshot ghi, liệt kê dưới).

## Bảng mục review

| # | Mức | Kết luận | Sửa / lý do |
|---|---|---|---|
| 1 | HIGH | Đúng | `FeatureDisk/ResumeProvider.swift` suy provider từ `model` (claude: bắt đầu `claude` hoặc chứa opus / sonnet / haiku / fable; codex: bắt đầu `gpt` / `o3` / `o4` / `codex`, lấy từ model codex đang dùng trong repo; còn lại nil). `FeedRecord.model` -> `HistoryRow.model`. Session live vẫn dùng `session.provider`; deepseek / shell không resume. Nil thì `resumeList` bỏ hàng, `resumeHistory` toast `history.resume.noProvider`, không mặc định claude. Core không đổi (`Router/AppModel+HistoryResume.swift:25`, `AppModel+Launch.swift:30`) |
| 2 | HIGH | Đúng | `starsPanels` mặc định tắt, chỉ bật khi key = "1" (`ThemeStore+Look.swift:38`, `AppearancePrefs.swift:43`, default `ThemeStore.swift:64`). Ghi `DECISIONS.md` 2026-12-20. Thêm `testDefaultsKeepPanelsSolid`. Không ghi baseline galaxy |
| 3 | HIGH | Đúng (đọc code: chiều rộng đo từ HStack có minWidth tab nên không bao giờ nhỏ hơn n*88) | `OrreryUI/Kit/Tabs.swift` `TabStrip`: nền `Color.clear` đo width, nội dung trong `overlay` + `.clipped()`, `onWidth` = vùng cho tab (trừ pad, nút `+`, gap). `+` và chip luôn trong khung, không cuộn ngang. Test logic `TabOverflowTests` (capacity 1280 / 600, 8 tab) + snapshot `testNarrowTabStripClipsAndKeepsTrailing` |
| 4 | MED | Đúng | `KeyMonitor.swift:35` thêm `!ctx.terminalFocused`; test F2 terminal focus = `.pass` |
| 5 | MED | Đúng | Cache `NewSessionModel.cachedResume` theo `(project, HistoryModel.revision)`, không gọi FFI mỗi render |
| 6 | MED | Đúng | Shimmer timeout 5s rồi `InlineNote` lỗi + nút "Thử lại" tại chỗ (`NewSessionResume.swift`), `retryResume` hỏi lại feed. Thêm entry `scripts/lint-feedback.allow` cho timer này |
| 7 | MED | Đúng | Chip `+N` có `StatusIcon` khi waiting / error, a11y label nối tone (`TabOverflowChip.swift`) |
| 8 | MED | Đúng một phần: thứ tự hiển thị vốn đã theo thứ tự gốc (`sorted`), lỗi thật là tab bị thay slot cuối bật ra chip | `TabOverflow.plan`: cửa sổ liền kề kết thúc ở tab active, bỏ cách thay slot cuối. Ghi `mac-fixb7.md` |
| 9 | MED | Đúng | Menu chip có mục "Đóng <tab>" cho từng tab ẩn (`ws.tab.overflow.close`). Tab ẩn vẫn không kéo thả (không vẽ) |
| 10 | MED | Đúng, chưa kiểm bằng UI | `InboxPanel` `@FocusState` + focus khi `onAppear` (Task). Cần nhìn tay: mở chip rồi bấm j / k / e / s |
| 11 | MED | Đúng | `inboxDismissed` gộp 1 toast (`ToastCenter.inboxUndo`), title "Đã dismiss N mục", Undo khôi phục hết số đã gộp; toast cũ đã hết thì bắt đầu lại |
| 12 | LOW | Đúng | `restore` chỉ select khi card còn. `dismissed` không prune: cần build thêm 1 lần không lọc mỗi `update`, lợi ích nhỏ (id không lớn lên đáng kể) |
| 13 | LOW | Đúng nhưng vô hại hiện tại | Giữ `*10`, thêm test khoá `kind.rank < 10` |
| 14 | LOW | Đúng | Bỏ `.accessibilityAddTraits(.isButton)` ở `InboxChip` |
| 15 | LOW | Đúng | Project không có default thì `selectedTemplateId = nil` (agent giữ lựa chọn toàn cục) |
| 16 | LOW | Review xác nhận ổn | Không sửa |
| 17 | LOW | Đúng | `AppearancePrefs.*Key` trỏ `Density.key` / `ThemeStore.clearTermKey` / `ThemeStore.starsPanelsKey` |
| 18 | LOW | Không sửa | Strip đã clip nên frame đầu width 0 (hiện hết tab) không còn đẩy layout; test giữ hành vi width 0 = hiện hết |

## Test mới

- `FeatureDiskTests/ResumeProviderTests` (5), `FeatureLaunchTests/LaunchFixB7Tests` (3), `AppShellTests/FixB7Tests` (5), `FeatureWorkspaceTests/TabOverflowTests` (+3, +1 chip status), `FeatureInboxTests/InboxSectionTests` (+2), `OrreryUITests/ThemeLookTests` (+1), `PaneChromeSnapshotTests` (+1 snapshot, 2 ảnh).
- Sửa test cũ: `testResumeOpensShellPaneWithCommandAndReusesOpenOne` (row có model), F2 terminal = pass, `testActiveTabNeverHidden`.

## Kết quả kiểm

- Full suite `swift test` (scratch riêng): 0 fail. `MonitorSceneTests.testInbox` xanh với baseline gate vừa ghi (6 ảnh `inbox--*` do gate, không phải gói này).
- `settings-theme-grid--orrery-{light,dark}--{vi,en}--1280.png` (4 ảnh) đỏ sau khi `starsPanels` mặc định tắt (baseline P10.5 ghi lúc mặc định bật, panel khác màu). Đã ghi lại 4 ảnh bằng `ORRERY_SNAP_RECORD=1`, ảnh galaxy giữ nguyên. Kit galaxy `OrreryUISnapshotTests` xanh với baseline cũ, không ghi gì.
- Snapshot mới `tab-strip-narrow-orrery-{dark,light}` ghi lúc chạy; lần đầu lộ lỗi bố cục (nội dung tràn trái, mất nút `+`), đã sửa `TabStrip` (nền đo + clip toàn strip + vùng tab width cố định) rồi ghi lại, xem bằng mắt: tab cắt gọn, nút `+` trong khung.
- `node scripts/mac-arch-check.mjs`: 25 vi phạm (max 25). `npm run qa -- --no-native --no-cargo`: 6/6 pass (thêm entry `scripts/lint-feedback.allow` cho timeout 5s resume). `node scripts/index-check.mjs`: ok.
- Scratch build và ảnh tạm xoá.

## Chờ chủ nhân duyệt

- 4 ảnh ghi lại `Tests/SceneSnapshotTests/baseline/settings-theme-grid--orrery-{light,dark}--{vi,en}--1280.png`.
- Ảnh baseline mới: `Tests/OrreryUISnapshotTests/__Snapshots__/PaneChromeSnapshotTests/testNarrowTabStripClipsAndKeepsTrailing.tab-strip-narrow-orrery-{dark,light}.png`.
- Mặc định `starsPanels` tắt (ghi DECISIONS, chờ chốt).
- Kiểm bằng mắt: chip `+N` thật trong strip hẹp, focus phím j / k / e / s trong popover Inbox, shimmer resume timeout.
