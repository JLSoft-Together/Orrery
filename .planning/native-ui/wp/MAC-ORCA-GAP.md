# MAC-ORCA-GAP: app macOS SwiftUI so với SPEC-12 (Orca)

Ngày khảo sát: 20/12/2026. Chỉ đọc, không sửa code, không build. Nguồn chuẩn: `.planning/native-ui/SPEC-12-orca-parity.md` (bảng 36 mục, không phải 30), `SPEC-12b-orca-vung.md` (số đo), `wp/ORCA-OP10-report.md` (danh sách lệch win). Đường dẫn Swift tính từ `apps/mac/Sources/`. Cột "file win" lấy từ cột "File Orrery" của SPEC-12 và gói đã làm (OP1..OP10) của win.

Quy ước trạng thái: **ĐÃ CÓ** đúng số đo SPEC-12b; **MỘT PHẦN** có thành phần nhưng lệch số hoặc thiếu một phần; **CHƯA** không thấy trong mac; **BỎ QUA** theo SPEC.

Mac đang dùng token `OrreryUI/Theme/Tokens.swift` (enum `Size`, `Space`, `Radius`, `IconSize`). Các hằng chính: rail 264, row 32, tab 28, tabStrip 36, paneHead 34, statusBar 28, titleBar 36, button 28, chip 24, tabMax 210, palette 560, dialog 640, toast 360, codeRow 18, treeRow 24, readable 560, Radius.dialog 18, Radius.card 12, Radius.control 8.

## 1. Bảng 36 mục SPEC-12

