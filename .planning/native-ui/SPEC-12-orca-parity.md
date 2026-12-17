# SPEC-12: UI native giống Orca

Bản 1, 18/12/2026. Gói ORCA-SPEC15. Căn cứ: `DECISIONS.md` mục 2026-12-18. Nguồn đo: `D:\work\ref\orca` commit `d58d4e16`, chỉ đọc.

| File | Nội dung |
|---|---|
| `SPEC-12a-orca-token-chu.md` | Phần 1, 2: token màu, đổ bóng, bo góc, font, bậc chữ |
| `SPEC-12b-orca-vung.md` | Phần 3: số đo từng vùng kèm `file:line` của Orca |
| File này | Phần 4, 5, 6: bảng chênh lệch, chia gói, cách kiểm, việc main phải quyết |

Giữ nguyên, không theo Orca: thụt lề cây hẹp (10px), dòng diff full width bo 0, trạng thái luôn có icon + chữ, không blur, không gradient. Không chép tên, logo, ảnh, chữ quảng bá của Orca.

## 1. Bảng chênh lệch

Đường dẫn Orrery tính từ `apps/win/src/`. Số đo Orca lấy ở SPEC-12b.

### Mức cao: nhìn là thấy khác ngay

| # | Orrery hiện tại | Orca | Việc cần làm | File Orrery |
|---|---|---|---|---|
| 1 | Mặc định `galaxy` #000 / `orrery-light`, màu nhấn cam | Xám trung tính, nhấn đen / trắng | Thêm 2 theme, đổi mặc định | `ui/theme.rs:91`, `ui-base/src/theme/*` |
| 2 | Segoe UI Variable Text | Geist | Bundle Geist, đổi `ui_family` | `ui/fonts.rs:13,40,64`, `ui/fonts_data.rs` |
| 3 | Titlebar của Windows, chỉ tô màu qua DWM | Titlebar tự vẽ h36, nút cửa sổ 46×36 | `TitlebarOptions` trong suốt, vẽ nút, giữ snap layout | `window/frame.rs:79`, `os/dwm.rs:61`, `app/root.rs` |
| 4 | Các vùng xếp phẳng, không có khung | Nội dung là thẻ bo 8 nằm trên khung xám | Bọc vùng chính bằng thẻ, đệm 6 | `app/root.rs:323` |
| 5 | Không có app rail | Cột icon w40, nút 28 | Thêm cột icon, chuyển mục trang vào đó | `app/root.rs`, file mới `app/app_rail.rs` |
| 6 | Changes, Files, Git log mở thành tab công cụ trong workspace | Nằm ở sidebar phải 350, có tab icon | Thêm sidebar phải chứa 3 view này | `app/root.rs`, `features/workspace/tools.rs`, `app/root_tools.rs` |
| 7 | Tab viên thuốc bo tròn hết, có viền, max 210 | h26 bo 8, không viền, min 88 max 220, vạch ngăn | Đổi dáng, thêm min, vạch, nút đóng hiện khi hover | `ui/kit/tab.rs:13-37`, `ui/kit/tabstrip.rs:244-277` |
| 8 | Header pane h34 + thanh agent h32 | Một header h24 chữ 11 | Gộp 2 thanh, h24 | `ui/kit/tab.rs:39`, `features/workspace/render.rs:85-132`, `agent_bar.rs:122` |
| 9 | Settings là cửa sổ riêng 940×660 | Trang trong cửa sổ chính, cột max 720 | Chuyển thành trang | `app/settings_win.rs`, `features/settings/{frame,view}.rs` |
| 10 | Terminal 13px, dòng 1.25, con trỏ thanh, nền đen | 14px, dòng 1.0, con trỏ khối, nền #282c34 | Đổi mặc định theo theme mới | `vm/prefs.rs:10`, `term/font.rs:5`, `term/session.rs:16`, `ui/term_palette.rs` |

### Mức vừa

