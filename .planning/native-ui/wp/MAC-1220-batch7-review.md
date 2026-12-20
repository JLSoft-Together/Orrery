# MAC-1220 batch 7: review commit 3b2a6825 (mac, chỉ đọc)

Phạm vi: P4.14 (Inbox sections / chip popover / undo), P10.5 (density, clearTerm, starsPanels), P5.13b (tab overflow, F2, launch resume, quick open, project defaults). Không build, không chạy test. Mục chưa kiểm bằng UI ghi rõ "chưa kiểm".

Sạch: không có comment mới trong code, không có "·" hay em dash trong chuỗi UI mới, 26 key xcstrings mới đều đủ en + vi, file đều dưới 400 dòng, không thêm Task treo. Resume / quick open **không submit prompt**: chỉ mở shell chạy `claude --resume <id>` / `codex resume <id>` (qua `AgentCommand.isSafe`) hoặc mở tool Files / Changes / Log; không vi phạm lệnh cấm.

## HIGH

1. `apps/mac/Sources/Router/AppModel+Launch.swift:28` (và bản gốc `AppModel+HistoryResume.swift:29`): provider lấy từ `session(...)?.provider ?? .claude`. Row Lịch sử đã kết thúc (`!row.live`) không còn session live nên gần như luôn rơi về `.claude`, session codex ra `claude --resume <id>`. Nguồn history không có provider: `FeedRecord` (`FeatureDisk/HistoryFeedData.swift:4`) và `HistoryRow` (`HistoryData.swift:34`) không có trường, `SessionRecord` trong `apps/core/crates/core-store/src/persist/history.rs:25` cũng không có (chỉ có `model`, `cwd`, `sessionId`). Cách sửa: (a) đúng nhất: thêm `provider` vào `SessionRecord` (ghi lúc `history_added`, parse tuỳ chọn, record cũ nil), decode ở `FeedRecord`, thêm `provider` vào `HistoryRow`, nhớ `node scripts/golden-check.mjs --accept`; (b) tạm: suy từ `model` của record (`claude-*` thì claude, còn lại codex), cũng cần thêm `model` vào `FeedRecord`/`HistoryRow`; (c) provider không xác định (record cũ không model) thì `resumeList` bỏ row hoặc `.blocked`, không đoán `.claude`. Sửa luôn `resumeHistory` cùng lỗi.

2. `apps/mac/Sources/OrreryUI/Theme/ThemeStore+Look.swift:38` và `FeatureSettings/Theme/AppearancePrefs.swift:42`: `starsPanels` mặc định BẬT (`!= "0"`), trước commit này chỉ là toggle không có consumer. Giờ `panelsClear = starsPanels && starsOn` nên mọi user Galaxy mặc định có `.surface` / `.well` alpha 0 và nền terminal alpha 0. Đây là lý do snapshot kit galaxy (`OrreryUISnapshotTests`) đỏ: panel đổi từ solid sang trong suốt, không phải bug flaky. Mặc định bật khớp web cũ (`docs/visual-style.md`: "Stars in panels ... on by default", owner 2026-11-13) nhưng CLAUDE.md native ghi "panel solid, ngoại lệ chỉ sao tĩnh mờ". Chủ nhân cần chốt 1 trong 2: giữ mặc định bật và regenerate baseline galaxy (kèm kiểm bằng mắt), hoặc đổi mặc định native thành tắt (`== "1"` ở cả 2 chỗ, bump hoặc không cần key vì chưa ai lưu giá trị). Khi tắt cả `clearTerm` và `starsPanels` (hoặc theme không có sao) thì `surfaceColor` đi nhánh `default` nên không đổi gì: đã đọc đúng. `clearTerm` mặc định tắt đúng (`== "1"`). Test `ThemeLookTests` chưa có ca "mặc định, key rỗng": thêm để khoá hành vi đã chốt.