| # | mục | trạng thái mac | file:line mac | file win tương ứng đã làm | ghi chú |
|---|---|---|---|---|---|
| 1 | Theme mặc định + 2 theme `neutral-*` | MỘT PHẦN | `OrreryUI/Theme/ThemeStore.swift:127` (mặc định `.orreryDark`), `:175`; `OrreryUI/Theme/ThemeCatalog.swift:30` | OP1: `ui/theme.rs:91`, `ui-base/src/theme/*` | `neutral-light` / `neutral-dark` đã có trong core `apps/core/crates/ui-base/src/theme/generated.rs:4383-4384`. Mac lấy catalog qua bridge nên có thể đã hiện trong picker (chưa chạy xác nhận). Mặc định vẫn `orrery-dark`, chưa đổi. |
| 2 | Font Geist | CHƯA | `OrreryUI/Fonts/FontSelection.swift:4-6` (mặc định `system`), `OrreryUI/Fonts/FontRegistry.swift:6` | OP1: `ui/fonts.rs`, `ui/fonts_data.rs` | Không có Geist trong `OrreryUI/Fonts`. Cần bundle font + đăng ký `FontRegistry`. |
| 3 | Titlebar tự vẽ h36, nút cửa sổ 46×36 | MỘT PHẦN | `AppShell/Windows/MainWindowController.swift:13,30,34` (`fullSizeContentView`, `titlebarAppearsTransparent`, `unifiedCompact`); `Router/AppModel.swift:72` (`TitleChrome` h36); `AppShell/AppController.swift:299` (nút đèn giao thông native) | OP3: `window/frame.rs`, `os/dwm.rs`, `app/root.rs` | Chiều cao 36 có. Nút cửa sổ vẫn là của macOS, chưa vẽ 46×36 kiểu Orca. |
| 4 | Thẻ nội dung bo 8 trên khung xám, đệm 6 | MỘT PHẦN | `FeatureWorkspace/Views/Canvas/CanvasPaneChrome.swift:36` (bo `Radius.card` 12); `OrreryUI/Theme/PaneChrome.swift:5,15` (`cardRadius` theo theme) | OP3: `app/root.rs:323` | Pane có thẻ bo. Chưa thấy khung ngoài đệm 6 và bo 8. Bo đang là 12, không phải 8. |
| 5 | App rail w40 (cột icon, nút 28) | MỘT PHẦN | `FeatureRail/Views/RailView.swift:39-42` (mode `.icons`), `:87-103` (appRow: search, inbox, orbit, settings, help) | OP3: `app/app_rail.rs` (file mới) | Rail thu icon có sẵn nhưng là chế độ của rail 264, không phải cột 40 riêng. |
| 6 | Sidebar phải 350 cho Changes / Files / Git log | CHƯA | `Router/RootView.swift:197-201` (`PaneContent` mở 3 tool thành tab pane), `FeatureWorkspace/Views/WorkspaceView.swift:118` (`openTool`) | OP3/OP5: `features/workspace/tools.rs`, `app/root_tools.rs` | Mac vẫn mở 3 công cụ thành tab trong pane. Thiếu sidebar phải 350 (min 220). |
| 7 | Tab h26 bo 8, min 88 max 220, vạch ngăn, nút đóng khi hover | MỘT PHẦN | `OrreryUI/Kit/PaneKit.swift:51` (fill active/hover), `:56` (`pane.tabHeight` theo theme), `:58` (viền pill khi active); `OrreryUI/Theme/Tokens.swift` `tabMax` 210 | OP2/OP5: `ui/kit/tab.rs`, `tabstrip.rs` | Max 210 (cần 220), không có min 88. Viền khi active không có trong Orca. Chưa thấy vạch ngăn và nút đóng hover. |
| 8 | Header pane h24, gộp thanh agent | CHƯA | `FeatureWorkspace/Views/WorkspaceView.swift:142`, `FeatureGit/Views/ChangesView.swift:79`, `FeatureFiles/Views/FilesView.swift:75`, `FeatureGit/Log/GitLogView.swift:36` (`Size.paneHead` 34) | OP5: `features/workspace/render.rs`, `agent_bar.rs` | Header 34 ở mọi pane, không gộp. Thanh agent riêng chưa đo. |
| 9 | Settings thành trang trong cửa sổ chính, cột max 720 | CHƯA | `AppShell/Windows/SettingsWindow.swift:22,68-71` (NSWindow riêng); `FeatureSettings/SettingsView.swift:15,27`; `OrreryUI/Theme/Tokens+Settings.swift:4-5` (nav 212, cột max 760) | OP8: `app/settings_win.rs`, `features/settings/*` | Settings vẫn là cửa sổ riêng. Cột 760 (cần 720), nav 212 (cần 256). |
| 10 | Terminal 14px, dòng 1.0, con trỏ khối, nền #282c34 | MỘT PHẦN | `FeatureTerminal/TerminalRegistry.swift:31` (`fontSize` 13); `FeatureTerminal/TermTheme.swift:9,11` (nền và caret lấy từ theme) | OP1/OP5: `vm/prefs.rs:10`, `term/font.rs:5`, `ui/term_palette.rs` | Cỡ còn 13 (cần 14). Nền và con trỏ theo theme, chưa đo line height. Không đụng cỡ người dùng đã lưu. |
| 11 | Rail 280, project h28, agent h24, thẻ worktree 2 dòng, thụt 10 | MỘT PHẦN | `FeatureRail/Model/RailWidth.swift:15` (dùng `Size.rail` 264); `FeatureRail/Views/RailView.swift:148` (`Size.row` 32); `FeatureRail/Views/RailRowView.swift:18` (thụt `treeIndent` 10, đúng) | OP4: `features/rail/*` | Thụt 10 đúng. Rộng 264 (cần 280), hàng 32 (cần 28 project, 24 agent). Thẻ 2 dòng chưa thấy. |
| 12 | Hàng chọn 7.5% / 9%, hover 4.5% / 5.5% | CHƯA | `OrreryUI/Kit/ListRow.swift:59` (`p.selected` / `p.hover`) | OP4: `ui/kit/list_row.rs`, `ui/chrome.rs` | Dùng tint chung, chưa có tint riêng cho rail. |
| 13 | Icon trạng thái: vòng quay, bong bóng hỏi, tick | MỘT PHẦN | `OrreryUI/Kit/StatusBadge.swift:32` (`symbolEffect .rotate` khi `.working`), `:68-99` (chấm tròn 8); `OrreryUI/Kit/Icon.swift:146-152` (map `Status`); `OrreryUI/Kit/Spinner.swift:4-51` | OP2: `vm/status.rs`, `ui/kit/status.rs`, `ui/kit/spinner.rs` | Có icon và chữ. Chưa đối chiếu hình từng trạng thái với Orca (vòng cung 12 bước, bong bóng hỏi). |
| 14 | Status bar h24 px14, cụm quota 11 | CHƯA | `Router/StatusBarView.swift:29` (`Size.statusBar` 28), padding `Space.xl` 12 | OP3: `features/statusbar/view.rs:65` | Cao 28 (cần 24), đệm 12 (cần 14). |
| 15 | Nút 4 cỡ 36 / 32 / 28 / 24, chữ 14 hoặc 12 | CHƯA | `OrreryUI/Kit/Button.swift:102` (một cỡ `Size.button` 28), `:4` (variant primary, secondary, ghost, danger) | OP2: `ui/kit/button.rs` | Chỉ một cỡ 28. Thiếu cỡ lg 36, md 32, sm 28, xs 24. |
| 16 | Menu bo 12 p6 min 176, hàng 26 | CHƯA | `OrreryUI/Kit/Popover.swift:24,49` (`MenuEntry`, `KitMenuButton`, `fixedSize`); `OrreryUI/Kit/Select.swift:55` (NSMenu) | OP2: `ui/kit/menu.rs` | Chưa có token menu riêng: hàng, min rộng, bo 12. |
| 17 | Dialog bo 10, 420 / 480 / 520 / 680, p20, không vạch | CHƯA | `OrreryUI/Kit/Dialog.swift:48-49` (một cỡ `Size.dialog` 640, bo `Radius.dialog` 18); `OrreryUI/Theme/Tokens.swift` có `planDialog` 720×560, `pickerDialog` 560×440 | OP2: `ui/kit/dialog.rs`, `form.rs` | Một cỡ 640, bo 18 (cần 10). Thiếu bộ cỡ 420 / 480 / 520 / 680. Vạch đầu chân chưa kiểm. |
| 18 | Tooltip nền ink, chữ canvas, mũi tên, trễ 600 | MỘT PHẦN | `OrreryUI/Kit/Tooltip.swift:8` (`delayMs` 400), `:46` (bo `Radius.control` 8) | OP2: `ui/kit/tooltip.rs` | Trễ 400 (cần 600). Chưa thấy mũi tên. Màu nền chưa kiểm. |
| 19 | Toast w416, bo 10, đệm 14/16, X tròn | MỘT PHẦN | `OrreryUI/Kit/Toast.swift:50-52` (đệm 12/8, `Size.toast` 360) | OP2: `ui/kit/toast.rs` | Rộng 360 (cần 416). Đệm chưa khớp. |
| 20 | Palette w660, hàng nhỏ, bo 14, ô gõ h48, chân gợi ý phím | MỘT PHẦN | `OrreryUI/Kit/CommandPalette.swift:137` (`PopoverCard` `Size.palette` 560), `:143` (ô gõ `Size.field` 44), `:205-216` (`hintBar`, có chân gợi ý phím) | OP2/OP8: `features/palette/render.rs`, `ui/kit/command.rs` | Có chân gợi ý phím. Rộng 560 (cần 660), ô gõ 44 (cần 48), bo chưa đo. |
| 21 | Hàng file Changes h24, thư mục 11, hover 40%, chọn 60% | CHƯA | `FeatureGit/Views/ChangesFileList.swift:17-23` (đệm `Space.sm`, không có chiều cao cố định) | OP6: `features/changes/render.rs` | Hàng theo padding, không có h24. |
| 22 | Diff: nền, gutter, từ đổi là 3 mức, full width bo 0 | MỘT PHẦN | `OrreryUI/Kit/SplitDiffView.swift:209` (added alpha 0.28), `:282`, `:124,134` (hover 0.5) | OP6: `ui/kit/diffview.rs`, `split_diff.rs` | Có nền theo `done`. Chưa tách 3 mức (nền, gutter, từ đổi). |
| 23 | Hàng file tree h26, icon 12 | MỘT PHẦN | `OrreryUI/Kit/Tree.swift:59` (`Size.treeRow` 24), `:60` (thụt `Space.xl + Space.xs`) | OP7: `ui/kit/tree.rs`, `features/files/render.rs` | Cao 24 (cần 26). Icon chưa đối chiếu. |
| 24 | Composer bo 14, chữ 14, đệm 6, gửi là icon | MỘT PHẦN | `OrreryUI/Kit/TextField.swift:42-58` (`PromptBox`, chữ 13, đệm 10/8); `FeatureWorkspace/Views/ChatView.swift:23-28` (nút Gửi có chữ `KitButton` `.send`) | OP5: `features/workspace/chat.rs:103-114` | Nút gửi là nút chữ + icon, chưa phải icon. Chữ 13 (cần 14). Bo chưa đo. |
| 25 | Cột chat max 736, chữ 14 / 1.625, user 80% bo 14 | CHƯA | `FeatureWorkspace/Views/ChatView.swift:87` (`Size.readable` 560), `OrreryUI/Theme/Tokens.swift` (`TypeStyle.body` 13) | OP5: `features/workspace/chat.rs`, `ui/tokens.rs:73` | Cột 560 (cần 736). Chữ 13 (cần 14). Bong bóng user chưa thấy. |
| 26 | Đường chia 1px seam, hover dải 6% + vạch 2, trễ 200 | MỘT PHẦN | `OrreryUI/Kit/SplitDivider.swift:16` (dải 8), `:18` (hover); `FeatureWorkspace/Views/Canvas/CanvasDivider.swift:22-30` (vạch 2 khi hover) | OP5: `ui/kit/drag.rs`, `splitter.rs` | Có vạch 2 khi hover. Chưa có trễ 200 ms, dải hover 6% chưa thấy. |
| 27 | Pane không focus mờ .9 (terminal) | CHƯA | `FeatureWorkspace/Views/Canvas/CanvasPaneChrome.swift:14`, `StageBar.swift:94` (chỉ có `.transition(.opacity)`, không có opacity theo focus) | OP5: `features/workspace/render.rs:121` | Chưa có. |
| 28 | Switch 36×20 (gọn 24×14) | CHƯA | Không thấy switch trong `OrreryUI/Kit` (`Toggles.swift` có checkbox, radio, slider) | OP2: `ui/kit/toggle.rs` | Thiếu switch kiểu Orca. |
| 29 | Checkbox 16, radio 16 | CHƯA | `OrreryUI/Kit/Toggles.swift:38,88` (checkbox và radio cùng `Size.radio` 14) | OP2: `ui/kit/toggle.rs:154-163` | Cần 16 cho cả hai. |
| 30 | Ô nhập có viền bo 8, h36 / 28 | CHƯA | `OrreryUI/Kit/TextField.swift:42-64` (không thấy viền hay stroke) | OP2: `ui/kit/input.rs:202-212` | Ô nhập không khung. Xem thêm lệch 8 của OP10. |
| 31 | Làn git log 11, r 3.5, nét 1.5, 5 màu | MỘT PHẦN | `FeatureGit/Log/GraphCellLayout.swift:16` (làn 12), `:17` (đệm 8), `:45-53` (8 màu `model8Color`) | OP6: `ui/kit/log_graph.rs:5-10` | Làn 12 (cần 11). Có màu nhưng chưa đúng bảng 5 màu Orca. |
| 32 | Phím tắt h20 min 24, viền mờ | CHƯA | `OrreryUI/Kit/Chip.swift:98` (`Size.kbd` 18) | OP2: `ui/kit/controls.rs` | Cao 18 (cần 20), chưa có min 24. |
| 33 | Scrollbar: tay nắm 6, 28% / 48% | CHƯA | `OrreryUI/Kit/Tree.swift` (`autohidesns`, NSScroller mặc định) | OP1: `ui/theme_component.rs:64-66` | Dùng scroller hệ thống, chưa map màu. |
| 34 | Màn trống: vòng 48 + icon 24 | CHƯA | `OrreryUI/Kit/EmptyState.swift:3` (struct có), `:36-50` (pill skeleton, không có vòng) | OP2: `ui/kit/empty.rs` | Chưa có vòng 48 quanh icon. Chưa kiểm các chỗ dùng `EmptyState` (45 chỗ tham chiếu). |
| 35 | Motion 100 / 120 / 150 / 180 / 200 / 300 | MỘT PHẦN | `OrreryUI/Motion.swift:6-15` (lấy `MotionBridge.tokenMs` từ core) | OP1: `core-vm/src/motion` | Dùng token core chung, chưa kiểm bộ giá trị với Orca. |
| 36 | Giãn chữ body .01em | BỎ QUA | không | không | GPUI 0.3.16 không hỗ trợ (theo SPEC). SwiftUI có `tracking`, nhưng SPEC ghi bỏ qua. |

