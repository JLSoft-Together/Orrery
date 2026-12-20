# MAC-P5.13 report: menu tab, đổi tên tab, đóng pane bận, launch, project, dialog (mac)

HEAD 4726e0b7, tay con: subagent. Chi tiết file: `.code_index/mac-launch-tabs.md`.

## Bảng spec

| Mục spec | Mac đã có (trước gói) | Thiếu, làm trong gói | Còn treo |
|---|---|---|---|
| TAB-001..004, 009, 010, 013, 014 | `OrreryUI/Kit/Tabs.swift:9`, `WorkspaceView.swift` (strip, `+`, drag `ws.tab:`), phím tab qua menu Rust | - | scroll mờ mép, pill trượt |
| TAB-005 đổi tên | không | `TabName`, `renameTab`, `TabRenameField`, double click, `PaneTab.renamed` | F2 (cần `KeyMonitor`, file của MAC-FIX-B4) |
| TAB-006 menu tab | không | `TabMenuPlan` + `TabMenu` (chuột phải + nút "...") | Telegram, "tách khỏi tab" (mac không có workspace tab lồng) |
| TAB-007 nút "..." | không | `Tab(onMore:)` hiện khi hover | - |
| TAB-008 "+N" tràn | không | - | treo |
| TAB-011, 012 | không | - | treo (spring load, flash) |
| PHD-001..003, 005, 006, 009, 010 | `PaneHead.swift` (24 px, chip, grip, zoom, menu) | - | - |
| PHD-004, 007, 008, 013..015 | một phần (`PaneHeadMenu`, `PaneHeadPlan`) | - | menu "Thao tác khác" đủ mục, nhãn thiếu MCP, git branch menu: cần FFI `head_actions` (chưa có), treo |
| LAY-001..006, 011 | `LayoutsDialog`, `StageBar`, `PaneLayoutMenu` (P5.12) | - | - |
| LAY-007 | `LayoutsDialog.swift` | - | công tắc "tự chạy agent" chưa kiểm |
| LAY-009, 010 RestorePicker | chỉ `restoreOnStart` | - | treo (cần core `restore` qua FFI) |
| LCH-001 | `NewSessionSheet` (agent, model) | - | - |
| LCH-002 cảnh báo limit | không | `LaunchLimits.soon` 30 phút + `Banner` | - |
| LCH-003, 004 template | không | `LaunchTemplate*`, chip + form tạo / sửa / xoá | prompt chỉ lưu, không gửi (xem dưới) |
| LCH-005 project defaults | không | - | treo |
| LCH-006 Recent | không | `LaunchRecent` max 8 + nhóm "Gần đây" | "Dùng gần nhất" / yêu thích |
| LCH-007, 008 | không | - | treo (Tiếp tục session, hàng mở nhanh) |
| LCH-010 account chip | không | - | treo (chưa có nguồn accounts trong Swift) |
| PRJ-001..004 | palette `projects` (`AppModel+Projects`, Ctrl+Alt+P bước) | - | - |
| PRJ-005 | không | mục "Mở thư mục..." (`NSOpenPanel`) | MRU max 60 đã có (`ProjectMRU`) |
| CLS-001, 004, 005 | toast hoàn tác + reopen (`toastClosed`, `reopenClosed`) | - | - |
| CLS-002 | không | `CloseFlow` + `requestClose` + confirm liệt kê pane bận | - |
| CLS-003, 006, 007 | không | - | treo (cần P6 lưu file, P9) |
| AGC-001, 002 | không | `AgentChoice` + dialog + `WorkspaceModel.chooseAgent` | chưa có nơi gọi (mac chưa có Browser handoff, P8) |
| KEY-009 | menu bar dựng từ spec Rust (`MenuSpec`, `MainMenu`) | - | không đổi |

## Đã làm

- Tab: menu ngữ cảnh + nút "...", đổi tên inline max 60 (`PaneTab.renamed` chặn `retitle` đè), chuyển vào group khác, zoom, dim, đóng các tab khác.
- Đóng pane đang chạy (status `working`) hỏi qua `.confirm` (liệt kê max 5 + "+N"), áp cho nút X, menu tab, phím đóng, "đóng các tab khác".
- Launch: template (max 12, tên 30, prompt 2000, clean khớp core), form tạo / sửa / xoá, Recent (8), cảnh báo limit 30 phút, key `ccm.mac.launch.*`.
- Project: mục "Mở thư mục..." trong palette project.
- Chuỗi en + vi: 32 key mới (`ws.tab.*`, `ws.close.busy.*`, `ws.agentChoice.*`, `launch.template.*`, `launch.soon.*`, `launch.recent`, `projects.browse*`); token `Dim.Launch`.

## Quyết định cần chủ nhân

- Prompt trong template chỉ lưu, KHÔNG gửi khi mở (gửi prompt thuộc ngoại lệ core principle, chưa có mục cho template). Báo main nếu muốn thêm ngoại lệ.
- Model id trong template không nhận ký tự `:` (khác core) vì `AgentCommand.isSafe` chỉ cho chữ, số, `-`, `.`, `_`.

## Test thật (serial, `ORRERY_FONTS_DIR`, `-j 4`)

`swift build --build-tests -j 4` xanh. `swift test --skip-build`: FeatureLaunchTests 20 (13 mới `LaunchExtrasTests`), FeatureWorkspaceTests 108 (11 mới `P513TabFlowTests`), AppShellTests 173, OrreryUITests 240, SceneSnapshotTests 14, 0 lỗi. `mac-arch-check` 25 (không vượt; một vi phạm `RGBA(` mới đã sửa). `index-check` xem dưới.

## Baseline chờ duyệt

Không re-record baseline nào. Chưa thêm scene snapshot cho dialog template / agent choice / menu tab (cần duyệt ảnh native).

## Treo

TAB-008 "+N", TAB-011/012, F2, LCH-005/007/008/010, LAY-009/010 RestorePicker, CLS-003/006/007, PHD-007/008/014/015 (cần FFI `head_actions`, `pane_state`), AGC-001 chưa nối nơi gọi, scene snapshot mới.

## Xử lý bởi main

- F2 đổi tên: thêm vào `AppShell/Menu/KeyMonitor.swift` khi MAC-FIX-B4 xong (gọi `workspace.renamingTabId = focusedTab.id`).
- File chung đã sửa: `Localizable.xcstrings` (chèn 32 key trước `ws.menu.reopen`), `.code_index/_meta.md` (thêm 1 dòng, cắt 3 dòng cũ >260 ký tự để dưới 8 KB), `README.md`.