3. `apps/mac/Sources/OrreryUI/Kit/Tabs.swift:101` và `FeatureWorkspace/Views/WorkspaceView.swift:66`: chưa kiểm bằng UI, nhiều khả năng overflow không bao giờ kích hoạt. `HStack { tabs }.frame(maxWidth: .infinity)` không có `minWidth`; mỗi `Tab` có `minWidth: 88` nên HStack báo kích thước lớn hơn proposal, flexible frame lấy kích thước con khi con lớn hơn, `onGeometryChange` đo ra `n*88`, `TabOverflow.plan` kết luận "vừa" và không hiện chip +N; tab bị cắt và đẩy nút `+` ra ngoài. Lần render đầu `stripWidth == 0` cũng trả về tất cả tab (`TabOverflow.swift:11`) nên 1 frame đầu có thể đẩy min width của group. Cách sửa: đo bằng nguồn width không phụ thuộc nội dung, ví dụ `GeometryReader` bọc ngoài strip (trừ phần trailing), hoặc đo ở `Color.clear.frame(height: 0)` nằm trong `.background`/`.overlay` của container có width cố định từ cha; thêm `.clipped()` và test scene với 20 tab 1280 / 600 để xác nhận. Test hiện chỉ phủ hàm thuần (`TabOverflowTests`).

## MED

4. `apps/mac/Sources/AppShell/Menu/KeyMonitor.swift:35`: F2 trả `.renameTab` trước nhánh `terminalFocused`, nên khi terminal focus (vim, htop, mc, claude TUI dùng F2) con vẫn nuốt phím nếu `renameFocusedTab` trả true (trang workspace, có tab). Cách sửa: thêm `!ctx.terminalFocused` vào điều kiện, F2 đổi tên chỉ chạy khi focus ở rail / tab strip / pane không phải terminal; terminal đổi tên bằng double click hoặc menu như cũ. Thêm ca `KeyRouter.decide` terminalFocused + keyCode 120 phải `.pass`.

5. `apps/mac/Sources/FeatureLaunch/Model/NewSessionModel+Extras.swift:14`: `resumeView` là computed property gọi `hooks.resume(project)` mỗi lần body render; `resumeList` (`AppModel+Launch.swift:21`) lọc cả `history.data.all` và gọi `HistoryCore.resumeState` (FFI) tối đa 40 lần mỗi lần. Cách sửa: cache kết quả trong model theo `(projectPath, history revision)`, tính lại khi đổi project hoặc `history.feed` đổi; rẻ hơn nữa: bỏ `HistoryResume.state` per row (sheet chỉ cần `sessionId` + `cwd` không rỗng, check đầy đủ lúc launch).

6. `apps/mac/Sources/FeatureLaunch/Views/NewSessionResume.swift:10`: khi `feed.loaded == false` hiện shimmer mãi, không có timeout và trạng thái lỗi (rule smooth-ux: shimmer có timeout, rồi lỗi + thử lại tại chỗ). Cách sửa: sau timeout thì ẩn nhóm resume (hoặc hiện dòng lỗi nhẹ), không để shimmer vô hạn nếu core feed không trả.

7. `apps/mac/Sources/FeatureWorkspace/Views/TabOverflowChip.swift:24`: chip `+N` dùng tone `.status(.waiting/.error)` chỉ bằng màu, vi phạm "status = icon + chữ + màu"; a11y label (`ws.tab.overflow`) cũng không nói có tab đang chờ / lỗi. Cách sửa: thêm `StatusIcon` nhỏ khi tone là status, nối `A11yText.tone(tone)` vào label như `InboxChip` đã làm.

8. `apps/mac/Sources/FeatureWorkspace/Model/TabOverflow.swift:15`: tab đang chọn bị thay vào slot cuối của danh sách hiện, thứ tự hiển thị lệch thứ tự thật mỗi khi đổi tab ẩn, và tab bị thay bật ra chip làm layout nhảy. Chấp nhận được về "tab đang chọn luôn hiện" nhưng nên ghi vào `.code_index/mac-launch-tabs.md` là hành vi cố ý; tốt hơn: giữ thứ tự gốc, chỉ cắt đuôi tới khi chứa active (`visible = prefix(upTo: max(capacity, activeIdx+1))` rồi bỏ bớt đầu) để thứ tự không đảo.

9. `apps/mac/Sources/FeatureWorkspace/Views/TabOverflowChip.swift:36`: menu ẩn chỉ có "activate", không có đóng tab ẩn, tab ẩn mất `draggable` và context menu. Cách sửa: thêm mục đóng (hoặc dùng `TabMenu.entries`) trong popover; LOW nếu chủ nhân chấp nhận.

10. `apps/mac/Sources/FeatureInbox/Views/InboxSections.swift:96`: `.focusable()` trong popover không đảm bảo có focus khi mở, phím j / k / e / s có thể không nhận. Cách sửa: `@FocusState` + `.defaultFocus` hoặc focus khi `onAppear`; kiểm bằng a11y tree khi mở chip. Chưa kiểm.