| # | Orrery hiện tại | Orca | Việc cần làm | File Orrery |
|---|---|---|---|---|
| 11 | Rail rộng 264, hàng h32 | 280, project h28, dòng agent h24, thẻ worktree 2 dòng | Đổi chiều cao, thẻ bo 10, giữ thụt 10 | `features/rail/{render,rows,shape,project}.rs`, `ui/kit/list_row.rs:34` |
| 12 | Hàng chọn tô `fill_strong`, hover `hover` | Chọn 7.5% / 9%, hover 4.5% / 5.5% | Tint riêng cho rail | `ui/kit/list_row.rs:45`, `ui/chrome.rs:44` |
| 13 | Icon trạng thái tĩnh theo `Status` | Vòng cung quay, bong bóng hỏi, tick | Thay icon, giữ chữ | `vm/status.rs:54-60`, `ui/kit/status.rs`, `ui/kit/spinner.rs` |
| 14 | Status bar h28 px12 | h24 px14, cụm quota 11 | Đổi số, nền khung | `features/statusbar/view.rs:65` |
| 15 | Nút 1 cỡ h28 chữ 12 | 36 / 32 / 28 / 24, chữ 14 hoặc 12 | Thêm cỡ `lg`, `md`, `sm`, `xs` | `ui/kit/button.rs:156-184` |
| 16 | Menu bo 12 p4 w220, hàng h32, icon 14 | bo 12 p6 min 176, hàng h26 | Hàng menu tách khỏi `list_row` | `ui/kit/menu.rs:51-88`, `ui/kit/surface.rs:61-68` |
| 17 | Dialog bo 18, 640 / 400, đầu và chân có vạch | bo 10, 420 / 480 / 520 / 680, p20, không vạch | Đổi khung, thêm cỡ | `ui/kit/dialog.rs:19-46`, `ui/kit/form.rs:106` |
| 18 | Tooltip nền `control` có viền, trễ theo GPUI | Nền `ink`, chữ `canvas`, có mũi tên, trễ 600 | Đảo màu | `ui/kit/tooltip.rs:72-94` |
| 19 | Toast w360 | w416, bo 10, đệm 14/16, X tròn ở góc | Đổi khung | `ui/kit/toast.rs:185-219` |
| 20 | Palette w560, hàng h52, bo 18 | w660, hàng nhỏ hơn, bo 14, ô gõ h48 | Đổi số, thêm chân gợi ý phím | `features/palette/render.rs:13-106`, `ui/kit/command.rs:235-306` |
| 21 | Hàng file trong Changes dùng hàng chung | h24, thư mục 11 muted, hover 40%, chọn 60% | Hàng riêng | `features/changes/render.rs:15-98` |
| 22 | Diff nền theo `diff-*-soft` | Nền, gutter, từ đổi là 3 mức | Dùng 3 khoá mới, giữ full width | `ui/kit/diffview.rs`, `ui/kit/split_diff.rs` |
| 23 | Hàng file tree h32, icon 14 | h26, icon 12 | Đổi số | `ui/kit/tree.rs`, `features/files/render.rs` |
| 24 | Composer bo 8, chữ 13 | bo 14, chữ 14, đệm 6, gửi là icon | Đổi khung | `features/workspace/chat.rs:103-114` |
| 25 | Chat max 640, chữ 13 | Cột 736, chữ 14 / 1.625, user 80% bo 14 | Đổi số | `features/workspace/chat.rs`, `ui/tokens.rs:73` |
| 26 | Đường chia 1px `line`, hover tô `focus` 25% | 1px `seam`, hover dải 6% + vạch 2 | Đổi màu, thêm trễ 200ms | `ui/kit/drag.rs:46-53`, `ui/kit/splitter.rs:121-129` |
| 27 | Pane không focus không mờ | opacity .9 cho terminal | Thêm, chỉ áp terminal | `features/workspace/render.rs:121` |

### Mức thấp

