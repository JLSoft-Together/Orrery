# WP MC-B4a report: feature/chat (đọc: hộp thư, chat read-only, markdown)

Trạng thái: code + test xong. `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh, 579 test toàn app, 0 fail (B4a: 73 unit/Compose + 8 shot Roborazzi). Chưa commit.

## File (dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`)

- `feature/chat/api/ChatHomeRoute.kt` (mới; `ChatRoute` giữ nguyên).
- `feature/chat/domain/`: `ChatProtocol` (limits, item, page, event), `ChatLog` (immutable, dedupe theo id + rev, sort seq, `view` đẩy FilesCard cuối turn), `Markdown` (block + inline, ghi sẵn `runs`), `PlainText`, `ChatWorkspace` (PaneRail, ChatPane, ChatTab, parse từ `view.workspace`), `ChatRows` (row, group, search, facts, summary, project choices), `ChatTools`, `ChatElapsed`, `ChatOpen`.
- `feature/chat/data/`: `ChatSource` + `RemoteChatSource`, `ChatLogCache` (LRU 8), `ChatWatcher` (chat.watch / chat.page / chat.unwatch, events, pause / resume, cache).
- `feature/chat/ui/`: `ChatViewModel`, `ChatUi` (+ `ChatUiBuilder`), `ChatEntry` (+ cache theo id/rev), `ChatScreen`, `ChatList`, `ChatItems`, `ChatFilesCard`, `ChatMarkdown`, `ChatGlyph`, `ChatLive`, `ChatClock`, `ChatTexts`, `ChatHomeViewModel`, `ChatHomeUi`, `ChatHomeScreen`, `ChatHomeRows`, `ChatHomeSheets`.
- `feature/chat/di/`: `ChatModule`, `ChatEntries` (`ChatRoute` + `ChatHomeRoute`).
- `core/kit/CodeBlock.kt`: `OrreryCodeBlock` (mặt code, lang, nút copy, cuộn ngang, mono token). Roborazzi `kit_code_{light,dark}_en`.
- Test: `domain/{ChatProtocolTest,MarkdownTest,PlainTextTest,ChatRowsTest}`, `data/ChatWatcherTest`, `ui/{ChatViewModelTest,ChatHomeViewModelTest,ChatUiTest,ChatTextsTest,ChatPerfTest,ChatScreenshotTest}`, `core/kit/KitCodeScreenshotTest`. Ảnh: `chat_home_{light,dark}_en`, `chat_home_{light,dark}_vi`, `chat_screen_{light,dark}_en`, `kit_code_{light,dark}_en`.
- Không có `strings_chat.xml`: mọi chuỗi dùng lại key `strings_arb.xml` (en + vi đủ), `StringsParityTest` xanh.

## Sửa file dùng chung (hand merge)

1. `core/di/AppGraph.kt`: import `feature.chat.di.ChatModule`; sau dòng `workspace` thêm `val chat: ChatModule by lazy { ChatModule(host, machines, appScope) }`.
2. `core/nav/AppNav.kt`: import `feature.chat.di.chatEntries`; trong `entryProvider` sau `routePlaceholderEntries(navigator)` thêm `chatEntries(graph, navigator)`.
3. `feature/workspace/di/RoutePlaceholders.kt`: xoá dòng `entry<ChatRoute> {...}` và import `ChatRoute`. Giữ nguyên phần còn lại (main đã bỏ placeholder terminal, lead xoá nốt khi merge). String `workspace_soon_chat` thành mồ côi, không xoá.
4. Không chạm `feature/workspace/ui/*`, `remote/command/*`, `feature/terminal/*`, `feature/actions`. Không tạo model menu (đợi `remote/command/RemoteMenu.kt` của B5); hàng chờ trả lời chỉ đọc `menu.question` làm chuỗi hiển thị.

## Hành vi

