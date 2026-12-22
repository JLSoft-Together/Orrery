# GAP mac vòng 2 (MAC-N4, 2026-12-23)

Đọc code, không chạy app. `W/` = `apps/win/src/`, `M/` = `apps/mac/Sources/`. Đối chiếu theo đường vào chính (channel, pref, menu, phím), không phải từng chuỗi.
Ngoài phạm vi (agent khác): FeatureDisk, FeatureFiles, `Router/FilesPane.swift`, MCP catalog, Devices trong FeatureRun.

## Đã vá

| Mục | Windows | Trước đó | Mac sau vá |
|---|---|---|---|
| Công tắc toast / loại / giờ yên lặng / kẹt / bỏ quên tới core | `W/vm/notify_sync.rs:33` | lệch: chỉ ghi UserDefaults, core không biết | `M/Router/AppModel+NotifySync.swift:4` |
| Kéo tệp từ Finder, dán path vào terminal | `W/app/root_drop.rs:34` | thiếu: `fileDrop` có nhưng không gắn đâu | `M/Router/AppModel+FileDrop.swift:5` |
| Trả lời chữ câu hỏi mở trong Inbox | `W/features/inbox/nav.rs:111` | thiếu | `M/FeatureInbox/Model/InboxModel.swift:189` |
| Menu session: mở bên cạnh, hiện trong Finder | `W/features/rail/menu.rs:17` | thiếu | `M/Router/AppModel+Orbit.swift:58` |

## 1. Terminal

- Có: tìm trong pane, marks / bookmark, Ctrl+R (`M/Router/AppModel+CmdHist.swift:10`), link Cmd+click (`M/FeatureTerminal/HubTerminalView+Input.swift:21`), copy / dán, dán ảnh cho agent (`M/FeatureTerminal/TermKeys.swift:58`), zoom chữ, khôi phục pane, Enter đánh thức pane parked.
- Cả hai đều không có: menu chuột phải trong terminal, broadcast. Composer chat của Windows chưa nối (`chat.notWired`).
- Đánh thức pane từ điện thoại / MCP: không tới Swift, xem mục ws_wake cuối file.

## 2. Rail, Quỹ đạo, Inbox, bảng theo dõi

- Có: lọc, ghim, snooze, note, rename, turn review, clash, port conflict, tín hiệu thẻ, bulk pin / snooze / đóng (`M/Router/AppModel+Signals.swift:52`), đóng pane khác (menu tab).
- "Chặn lần sau" (quyền): mac có panel quyền trong Agent tools; chưa đối chiếu từng nút.

## 3. History, Usage

- Có: tìm prompt, timeline, tool chưa dùng, resume, recap + CSV / MD, giới hạn, giá. Không thấy thiếu ở mức đường vào chính.

## 4. Settings

- Trang và công tắc: có đủ theo key pref (chỉ lệch `ccm.autoSave.*` là chuỗi, không phải pref).
- Công tắc không có chỗ dùng: đã nối hoặc ẩn ở MAC-N6, xem bảng cuối file.

## 5. Launch, palette, thông báo, menu bar, status bar, gọn, link

- Có: launch + template + recent + worktree, palette, jump, layouts, khôi phục, cửa sổ gọn, status item, footer chip, `agent-monitor://`, ô trả lời trong thông báo.

## 6. Dev tools  - Đã vá ở MAC-N6 (logic viết lại bằng Swift, `M/FeatureAgentTools/DevTools/`).


## Bảng công tắc Settings (MAC-N6)

Công tắc ẩn: bỏ khỏi trang và khỏi tìm trong Settings, `PrefDefs` + giá trị đã lưu + backup giữ nguyên.

| Công tắc | Quyết định | Chỗ nối / lý do ẩn |
|---|---|---|
| keyHints | nối | `KeyHint` ở footer (palette) và chip Inbox |
| minimap | nối | environment `codeMinimap` cho `CodeView`, `CodeEditor` |
| âm thanh | nối | chime khi pane chuyển sang chờ, theo giờ yên lặng; `Notifier.chime` |
| cột app: waiting, done | nối | `SettingsPrefStore.allowsInApp` trong `levelAllows` |
| cột app: stuck, loop, context, limit | ẩn (hiện "-") | mac không phát thông báo loại này |
| shellDone, shellDoneSeconds | ẩn | cần thông báo lệnh xong + chấm tab, chưa có ở cả hai app |
| agentShim | ẩn | `host-core/src/term_hub.rs:91` cố định `shim: Some(true)`; muốn nối phải sửa core |
| fileIcons | ẩn | mac chỉ có một bộ icon |
| dust | ẩn | mac không có hiệu ứng |
| foldMerged | ẩn | rail mac không có nhóm Done |
| devPreviewAutoOpen | ẩn | mac không dò địa chỉ dev server trong terminal |
| contextWarn, costWarn, budget | ẩn | mac không có chỗ đọc ngưỡng |

## ws_wake từ điện thoại / MCP (MAC-N6)

Không tới Swift. Trong core chỉ có `facade::ws_wake` (Swift gọi) đi vào `WorkspaceService::wake`; `remote/` và `mcp/` không gọi. Pane deferred chỉ spawn khi owner mở / focus tab. Cần core:

1. Lệnh điện thoại / MCP nhắm pane đang `Parked` gọi `WorkspaceService::wake`.
2. `wake` phát một event host (ví dụ `ccm:ws-wake` `{keys}`) qua `HostUi::emit`.
3. Mac thêm tên event vào `ChannelEventBridge.forwarded` và gọi `TerminalRegistry` spawn đúng tab (phần Swift làm được ngay khi có event).