| # | Orrery hiện tại | Orca | Việc cần làm | File Orrery |
|---|---|---|---|---|
| 28 | Switch 30×18 núm 14 | 36×20, gọn 24×14 | Đổi số | `ui/kit/toggle.rs:150`, `ui/tokens.rs:112` |
| 29 | Checkbox 15, radio 14 | 16, 16 | Đổi số | `ui/kit/toggle.rs:154-163` |
| 30 | Ô nhập gạch chân, không khung | Có viền bo 8, h36 / 28 | Thêm kiểu có khung | `ui/kit/input.rs:202-212` |
| 31 | Làn git log 12, đệm 8 | Làn 11, r 3.5, nét 1.5 | Đổi làn, thêm 5 màu | `ui/kit/log_graph.rs:5-10` |
| 32 | Phím tắt h18 có viền đậm | h20 min 24, viền mờ | Đổi số | `ui/kit/controls.rs:75-88` |
| 33 | Scrollbar theo gpui-kit | Tay nắm 6, bo 0, 28% / 48% | Map màu | `ui/theme_component.rs:64-66` |
| 34 | Trống: icon 24 | Vòng 48 + icon 24, 14/500 | Thêm vòng | `ui/kit/surface.rs:96`, `ui/kit/empty.rs` |
| 35 | Motion 80 / 150 / 220 / 320 | 100 / 120 / 150 / 180 / 200 / 300 | Giữ token, chỉnh theo từng chỗ nếu lệch > 40ms | `core-vm/src/motion` |
| 36 | Không có giãn chữ | body .01em | Bỏ qua, GPUI 0.3.16 không hỗ trợ | không |

Trang chỉ Orrery có (Quỹ đạo, Inbox, Usage, Disk, Devices, Run): không có mẫu ở Orca. Mặc theo luật: nền `canvas`, đầu trang h36, thẻ bo 14 viền 1, hàng h24 hoặc h28, nút và badge theo mục 11 của SPEC-12b.

## 2. Chia gói

Mỗi gói sở hữu riêng vùng file. Gói nào cần sửa file ngoài vùng thì ghi vào report, không tự sửa. Riêng `ui/tokens.rs` chỉ OP1 sửa: OP1 khai sẵn mọi hằng số ở SPEC-12b để gói sau chỉ dùng.

| Gói | Vùng file sở hữu | Chặn bởi | Model |
|---|---|---|---|
| OP1 token, theme, font | `ui-base/src/{theme,term_palette}/`, `ui-base/tests/theme_*`, `scripts/gen-theme-native.mjs`, nguồn JSON native mới, `assets/fonts/`, `scripts/gen-fonts*.mjs`, `ui/{theme,theme_component,term_palette,fonts,fonts_data,tokens,shape,chrome,motion}.rs`, `tests/{theme_shape,chrome}.rs`, `THIRD_PARTY_NOTICES` | không | opus |
| OP2 kit chung | `ui/kit/{button,controls,chip,card,surface,text,list_row,status,spinner,toggle,segmented,input,textarea,select,form,menu,popover,overlay,dialog,tooltip,tip,toast,empty,feedback,command,sheet*,side_sheet,banner}.rs`, `vm/status.rs`, `tests/kit_*` | OP1 | opus |
| OP3 khung cửa sổ | `window/`, `os/dwm.rs`, `app/` (trừ `settings_win.rs`), `features/statusbar/`, `tests/window_*` | OP1, OP2 | opus |
| OP4 cây sidebar | `features/rail/`, `tests/rail_*` | OP2 | sonnet |
| OP5 workspace, terminal, chat | `features/{workspace,agent}/`, `ui/kit/{tab,tabstrip,drag,split,splitter}.rs`, `term/`, `vm/prefs.rs`, `tests/term_paint*` | OP2 | opus |
| OP6 changes, diff, git log | `features/{changes,gitlog}/`, `ui/kit/{diff*,split_diff*,split_select,log_graph}.rs`, `tests/{diff_*,changes_*,git_log,gitlog_refs}` | OP2 | sonnet |
| OP7 files, editor, markdown | `features/{files,quickopen}/`, `ui/kit/{code*,editor*,markdown,tree,minimap}.rs`, `tests/files_*` | OP2 và gói WIN-FILESEL14 đã commit | sonnet |
| OP8 settings, palette, launch | `features/{settings,palette,launch}/`, `app/settings_win.rs`, `tests/{settings_*,palette_win,launch_*}` | OP3 (cần chỗ đặt trang) | sonnet |
| OP9 trang riêng Orrery | `features/{orbit,inbox,usage,disk,devices,devtools,run,resources,history}/`, test tương ứng | OP2 | sonnet |
| OP10 soát parity | `tests/{orca_parity,scene_shots}.rs`, `tests/scene_support/`, `apps/e2e-native/scenarios/shots/` | tất cả | opus |