Trang chỉ có Orrery (Quỹ đạo, Inbox, Usage, Disk, Devices, Run) không có mẫu Orca, không đưa vào bảng.

## 2. Lệch trong ORCA-OP10 (win), kiểm trên mac

| # | lệch win | trạng thái mac | file:line mac | ghi chú |
|---|---|---|---|---|
| 1 | Ô gõ chat hiện khoá thô | KHÔNG LỖI | `ChatView.swift:23` dùng `chat.composer.placeholder` | Mac có chữ gợi ý sẵn trong `OrreryUI/Resources/Localizable.xcstrings`. |
| 2 | Khung palette kéo tới đáy | CHƯA KIỂM | `OrreryUI/Kit/CommandPalette.swift:164` (`padding top field*2`) | Mac dùng `PopoverCard`, không chắc có cùng lỗi. Cần chạy xem. |
| 3 | Header pane tràn khi chia đôi | CHƯA KIỂM | `WorkspaceView.swift:142` | Cần đo ở 1280. |
| 4 | Không có sidebar phải | CHƯA | xem mục 6 | Trùng. |
| 5 | Board Quỹ đạo xếp chip dọc | CHƯA KIỂM | `FeatureOrbit/` | Trang riêng Orrery. |
| 6 | 1 nhóm: dải tab dưới titlebar | CHƯA KIỂM | `FeatureWorkspace/Views/Canvas/StageBar.swift:25` (`tabStrip - 6`) | Titlebar `unifiedCompact` có thể đã gộp, chưa xác nhận. |
| 7 | Dialog: chân nút dồn trái | CHƯA KIỂM | `OrreryUI/Kit/Dialog.swift:18-21` (footer) | Cần xem `footer` ở nơi gọi. |
| 8 | Ô nhập không khung | CHƯA | xem mục 30 | Trùng. |
| 9 | Chip phạm vi palette là segmented | CHƯA KIỂM | `FeaturePalette/PaletteView.swift` | Chưa đọc. |
| 10 | Chip composer lặp ký hiệu "@ @ file" | CHƯA (lệch có) | `ChatView.swift:24-25` (`chat.composer.file` = "@ file", `chat.composer.command` = "/ command" trong `Localizable.xcstrings`) | Icon `.at` và `.slash` cộng với chữ có sẵn ký hiệu. Cùng lỗi với win. |
| 11 | Dòng diff 18 (Monaco 19) | CHƯA (lệch có) | `OrreryUI/Theme/Tokens.swift` `Size.codeRow` 18, dùng ở `OrreryUI/Kit/CodeLineRow.swift:22` | Cần 19 cho diff. |
| 12 | Nhóm "SESSION" viết hoa | KHÔNG ÁP DỤNG | không thấy key `settings.sessions` trong xcstrings mac | Chưa kiểm trang Cài đặt của mac. |
| 13 | Màn trống Files thiếu vòng 48 | CHƯA | xem mục 34 | Trùng. |
| 14 | Chip TODO Files xuống 3 hàng | CHƯA KIỂM | `FeatureFiles/` | Chưa đọc. |