11. `apps/mac/Sources/Router/AppModel+InboxUndo.swift:19`: mỗi lần dismiss tạo 1 toast, dismiss liên tiếp (phím `e` giữ) sinh nhiều toast chồng; undo của toast cũ `restore(cardId)` vẫn chạy nhưng toast mới đã thế chỗ. Cách sửa: gộp theo kind (thay toast `.inbox` đang có) hoặc undo gom nhiều id (stack LIFO).

## LOW

12. `apps/mac/Sources/FeatureInbox/Model/InboxModel.swift:61`: `dismissed` chỉ lớn lên, `restore` cho id không còn trong input vẫn `remove` rồi `select` id không tồn tại (sau đó bị `update` xoá selected nên vô hại). Cách sửa: `restore` chỉ select khi `card(cardId) != nil`; giới hạn `dismissed` (prune theo id không còn xuất hiện).

13. `apps/mac/Sources/FeatureInbox/Model/InboxBuilder.swift:91`: `sortKey` dùng `section.rank * 10 + kind.rank`, ngầm giả định `kind.rank < 10`. Cách sửa: tuple `(section.rank, kind.rank, ...)` hoặc assert test.

14. `apps/mac/Sources/Router/Shell/InboxChip.swift:25`: `.accessibilityAddTraits(.isButton)` thừa trên `Button`. Bỏ cho gọn; không ảnh hưởng.

15. `apps/mac/Sources/FeatureLaunch/Model/NewSessionModel+Extras.swift:5`: `applyProjectDefault` chỉ chạy khi project có entry; chọn project khác không có entry thì giữ agent / template của project trước (template cùng agent vẫn dính). Cách sửa: khi không có default thì reset `selectedTemplateId = nil` (agent giữ lựa chọn toàn cục).

16. `apps/mac/Sources/FeatureLaunch/Model/LaunchProjectDefaults.swift:15`: key `ccm.mac.launch.projectDefaults.v1` có version, `max = 60` cắt đúng trong `clean`, `record` chỉ ghi khi `project != nil && resume == nil` và sau `guard machine == local` (đúng lúc: ghi sau khi mở tab thành công). Ổn. Lưu ý nhỏ: `model` bị `clean` loại nếu `isModelId` sai (alias có ký tự lạ) mất im lặng; chấp nhận.

17. `apps/mac/Sources/OrreryUI/Theme/ThemeStore+Look.swift:6`: key `ccm.next.clearTerm`, `ccm.starsPanels`, `ccm.density` khai báo 2 chỗ (`AppearancePrefs.*Key` và `ThemeStore`/`Density.key`), state 2 nguồn đồng bộ qua `onLook`. `ThemeStore.init` đọc đúng 3 key. Cách sửa: một nguồn hằng (Prefs trong OrreryUI), `AppearancePrefs` tham chiếu; tránh lệch khi đổi tên key.

18. `apps/mac/Sources/FeatureWorkspace/Model/TabOverflow.swift:11`: `width <= 0` trả "tất cả tab" nên frame đầu có thể giật. Cách sửa: khi `width == 0` trả `visible = [active ?? 0]` hoặc ẩn strip tới khi đo xong (liên quan mục 3).

## Tóm tắt trả lời các điểm trọng tâm

- Provider resume: lỗi thật (mục 1), cần thêm trường provider ở core hoặc suy từ model; hiện không có nguồn provider nào trong feed.
- Resume / quick open: không submit prompt, đạt.
- F2: nên chặn khi terminal focus (mục 4).
- Tab strip: bỏ ScrollView nên không cuộn ngang, nhưng overflow có nguy cơ không kích hoạt (mục 3); tab chọn luôn hiện theo logic thuần đúng; chip +N đúng nếu width đo đúng.
- `LaunchProjectDefaults`: key version, max 60, ghi đúng lúc, đạt.
- P10.5: snapshot galaxy đỏ do mặc định `starsPanels` bật làm panel trong suốt; cần quyết định mặc định (mục 2). Tắt thì không đổi gì; `ThemeStore.init` đọc đúng key.
- P4.14: undo dismiss khôi phục qua `restore` + `update(lastInputs)` đúng vị trí theo sortKey; section rỗng ẩn đúng (`compactMap`); chip a11y có tone nhưng popover focus chưa chắc (mục 10).