Thứ tự: OP1, rồi OP2, rồi OP3 + OP4 + OP5 + OP6 + OP9 song song, rồi OP7 + OP8, cuối là OP10. Số gói chạy cùng lúc theo giới hạn máy, không chạy 2 lượt cargo một lúc.

### Nghiệm thu từng gói

| Gói | Điều kiện đo được | Scene cần chụp |
|---|---|---|
| OP1 | Mỗi khoá ở SPEC-12a 1.2, 1.4 đúng hex trong test; `contrast_report` không lỗi; 28 biến thể cũ không đổi 1 giá trị nào; prefs có `theme` thì không đổi, không có thì ra theme mới; chữ "Ắ ợ ữ Đ ₫" có glyph | `shell-empty`, `shell-workspace`, 2 theme, en + vi |
| OP2 | Test layout: nút 36 / 32 / 28 / 24, hàng menu 26, dialog 420 bo 10, toast 416, switch 36×20; trạng thái nào cũng có icon + chữ | gallery kit, `dialog-jump` |
| OP3 | Titlebar 36, nút 46×36, rail 40, status bar 24; kéo, double-click, snap layout, Alt+F4, thu về tray chạy đúng; sidebar phải nhớ rộng, min 220 | `shell-empty`, `shell-monitor`, `shell-workspace` |
| OP4 | Project 28, agent 24, rộng 280; `TREE_INDENT` vẫn 10; tên dài có tooltip | `rail`, `win-rail-filter`, `win-rail-project-menu` |
| OP5 | Strip 36, tab 26 min 88 max 220, header 24, đường chia 1; cỡ chữ người dùng đã lưu không bị đổi; perf gõ không giảm | `shell-workspace`, scene chat mới |
| OP6 | Hàng 24; dòng diff full width, bo 0, không khe; 3 mức màu diff đúng | `git-diff`, `git-log`, `win-diff-inline`, `win-diff-split`, `win-gitlog` |
| OP7 | Hàng 26; chọn chữ và copy vẫn chạy | `shell-files`, `win-files-*`, `win-quickopen` |
| OP8 | Cột max 720, hàng ≥ 44, palette 660 | `settings-*`, `dialog-palette`, `win-launch-*` |
| OP9 | Không còn số đo riêng ngoài `ui/tokens.rs`; không tràn ngang ở 375 | `inbox`, `orbit-*`, `devices`, `disk` |
| OP10 | Mục 4 đạt hết, danh sách lệch còn lại có lý do | toàn bộ, 2 theme mới |

## 3. Rủi ro