## 3. Gói việc mac độc lập

Bốn gói. Gói A là gốc (token và khung), các gói B, C, D dùng hằng từ A. Ai cần hằng mới trong `OrreryUI/Theme/Tokens.swift` thì báo A, hoặc tạm thêm vào file mới `OrreryUI/Kit/OrcaSizes.swift` để không đụng A. Khi chốt, chỉ A sửa `Tokens.swift`.

Chung: `OrreryUI/Resources/Localizable.xcstrings` là file chung cho mục 10, 12 và chữ mới. Gói nào sửa chuỗi thì ghi vào report, không tự đổi chuỗi của gói khác. Build mac (`xcodegen generate` rồi `xcodebuild` trong `apps/mac`) do chủ nhân tự chạy, agent không build.

### Gói A: khung, token, font, theme (mục 1, 2, 3, 4, 14, 35)
- File chính: `OrreryUI/Theme/{Tokens.swift,Tokens+Color.swift,ThemeStore.swift,PaneChrome.swift}`, `OrreryUI/Fonts/*`, `AppShell/Windows/MainWindowController.swift`, `AppShell/TitleToolbar.swift`, `AppShell/AppController.swift` (nút đèn), `Router/StatusBarView.swift`, `Router/AppModel.swift:72`.
- Việc: đổi mặc định sang `neutral-dark`, bundle Geist, nút cửa sổ 46×36 (thử trước, hỏng thì giữ native), status bar 24, đệm khung 6.
- Chặn bởi: không. Đây là gói gốc.
- Model đề xuất: opus (token và titlebar, giống win OP1 và OP3).