- Chat home (`ChatHomeRoute(machineId)`): chip máy + sheet đổi máy (home api), More (Workspace / Tools / Settings: hàng chỉ hiện khi callback có), New (cần online + role Full). Nhóm "Waiting for you" rồi "Recent", sort theo thời gian (terminal.lastActivityAt, chat.last.at, inbox.since), search hiện khi > 8 hàng hoặc đang có query. Loading = skeleton, 10s chưa có workspace và link chưa Ready = Error + Retry. Tóm tắt dòng: working = verb + tool, menu question (đã plain), waitText, last text (đã strip markdown), hoặc nhãn trạng thái. New session sheet: Claude / Codex / Shell + chip project + "More options" (`OpenPaneRoute`); gửi `ws.open`, đợi pane xuất hiện tối đa 8s rồi mở (agent trên máy chatEnabled -> `ChatRoute`, còn lại `TerminalRoute`), quá hạn toast `pane_opened`.
- Chat screen read-only (`ChatRoute`): `ChatViewModel` giữ `ChatWatcher`. Frame đầu lấy log từ `ChatLogCache` (không spinner). Pause khi rời RESUMED (unwatch), resume watch lại. `denied` = desktop cũ -> `onTerminal` (entries thay bằng `TerminalRoute`). Pane đã đóng = EmptyState `chat_gone`.
- `LazyColumn(reverseLayout)` key `chat-<id>`, `contentType` theo loại, `items(count)` đọc ngược mảng, không copy list. Đang ở đáy thì item mới tự cuộn về 0. Cuộn gần đầu (6 item cuối) thì `loadOlder`, có nút "Load older" (spinner trong nút).
- Markdown: heading 1-3, đoạn, list bullet / số (start giữ), quote, code fence (kit `OrreryCodeBlock`, copy qua `LocalClipboard` + toast), rule, inline bold / italic / code / link (chỉ tô kiểu, không bấm được, như Flutter). Flutter không có bảng nên không làm bảng.
- Items: bubble me (82% màn), AiText + nút "Full text in the terminal" khi `cut`, ToolsLine (mở / đóng, đếm plurals), FilesCard (+/- diff, hàng `outside` không bấm), SysLine, LiveLine (PulseDot, "Editing x", elapsed theo phút), Greeting khi rỗng, WaitLine khi pane asked.
- Điểm gắn cho B4b (đã có sẵn tham số): `ChatSlots(header, strip, composer, list = ChatListSlots(outbox, ask))`, `ChatNav.onOpenFile`, `ChatHomeSlots(strip, top, footer = row menu / reply)`, `ChatHomeNav.onLongPress`, `ChatViewModel.runner` (CommandRunner, toast, `requireFull`). B4b thay `WaitLine` bằng AskCard qua `ChatListSlots.ask`, thêm `send` / outbox vào VM hoặc class riêng.

## Hiệu năng (cổng P-B: chat 2000 dòng)

- Markdown parse + inline chạy trong `ChatUiBuilder` trên `Dispatchers.Default` (`flowOn(work)`), cache theo (id, item) trong `ChatEntryCache`; item không đổi giữ nguyên instance (test `assertSame`), Compose skip.
- JVM (Robolectric, `ChatPerfTest`, máy dev, không phải thiết bị thật): 2000 dòng (1000 trả lời markdown dài ~1 KB) parse + inline 9.2 ms tổng, 0.005 ms/dòng; dựng lại từ cache 0.23 ms; 1 lần parse trả lời 0.015 ms. Cuộn `LazyColumn` 2000 dòng, 60 lần nhảy 7 dòng: median 4.5 ms, p95 11.0 ms (compose + layout headless, KHÔNG gồm raster GPU). Cổng 60 fps trên thiết bị thật chưa đo: cần JankStats (MC-H2). Phần xây `AnnotatedString` trong composition chưa đo riêng, nằm trong số cuộn.

## Emulator

Không verify được trên emulator: `fake_gateway` không có dữ liệu chat (`rg chat` trong `apps/mobile/rust/tests/common` và `examples` không có kết quả), thư mục `target/debug/examples` cũng không có binary. Dựa vào test JVM. Không bật emulator / gateway nào, không có ảnh tạm.

## Khác Flutter

- Code block không tô cú pháp (Flutter dùng `viewers/highlight_lines`, thuộc MC-C); chỉ mono + màu ink.
- Dòng working trong inbox dùng `PulseDot` (kit) thay spinner 11dp.
- Chat home không có `AwaySlot`, nút `queueOpen`, swipe đổi máy, `RowMenuReply` footer (slot có, nội dung B4b / queue), long press mở `PaneActionsSheet` (slot `onLongPress`, chưa nối vì sheet thuộc workspace/ui). More sheet không có Monitor (chưa có route Monitor theo máy) và Tools (viewers MC-C): hàng tự ẩn.
- Model workspace riêng (`ChatWorkspace`, `ChatPane`...) vì luật layer cấm import `workspace.domain`; parse thêm `menu.question`. Cache parse theo identity `view.workspace` giống B1.
- Chuyển sang `ChatHomeRoute` khi máy `chatEnabled` chưa nối: lead nối ở `HomeEntries` / switcher (B4a không đụng).
- `FilesCard` (thuộc chat_files của B4b) đã port đủ vì log có item files; B4b chỉ cần nối `onOpenFile`.
- Header chat tối giản (`ChatHeaderBar`: title, "agent in project", Context %); B4b thay qua `ChatSlots.header`.
- Roborazzi chưa xem bằng mắt (hook giới hạn ảnh), chỉ `verifyRoborazziDebug` so với ảnh vừa ghi.
