# MAC-1220 batch 5: review commit b12bf9ac

Phạm vi: MAC-FIX-B4 và WP-08.P5.13. Chỉ đọc, không build. Đã soát: bug logic, Task không huỷ, retain cycle, 2 nguồn state, key UserDefaults, i18n (mọi key mới có en + vi, không còn "·" hay em dash), token màu, status chỉ có màu, cuộn ngang, độ dài file (AppModel.swift đúng 300, file Swift mới đều dưới 400), comment trong code (không có), prompt tự submit (không có).

## HIGH

Không có.

## MED

- `apps/mac/Sources/FeatureLaunch/Model/LaunchTemplate.swift:45`: `claudePermissions` chứa "manual", không phải giá trị hợp lệ của `--permission-mode` (docs/claude-code-integration.md:273 chỉ có `default`, `plan`, `acceptEdits`, `bypassPermissions`, `dontAsk`, `auto`). Template chọn "manual" sẽ làm `claude` lỗi lúc mở pane. Sửa: đổi "manual" thành "default", cập nhật test và i18n nếu có nhãn riêng.
- `apps/mac/Sources/FeatureLaunch/Model/NewSessionModel.swift:50` (`LaunchRequest.command`): `template?.command ?? agent.command(model:)`. Template để model "Default" thì bỏ luôn model chủ nhân đang chọn trong sheet. Sửa: khi `template.model == nil` thì lấy model của sheet (ghép `agent.command(model:)` rồi thêm cờ permission / effort).
- `apps/mac/Sources/FeatureLaunch/Model/LaunchTemplate.swift:12`: `prompt` được lưu, validate (max 2000) nhưng không có chỗ nào đọc (launch chỉ dùng `command`). Không vi phạm core principle (không submit), nhưng ô nhập prompt trong form không có tác dụng. Sửa: hoặc bỏ ô prompt khỏi form tới khi có luồng "điền vào ô nhập, chủ nhân tự Enter", hoặc ghi rõ trong i18n hint là chỉ lưu. Nếu sau này điền prompt thì chỉ được paste không Enter.
- `apps/mac/Sources/FeatureWorkspace/Model/SavedLayout.swift:42` (`SavedTab`): không lưu `renamed`. Rename tab mất sau khi restore layout, và `retitle` lại ghi đè tên mới vì `renamed` về false. Sửa: thêm `renamed` (optional, default false để không vỡ layout cũ) vào `SavedTab` và `PaneTab` restore (dòng 112-120); bump version key nếu đổi schema.
- `apps/mac/Sources/FeatureWorkspace/Model/AgentChoice.swift:41` (`chooseAgent`) và `WorkspaceView.swift:35`: dialog chỉ được gọi từ test, không có caller trong Sources. Code chết, và `agentChoice` không bao giờ hiện. Sửa: nối vào luồng thật (queue / hand_back / Telegram chọn pane nhận) hoặc ghi rõ trong report là P5.14 sẽ nối.
- `apps/mac/Sources/Router/AppModel+CloseFlow.swift:23`: `overlay = .confirm(...)` ghi đè overlay đang mở (palette, sheet khác) không kiểm tra. Cùng kiểu với `AppModel+Signals.swift:89`. Sửa: bỏ qua hoặc xếp hàng khi `overlay != nil`.
- `apps/mac/Sources/Router/AppModel+CloseFlow.swift:26-27`: sau confirm đóng toàn bộ `live` đã chụp lúc plan, không tính lại trạng thái busy. Pane đã xong trong lúc dialog mở vẫn bị đóng (đúng ý), nhưng pane mới chuyển sang working không được hỏi lại. Chấp nhận được; nếu muốn chặt thì `plan` lại trước khi đóng.
- `apps/mac/Sources/Router/AppModel+RightSide.swift:43` (`visibleSideTab`): gọi `toolModels.keepSide` ngay trong `body` của `SideRightSlot` (kéo theo `drop` và `GitLogModel.stop()`). Side effect trong body, không observable nên không báo warning nhưng chạy lại mỗi lần render. Sửa: chỉ giữ `.task(id:)` `keepCurrentSide`; nếu cần giữ cho tab không chọn thì dời vào `onAppear` của từng tab.

## LOW