### Gói B: kit điều khiển (mục 15 đến 20, 28 đến 30, 32, 34)
- File chính: `OrreryUI/Kit/{Button,Toggles,TextField,Dialog,Toast,Tooltip,CommandPalette,Chip,EmptyState,Popover}.swift`.
- Việc: thêm cỡ nút 36/32/28/24, switch 36×20, checkbox và radio 16, ô nhập có khung, dialog bộ cỡ 420/480/520/680 bo 10, toast 416, tooltip trễ 600 có mũi tên, palette 660 ô gõ 48, phím tắt 20, vòng 48 cho màn trống.
- Chặn bởi: A (tên hằng mới). Có thể bắt đầu sau khi A khai hằng.
- Model đề xuất: sonnet (đa số là đổi số đo, test layout).

### Gói C: workspace, rail, pane, chat (mục 5, 6, 7, 8, 10, 11, 12, 13, 24, 25, 26, 27 và lệch 10 của OP10)
- File chính: `FeatureRail/**`, `FeatureWorkspace/**`, `OrreryUI/Kit/PaneKit.swift`, `OrreryUI/Kit/SplitDivider.swift`, `FeatureWorkspace/Views/Canvas/CanvasDivider.swift`, `Router/RootView.swift` (`PaneContent`), `FeatureWorkspace/Views/ChatView.swift`.
- Việc: cột app rail 40 riêng, sidebar phải 350 cho Changes / Files / Git log (việc lớn, opus), tab 26 min 88 max 220 và vạch ngăn, header pane 24 gộp thanh agent, rail 280 và hàng 28 / 24, tint chọn và hover riêng, icon trạng thái đúng hình, chat 736 chữ 14, composer bo 14 gửi là icon, đường chia trễ 200, pane không focus mờ 0.9, bỏ ký hiệu lặp trong chip composer.
- Chặn bởi: A và B (nút, tab, chữ).
- Model đề xuất: opus cho sidebar phải và header pane, sonnet cho phần còn lại.

