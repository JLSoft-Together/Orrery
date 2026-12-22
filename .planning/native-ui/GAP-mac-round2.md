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
- Thiếu: quét lỗi từ output terminal vào thanh Problems (`W/term/problem_scan.rs:88`; mac chỉ quét log Run, `M/FeatureRun/RunModel+Scan.swift:5`).
- Chưa kiểm: đánh thức pane từ điện thoại / MCP (index ghi chưa có tín hiệu host-core tới Swift).
- Lệch nhỏ: thả tệp khi không có terminal, Windows cho chọn agent; mac chỉ báo.

## 2. Rail, Quỹ đạo, Inbox, bảng theo dõi

- Có: lọc, ghim, snooze, note, rename, turn review, clash, port conflict, tín hiệu thẻ, bulk pin / snooze / đóng (`M/Router/AppModel+Signals.swift:52`), đóng pane khác (menu tab).
- Thiếu: bulk gộp nhóm / tách / bỏ chọn (`W/features/rail/menu.rs:52`); menu rail chuyển nhóm / tách (mac có ở menu tab và kéo thả); Compact và Context sources ở menu rail.
- "Chặn lần sau" (quyền): mac có panel quyền trong Agent tools; chưa đối chiếu từng nút.

## 3. History, Usage

- Có: tìm prompt, timeline, tool chưa dùng, resume, recap + CSV / MD, giới hạn, giá. Không thấy thiếu ở mức đường vào chính.

## 4. Settings

- Trang và công tắc: có đủ theo key pref (chỉ lệch `ccm.autoSave.*` là chuỗi, không phải pref).
- Công tắc không có chỗ dùng, cả Windows lẫn mac (`M/FeatureSettings/Pages/SettingsPrefDefs.swift:56`): keyHints, minimap, shellDone + số giây, agentShim, fileIcons, dust, foldMerged, devPreviewAutoOpen, contextWarn, costWarn, budget. Chưa vá: cần owner chọn nối hay ẩn.
- Công tắc cột "app" theo loại, âm thanh: cả hai app không đọc.
- Chưa vá: core đổi notify (toast tự tắt) không phản chiếu ngược vào công tắc (`W/vm/notify_sync.rs` `mirror`); cần thêm `notify` vào `MonitorState`.

## 5. Launch, palette, thông báo, menu bar, status bar, gọn, link

- Có: launch + template + recent + worktree, palette, jump, layouts, khôi phục, cửa sổ gọn, status item, footer chip, `agent-monitor://`, ô trả lời trong thông báo.
- Thiếu: Compact… (handoff + `/compact`, `W/features/agent/prefill.rs:148`): luồng gửi prompt nhiều bước, cần gói riêng.

## 6. Dev tools

- Thiếu: hộp JWT / Base64 / URL / thời gian / đếm / UUID (`W/features/devtools/view.rs:73`, `W/app/root_tools.rs:151`). Logic nằm ở `apps/win/src/vm/devtools.rs`, không ở core-vm: cần chuyển xuống core-vm (ngoài quyền gói này) hoặc viết lại Swift.
