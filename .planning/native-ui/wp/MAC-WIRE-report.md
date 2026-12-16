# MAC-WIRE: nối các phần mac đã làm nhưng chưa gắn

## Đã làm
- Terminal: `AppModel.start()` gọi `wireAppHooks()` (đổi tên 1 dòng, `AppModel.swift` vẫn 300 dòng) trong `Router/AppModel+Terminal.swift`.
  - `onOpenFile`: file nằm trong cwd của pane đang focus thì mở trong pane Files (`openPaletteFile`), ngoài cwd thì reveal Finder, không tồn tại thì bỏ qua.
  - `setParked`: đồng bộ từ rail row core `state == "parked"` (`TerminalWiring.parkedTabIds`), chạy lại khi `core.railRows`, `marksRevision`, `layout.groups` đổi. `TerminalRegistry.syncParked` + `woken`: Enter ở pane parked chỉ wake, không gửi prompt.
  - `onWake`: registry tự bỏ parked cục bộ rồi gọi `onWake`; AppModel không gắn thêm (chưa có ffi wake pane).
  - `onHistory`: không gắn (xem treo).
  - KeyMonitor: `KeyRouter.terminalReserved` (Cmd+F, Cmd+Up, Cmd+Down) `.pass` khi `terminalFocused`, trước cả rebind `matched` và menu chord.
  - `HotBytes.shared.shutdown()` trong `CoreLifecycle.requestQuit` (2 nhánh, trước `host.shutdown()`).
- Tips: `Router/AppModel+Tips.swift`. `perform(_:via:)` (`.key` từ `KeyMonitor` + menu key equivalent, `.mouse` từ hooks workspace newShell / splitRight / closeTab và nút inbox rail), tab / focus theo `NSApp.currentEvent` khi `focusedGroupId` / `focusedTab` đổi. Tip hiện bằng `ToastItem` (icon info, 10 s, nút `tips.gotIt`), chờ toast khác tắt (max 8 s) để không đè toast "pane closed / undo". Pref `ccm.tips` off chặn ở `TipsModel`.
- Dialog Update / What's new / Shortcuts: `SettingsDialogLayer` public, vẽ ở `RootView` overlay cửa sổ chính, bỏ khỏi `SettingsView`; `MenuTarget` mở dialog rồi đưa cửa sổ chính lên; `modalOpen` tính cả `settings.dialog`. Không dùng `AppOverlay` vì `AppModel.swift` đã 300 dòng.
- INB-010: `CommandId.answerNext` (Ctrl+Option+Q, `cmd.answerNext` en + vi, menu View) -> `jumpToNextAnswerable` (`InboxModel.nextAnswerable`, chọn card, mở pane nếu `canOpenPane`).

## File:line chính
- `Router/AppModel+Terminal.swift` (`TerminalWiring`, `wireAppHooks`, `syncParked`, `openTerminalFile`, `jumpToNextAnswerable`); `Router/AppModel+Tips.swift`.
- `FeatureTerminal/TerminalRegistry.swift` (`syncParked`, `wake`, `woken`); `FeatureSettings/SettingsDialogs.swift`, `SettingsView.swift`.
- `AppShell/Menu/{KeyMonitor,MenuTarget,MainMenu}.swift`, `AppShell/Core/CoreLifecycle.swift`; `OrreryUI/Keys/Shortcuts.swift`; `Router/{AppModel,AppModel+Pages,RootView}.swift` (sửa tối thiểu: tên hàm, 1 case, 5 dòng hook + 1 overlay); `Localizable.xcstrings` (`cmd.answerNext`).

## Test thật
- `node scripts/mac-core.mjs` up to date. `swift test`: `AppShellTests` 127 xanh (mới `TerminalWireTests` 9: phím terminal giữ Cmd+F / Up / Down kể cả khi rebind, chord Ctrl+Opt+Q duy nhất và terminal giữ, i18n en + vi, file route, parked ids, tip routing, tips gate `ccm.tips` qua `AppModel`, `perform(via: .key)` retire tip, `answerNext` inbox rỗng). `FeatureNotifyTests` 94 xanh (sửa `SettingsAppearanceAXTests` host thêm `SettingsDialogLayer` vì dialog đã ra khỏi `SettingsView`). Các target còn lại xanh ở lần chạy đủ bộ.
- Không chạy app thật, không chụp ảnh.

## Treo / lệch spec
- Wake pane parked: chưa có ffi wake (core-vm `W::Wake` chưa lộ qua ffi-swift), nên Enter ở pane parked chỉ bỏ trạng thái parked cục bộ tới khi core hết báo parked. Cần ffi `ws_wake`.
- `onHistory` (Ctrl+R picker): chưa có history picker pane (spec WP-08.P5.11 `history_picker`), không gắn; Ctrl+R đi vào shell.
- Mở file ở dòng / cột: `FilesModel.open` chưa nhận vị trí, bỏ `line` / `col`.
- Tips chuột cho `tab` / `focus` suy từ loại event hiện hành (leftMouse vs keyDown), không phân biệt click rail với click pane.
- Menu click không tính tip (chỉ key equivalent), palette chạy lệnh không tính.
- Cần duyệt ảnh native: dialog 3 loại trong cửa sổ chính, toast tip.
