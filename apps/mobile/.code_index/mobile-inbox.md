# apps/mobile Hộp thư (v119, WP mobile polish)

Mở app vào thẳng Hộp thư, trả lời ngay trên dòng "Chờ bạn", header gọn. Nghiên cứu: `.planning/RESEARCH-v119-mobile-ux.md`.

## Mở thẳng Hộp thư (item 1)
- `remote/last_machine.dart`: `LastMachineStore` (`KvLastMachineStore` trên `SecureKv`, khoá `remote.last_machine`; `MemoryLastMachineStore` cho test), `launchMachineId(machines, last, {chatReady})` thuần: máy cuối nếu chưa thu hồi, hoặc đúng 1 máy dùng được, không thì null (rơi về `HomePage`); `chatReady` = hello cache có `chat` (máy cũ không chat thì vào danh sách vì `WorkspaceShell` không có đường về).
- `ui/ui_providers.dart`: `lastMachineStoreProvider`, `launchMachineProvider` (main override), `ActiveMachine.build` ưu tiên launch, `select(id)` ghi máy cuối (unawaited).
- `main.dart`: đọc store, tính `launch`, `OrreryRemoteApp.launchMachineId` -> `home: WorkspacePage` hoặc `HomePage`; icon spike chỉ khi `kDebugMode`.
- `ui/chat/chat_machine_sheet.dart`: pill máy mở sheet (đổi máy = `pushReplacement` `WorkspacePage`, "Ghép máy", "Quản lý máy" = `HomePage(manage: true)`); `switchableMachines` bỏ bản trùng tên + máy thu hồi. `MachineCard(replaceStack)` ở chế độ manage thay cả stack.

## Trả lời ngay trên dòng (item 2, ngoại lệ 6)
- `ui/chat/chat_row_menu.dart`: `rowMenuPlan(pane)` thuần (rail asked + menu; inline khi 1..3 lựa chọn đơn, không `checked` / `submit`, bỏ `other`; nhãn cắt 24 ký tự bằng `cutMenuLabel`; còn lại `inline = false` -> nút "Trả lời" mở chat).
- `ui/chat/chat_row_reply.dart`: `RowMenuReply` (pending + Hoàn tác 3 s `menuActionUndo`, tái dùng `PendingCard` / `SentLine`, gửi `ws.menu {paneKey, sig, index}` sau 3 s; đổi `sig` thì huỷ; lỗi stale / busy -> `pushMenuStale`). Chỉ bấm tay, không tự trả lời; offline thì nút tắt.
- `chat_home_row.dart` `ChatInboxRow(footer)`, `chat_home_page.dart` dựng footer cho hàng `row.waiting`.

## Header Hộp thư (item 3)
- Chỉ pill + "..." (`home-more`) + "+" (`home-new`); bỏ chữ "Hộp thư" 30px, icon tìm, icon Shell mới (còn trong sheet "+").
- `ui/chat/chat_home_search.dart`: `showInboxSearch(total, query)` (> 8 session hoặc đang có query), `InboxSearchField`; list tự cuộn qua ô tìm 1 lần (kéo xuống để hiện).

## Dòng sạch (item 4)
- `ui/chat/chat_plain.dart`: `plainLine` (bỏ `**`, backtick, `#`, link, bullet, fence; giữ snake_case), `sameName`; `rowLastText` dùng cho câu cuối + câu hỏi; project ẩn khi trùng title.

## Header chat (item 5)
- `chat_header.dart`: bỏ nút terminal (còn trong "..." `chat-sheet-toggle`), `showContextRing(pct)` từ `contextRingMin = 70`, hai bên header rộng 52 (96 khi có vòng), project ẩn khi trùng title.

## Test
launch_machine_test, inbox_reply_test, inbox_header_test, inbox_rows_test, chat_header_test.