### Gói D: settings, git, files, palette (mục 9, 21, 22, 23, 31 và lệch 9, 11 của OP10)
- File chính: `FeatureSettings/**`, `AppShell/Windows/SettingsWindow.swift`, `FeatureGit/**`, `FeatureFiles/**`, `FeaturePalette/**`.
- Việc: Settings thành trang trong cửa sổ chính (cột 720, nav 256), hàng git và files 24 / 26, diff 3 mức màu (nền, gutter, từ đổi), làn git log 11 và 5 màu, chip phạm vi palette.
- Chặn bởi: A cho hằng chung (`codeRow` 19 cho diff). Gói D không sửa `Tokens.swift`; đổi `codeRow` qua A.
- Model đề xuất: sonnet (mục 9 nên opus vì đổi cấu trúc cửa sổ).

## 4. Chưa kiểm, cần chủ nhân biết

- Không chạy app, không chụp ảnh (theo yêu cầu). Các mục CHƯA KIỂM ở mục 2 cần chạy mac để xác nhận.
- Mục 13 và 16 cần xem hình icon thật và các chỗ dùng menu.
- Cột "file win tương ứng" dựa trên cột File Orrery của SPEC-12 và tên gói OP. Chưa đọc từng report win để xác nhận mục nào win đã xong.
- Số dòng đo là số trong code tại thời điểm khảo sát, không đo bằng máy.