| Rủi ro | Chi tiết | Cách xử lý |
|---|---|---|
| Trùng tên theme | `mono-light` / `mono-dark` ĐÃ TỒN TẠI: biến thể của palette `mono` (`generated.rs:4073-4074`, `packages/mist-tokens/palettes.ts:48`), màu khác Orca (dark canvas #1e1e1e so với #0a0a0a) | Dùng id mới `neutral-light` / `neutral-dark`. Đè giá trị cũ sẽ đổi màu cả UI Vue và người đang chọn `mono` |
| Mặc định chung với web | `default_theme` (`theme/start.rs:58`) có golden từ web, 126 dòng | Không sửa hàm này, chỉ sửa `ThemeId::for_os` (`ui/theme.rs:91`) |
| Test đếm cứng | 24 bộ (`theme_resolve.rs:81`), `ALL.len() == 28` (`ui/theme.rs:368`), 15 theme có shape riêng (`theme_shape.rs:20`), THEMES, VARIANTS trong `theme_generated.rs` | Cập nhật số có chủ đích, ghi vào report |
| Hình dáng theme | Theme mới cần shape riêng (bo 6 / 8 / 14 / 10) nên `is_frame()` phải là false, kéo theo test shape | Thêm nhóm shape mới, không sửa hằng `Radius` chung |
| Header thấp hơn tab | Test đòi `head_h >= tab_h`, Orca là 24 và 26 | Nới test cho theme mới |
| Contrast | 5 nhóm token Orca không đạt 4.5 | Bảng SPEC-12a 1.3, không hạ ngưỡng |
| Codegen ra cả mac | `gen-theme-native.mjs` sinh cả Swift | Chạy kiểm codegen, build mac để sau |
| Golden ảnh, golden terminal | Dòng 1.0 và cỡ 14 đổi số cột, số hàng PTY | Chỉ đổi khi người dùng chưa lưu cỡ; tạo golden mới cho theme mới |
| Titlebar tự vẽ | Dễ hỏng snap layout, kéo cửa sổ, DPI nhiều màn | Dùng vùng điều khiển có sẵn của GPUI 0.3.16; làm thử trước, hỏng thì giữ titlebar Windows tô `side` |
| File dài | `app/root.rs` đã 398 dòng, max 400 | OP3 tách file trước khi thêm |
| Vùng files đang sửa dở | Nhiều file `features/files`, `ui/kit/code_view.rs`, `markdown.rs` chưa commit | OP7 chờ gói đó xong |

## 4. Cách kiểm giống Orca

### Kiểm bằng test

1. Giá trị token: `ui-base/tests/orca_tokens.rs`, bảng hằng từ SPEC-12a 1.2, 1.4, 1.6, so đúng từng byte gồm alpha. Chỗ cố ý lệch nằm trong danh sách riêng kèm lý do.
2. Không hồi quy: so toàn bộ giá trị 28 biến thể cũ với bản trước khi sửa.
3. Kích thước: `tests/orca_parity.rs`, dựng scene trong `TestAppContext`, đọc bounds của phần tử có id, so với SPEC-12b, sai số ±0.5px. Tối thiểu: titlebar, rail, hàng project, hàng agent, tab, header pane, status bar, nút 4 cỡ, menu, dialog, toast, palette, hàng file, hàng diff.
4. Contrast: `contrast_report` và kiểm cặp chữ / nền theo từng trạng thái hover, chọn.
5. Trạng thái: mọi `Status` đều trả icon và chữ khác rỗng.
6. Chữ: mọi ký tự trong file i18n `vi` và `en` có glyph trong Geist hoặc font dự phòng.

### Chỉ kiểm được bằng mắt

- Độ đậm và độ nét chữ Geist qua DirectWrite so với Chromium.
- Đổ bóng nhiều lớp, viền trong của dialog và popover.
- Nhịp chuyển động: vòng quay 12 bước, mở nhánh cây, dialog phóng 95%.
- Cân bằng chung của khung xám và thẻ nội dung, nhất là dark: `side` #2a2a2a sáng hơn `canvas` #0a0a0a.
- Dải tab hoà với nền terminal #282c34.
- Dáng icon so với lucide nét 1.75.

Orca không được chạy nên không có ảnh chụp để so chồng. Muốn so ảnh thật cần chủ nhân đồng ý cài Orca.

## 5. Ghi công

Tạo `THIRD_PARTY_NOTICES` ở gốc repo (hiện chưa có), gồm: Orca, MIT, "Copyright (c) 2026 Lovecast Inc.", nguyên văn giấy phép, nêu phần đã dùng là token và số đo giao diện; Geist, SIL OFL 1.1. Nếu dùng icon lucide thì thêm ISC.

## 6. Việc main phải quyết

| # | Câu hỏi | Đề xuất |
|---|---|---|
| 1 | Tên theme mới, vì `mono-*` đã có | `neutral-light` / `neutral-dark`, nhãn hiển thị tự đặt |
| 2 | Titlebar tự vẽ | Làm, có thử trước ở OP3 |
| 3 | Sidebar phải cho Changes / Files / Git log | Làm; vẫn cho mở thành tab như cũ |
| 4 | Settings từ cửa sổ riêng thành trang | Làm ở OP8 |
| 5 | Terminal: 14px, dòng 1.0, con trỏ khối | Chỉ đổi cho người chưa chỉnh; dòng 1.0 cần xem dấu tiếng Việt có bị cắt không |
| 6 | Contrast terminal trên nền tối: 3 như Orca hay giữ 4.5 | Giữ 4.5 (dễ đọc, luật tiếp cận) |
| 7 | Thụt lề cây | Giữ 10 theo góp ý của chủ nhân, Orca là 18 |
| 8 | Màu cú pháp Monaco | Để sau, đợt này giữ bảng cũ |
