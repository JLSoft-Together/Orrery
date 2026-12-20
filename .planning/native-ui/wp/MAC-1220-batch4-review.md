# MAC-1220 batch 4 review (7b599088..98b27478)

Chỉ đọc, không sửa code. Đường dẫn tính từ `apps/mac/Sources/`.

## Mục có thật

1. `AppShell/Menu/KeyMonitor.swift:29-31`: MED: Esc trong Settings khi ô search đang focus mà query rỗng trả `.pass`, ô search không xử lý Esc nên không thoát được Settings cho tới khi click ra ngoài. Query không rỗng thì Esc thoát luôn Settings thay vì xoá query trước. Sửa: thêm cờ "field là settings search"; search rỗng thì `.settingsBack`, search có chữ thì xoá query rồi mới thoát; `.pass` chỉ cho field khác (input trong trang).
2. `FeatureGit/Model/ChangesModel.swift:86`: MED: `stats = await numstat.value` đặt sau `await select(...)`, số +/- hiện trễ theo thời gian load diff, mất lợi ích chạy song song. Task numstat cũng không huỷ khi `git.status` ném lỗi (nhánh catch), và 2 lần `load()` chồng nhau có thể ghi stats cũ đè mới (không có generation guard). Sửa: gán `stats` ngay sau `files = next` (await numstat trước `select`), `numstat.cancel()` trong catch, kiểm `repo == self.repo` trước khi gán.
3. `Router/AppModel+RightSide.swift:58` (`.task(id:)` keepCurrentSide): MED (chưa kiểm sâu): `sideTab` trước đây gọi `keepSide` ngay trong lúc tạo tab, giờ keepSide chạy sau render đầu. Nếu `toolModels` có prune/evict khi tạo model mới thì model của tab đang hiện có thể bị evict trước khi được giữ. Sửa: kiểm `toolModels` có prune đồng bộ không; nếu có thì gọi `keepSide` trước khi tạo model hoặc giữ trong cùng bước.
4. `OrreryUI/Kit/DividerChrome.swift` (`DelayedHover.onDisappear`): LOW: chỉ huỷ task, không đặt `shown = false`; view biến mất lúc đang hover (snap / đổi layout) thì `hovering` kẹt true và `NSCursor.pop()` không chạy, stack cursor lệch. Sửa: `onDisappear { pending?.cancel(); shown = false; raw(false) }`.
5. `FeatureWorkspace/Views/WorkspaceView.swift:74`: LOW: `PaneFocusDim` dùng `groups > 1`. Khi một pane đang zoom mà `layout.groups` vẫn > 1 hoặc focus nằm ngoài mọi group (right side, Settings), pane terminal hiển thị bị dim. Thêm `.opacity` lên NSViewRepresentable terminal ép render offscreen. Sửa: đếm group đang hiển thị (trừ zoom), và bỏ dim khi không group nào focused.
6. `FeatureTerminal/TermTheme.swift:25`: LOW: `TermFit.spacing(for:)` quét probe glyph qua CoreText cho từng terminal view mỗi lần đổi font (N view cùng font tính N lần). Không chạy mỗi frame (đã kiểm: chỉ gọi từ `applyFont`). Sửa: cache theo `fontName+pointSize` trong `TermFit`.
7. `FeatureSettings/Shortcuts/ShortcutsPage.swift:28-30`: LOW: hint phím viết cứng `Shortcut("k"/"j"/"i", .command)`, lệch nếu `CommandId` đổi hoặc rebind. Sửa: lấy từ `CommandId.<x>.shortcut` như các dòng khác.
8. `FeatureRail/Views/RailRowView.swift:55`: LOW: ghép `"\(sessions), \(L.s("rail.worktree"))"` bằng dấu phẩy viết cứng trong code, không qua catalog. Sửa: một key `rail.worktree.meta` có tham số.
9. `FeatureGit/DiffNotes.swift:10`: LOW: regex `:0( \(|$)` chỉ khớp khi nhãn removed bắt đầu bằng "(" (đúng với catalog hiện tại) và không có hunk sau path; nếu Rust thêm hunk `:0 @@...` thì không thay. Đã kiểm: chỉ khớp dòng đầu mục đánh số ở cột 0, text và code snippet được thụt 3 space nên không thay nhầm chuỗi khác chứa `:0`. Sửa: thêm test hunk, hoặc nới nhóm 2 thành `( |$)`.
10. `Router/AppModel+RightSide.swift:13`: LOW: `toggleSideRight()` thoát im lặng khi `compact || focusMode`, menu / phím vẫn bật nên người dùng thấy lệnh "không ăn". Sửa: disable menu item theo cùng điều kiện.
11. `Router/AppModel.swift`: LOW: đúng 300 dòng (ngưỡng ViewModel); thêm dòng nào là vượt. `AppShell/AppController.swift` 380 dòng, gần ngưỡng 400. Tách trước khi thêm.

## Đã kiểm, không có lỗi

- `register(defaults:)`: chỉ thêm vào registration domain, không đổi giá trị đã lưu (giá trị 13 người dùng đã set giữ nguyên; người chưa set từ 13 lên 14 là chủ ý). `Prefs.registered` chạy trước khi `SettingsModel` được tạo (AppModel.swift:122), cùng instance. Không có chỗ nào dùng `object(forKey:) == nil` cho `terminalFontSize`.
- StatusMark: `TimelineView` dừng khi window bị che (`trackWindowVisible`), Reduce Motion qua `theme.motion` (OS notification đã nối ở AppController:95-97) rơi về vòng tĩnh; icon có `accessibilityLabel` trạng thái. Pane ẩn không render nên không chạy animation.
- DelayedHover: task huỷ ở mỗi lần onHover và onDisappear, không leak.
- HaystackCache: khoá theo `e.id`, nội dung song ngữ (en + vi) nên không phụ thuộc ngôn ngữ, không cần xoá khi đổi ngôn ngữ; phần nhãn ngôn ngữ hiện tại không qua cache; `hitsMemo` có `language` trong key.
- PaneFocusDim chỉ true cho `.session/.shell` ở mode terminal; changes / files / log không dim.
- Comment mới trong diff Swift: không có. Chuỗi UI viết cứng mới: không có. Màu: chỉ qua `Palette` / `RGBA` token. File mới vượt 400 dòng: không có.

Không sửa file nào.