- `apps/mac/Sources/OrreryUI/Kit/Tabs.swift:61`: `.onTapGesture(count: 2)` đặt trước tap đơn, SwiftUI chờ hết ngưỡng double-click (~250 ms) mới kích hoạt tap đơn, tab đổi chậm. Sửa: dùng `.simultaneousGesture(TapGesture(count: 2))` hoặc `highPriorityGesture` cho tap đơn.
- `apps/mac/Sources/OrreryUI/Kit/Tabs.swift:44`: nút more `opacity(hovering ? 1 : 0)` và `allowsHitTesting(hovering)`: tab đang được VoiceOver focus không thấy nút. Sửa: giữ trong cây accessibility (`accessibilityHidden(!hovering)` là chưa đủ), hoặc luôn có mục menu qua `kitContextMenu` (đã có).
- `apps/mac/Sources/FeatureTerminal/TermFit.swift:7`: `nonisolated(unsafe) static var computed` chỉ phục vụ test, đọc không qua lock. Sửa: bọc `#if DEBUG` hoặc đọc qua lock; cache không có giới hạn nhưng key chỉ theo font nên đủ nhỏ.
- `apps/mac/Sources/FeatureLaunch/Model/NewSessionModel.swift:202`: `request()` có side effect `remember(projectPath)` (ghi UserDefaults) dù chưa chắc launch thành công. Sửa: gọi `remember` ở chỗ `create(r)` thật sự chạy (AppModel.launch).
- `apps/mac/Sources/FeatureLaunch/Model/NewSessionModel.swift:93`: mỗi `NewSessionModel` tạo một `LaunchTemplateStore` riêng đọc từ defaults, 2 sheet mở liên tiếp thì đọc lại đúng; nhưng nếu có 2 instance cùng sống thì state lệch. Sửa: để `AppModel` giữ 1 store và truyền vào `makeNewSession`.
- `apps/mac/Sources/FeatureLaunch/Model/LaunchTemplate.swift:43`: prompt tối đa 2000 ký tự x 12 template lưu thẳng UserDefaults dạng rõ, có thể chứa bí mật chủ nhân dán vào. Sửa: ghi chú trong form (hint) hoặc không lưu prompt tới khi có luồng dùng.
- `apps/mac/Sources/OrreryUI/Resources/Localizable.xcstrings` (`ws.close.busy.title`, `ws.close.busy.confirm`): en dùng `%d pane` cho cả số nhiều ("2 pane still running"). Sửa: dùng variations plural trong xcstrings.
- `apps/mac/Sources/FeatureWorkspace/Views/TabMenu.swift:28`: `ws.tab.moveTo` lấy title của tab active của group đích, trùng title thì khó phân biệt. Sửa: thêm vị trí (trái / phải / trên / dưới) hoặc số thứ tự group.
- `apps/mac/Sources/FeatureGit/Model/ChangesModel.swift:83`: `numstatTask` không bị huỷ khi model bị bỏ (không có `deinit`/`stop`). Task giữ `self` yếu nên không rò, chỉ chạy tiếp `git numstat` tới khi xong. Sửa: `isolated deinit` hoặc hàm `stop()` gọi từ `ToolModelCache.drop`.
- `apps/mac/Sources/OrreryUI/Kit/KeyField.swift:58` + `TextField.swift:41`: mọi `KitTextField` có `id` giờ gán `NSView.identifier`; nếu script QA dò `identifier` cũ có thể thấy thêm phần tử. Sửa: giới hạn gán `fieldID` cho ô cần (settings search), hoặc dùng `accessibilityIdentifier` song song.
- `apps/mac/Sources/FeatureWorkspace/Model/TabName.swift:15`: đổi tên rồi không có cách trả về tên tự động (`renamed` luôn true). Sửa: rename rỗng thì `renamed = false` và để `retitle` điền lại.

## Đã kiểm sạch

- Esc ô tìm Settings: `settingsSearchFocused` theo `KeyFocus.fieldID`, không phụ thuộc query, đúng.
- `ChangesModel.load`: `loadGen` chặn kết quả cũ, `numstatTask` huỷ khi load mới, nhánh lỗi huỷ numstat.
- `DelayedHover`: huỷ `pending`, reset `shown` và gọi `raw(false)` khi disappear, đúng.
- `DiffNotes` regex: bỏ `\(` để khớp nhãn mới, test `DiffNotesHunkTests` đã thêm.
- `PaneFocusDim`: veil dùng `theme.palette.terminal.background` có alpha, không hard-code màu.
- Key UserDefaults mới có version: `ccm.mac.launch.templates.v1`, `ccm.mac.launch.recent.v1`.
- Không có em dash hay "·" trong chuỗi UI mới (en và vi).
- Không có đường nào tự submit prompt vào pane: template chỉ đổi `command` mở shell, chủ nhân bấm Create.
