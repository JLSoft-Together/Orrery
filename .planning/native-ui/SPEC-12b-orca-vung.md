# SPEC-12b: số đo từng vùng của Orca

Bản 1, 18/12/2026. Phần 3 của gói ORCA-SPEC15. Màu ghi theo tên token, giá trị hex ở `SPEC-12a-orca-token-chu.md`.

Đường dẫn tính từ `src/renderer/src/` của Orca, `C/` = `components/`, `main.css` = `assets/main.css`, `terminal.css` = `assets/terminal.css`. Đơn vị px. "h" = cao, "w" = rộng, "px / py" = đệm ngang / dọc. Số dòng là dòng ở commit `d58d4e16`.

Quy ước chung cho mọi vùng: chuyển màu 150ms khi không ghi khác; disabled = opacity .5; focus = viền `ring` + quầng 3px `ring` 50%.

## 1. Khung cửa sổ và titlebar

| Phần | Số đo | Nguồn |
|---|---|---|
| Nền khung | `shell-frame`, đệm phải 6 | main.css:1843-1960 |
| Thẻ nội dung | nền `canvas`, viền 1 `sidebar-border`, không viền trên, bo 8; góc phải bo 0 khi dính sidebar phải | main.css:1843-1960 |
| Titlebar | h36, tự vẽ, kéo được; bên trái cùng nền sidebar | main.css:2629-2647 |
| Nút cửa sổ | 46×36, icon `ink-muted`; hover `accent` + `ink`; close hover #c42b1c chữ trắng; 100ms | main.css:2692-2726 |
| Nút thu sidebar | đệm 4/8, bo 4, 150ms, disabled .45 | main.css:2799 |
| Tên app | 12/600, h24 | main.css:2838 |

## 2. App rail (cột icon trái)

| Phần | Số đo | Nguồn |
|---|---|---|
| Cột | w40, nền `shell-frame`, bật mặc định | app-rail-layout.ts:8, default-experimental-settings.ts:14 |
| Nút | 28×28, bo 8, icon 15 nét 1.75, cách 14, đệm trên 8 dưới 4 | AppRail.tsx:350-419 |
| Trạng thái | thường `ink-muted` .8; hover nền chữ 6%; active nền chữ 10% + `ink` | AppRailButton.tsx:7-75 |
| Vạch phải | 1, thụt 10 trên dưới | AppRailFrame.tsx:57 |
| Tooltip | bên phải, cách 6 | AppRailButton.tsx:93 |
| Bản nổi khi tự ẩn | w48, bo 14 | AppRailFrame.tsx:51 |

## 3. Cây sidebar

| Phần | Số đo | Nguồn |
|---|---|---|
| Rộng | 280, min 220, max 500 | orca-profiles/constants.ts:128, C/sidebar/index.tsx:80 |
| Mục nav | 13/500, px8 py6, cách 8, icon 16 nét 1.75 (active 2.25); chữ 60%, hover 8%, active `fill` | C/sidebar/chrome/SidebarNav.tsx:129-300 |
| Đầu nhóm | h32 px8, 12/600, muted 80% | SidebarSectionHeader.tsx:66-113 |
| Hàng project | h28 cách 6, 13/16/600, icon 16 bo 4 | worktree-list/rows/SectionHeader.tsx:243-349 |
| Hàng máy | h32, bo 8, có viền, 12/600 | HostSectionHeader.tsx:108-166 |
| Thụt lề | cây 18, đệm gốc 10, nhóm 10, lề thẻ 4 | rows/indentation.ts:1-29 |
| Thẻ worktree | bo 10, lề trái 4, đệm phải 6, py6 (chỉ tiêu đề: py8), không viền | worktree-card-frame-geometry.ts:12, worktree-card-surface.tsx:85-113 |
| Chữ thẻ | tiêu đề 13/20, meta 11, phụ 10 | template/card-primitives.tsx:104-107 |
| Nền thẻ | hover 4.5% / 5.5% (light / dark); chọn 7.5% / 9%; chỉ đổi opacity, 200ms | main.css:3228-3306 |
| Ô trạng thái | 20, icon 13 | workspace-card/surface/worktree-card-status-lane.tsx:35 |
| Dòng agent | h24 px4 bo 6, 11, cách 4; hover `fill` | worktree-card-compact-agent-row.tsx:324-332, main.css:3533-3543 |
| Mở nhánh | 180ms cubic-bezier(.16, 1, .3, 1) | main.css:3782 |
| Chân | viền trên 1, px8 py6 | SidebarToolbar.tsx:41 |
| Scrollbar | làn 8 | main.css:1395-1435 |

### Icon trạng thái agent

`C/agent/status/AgentStateDot.tsx:104-210`, khung 10 hoặc 12.

| Trạng thái | Hình | Màu |
|---|---|---|
| đang chạy | vòng cung quay, rãnh 25%, nét 1.5 (1.75 từ 12px), 12 bước / giây | `agent-working-text` |
| chờ người dùng | bong bóng dấu hỏi | `agent-question` |
| xong | tick | muted 75%; chưa đọc: tick tròn emerald-500 |
| dừng giữa chừng | ô dừng tròn | muted 75% |
| không xác minh được | vòng tròn nét đứt | amber-500 |
| lỗi | chấm đặc 6 hoặc 8 | `destructive` |
| nghỉ | vòng rỗng nét 1 | muted 60% |

Orca để icon đứng một mình. Orrery bắt buộc có icon + chữ: chữ đặt ở meta 11px cùng hàng.

## 4. Tab

| Phần | Số đo | Nguồn |
|---|---|---|
| Dải tab | h36, đệm 6, cách 6; viền dưới 1 | tab-group/TabGroupPanel.tsx:259 |
| Tab | h26, bo 8, px8, 12/16, min 88 max 220 | tab-bar/strip/tab-width-rules.ts:2-13 |
| Chọn | nền `tab-active`, chữ `ink` | main.css:488, 670 |
| Thường | nền trong suốt, chữ muted; hover 5% / 6% | main.css:203-206, 499, 676 |
| Chọn ở nhóm không focus | nền `tab-active-unfocused`, chữ 82% | main.css:210-217, 503-506 |
| Focus phím | viền 1 | strip/drop-indicator.ts:15-28 |
| Vạch thả | 2px blue-500 | strip/drop-indicator.ts:6-9 |
| Nút đóng | 16×16 bo 6, icon 12; tab thường chỉ hiện khi hover | tab-bar/editor-tabs/EditorFileTabCloseButton.tsx:20 |
| Nút + | 26×26, icon 14 | tab-bar-surface.tsx:223 |
| Vạch ngăn | 1, thụt 6, chỉ giữa 2 tab không chọn | main.css:2160-2189 |
| Tràn | mờ mép 24; thanh cuộn 3, hover 4, 150ms | main.css:1707 |

Dải tab nằm trên pane terminal chỉ lấy màu nền terminal khi nền đó rất tối (luminance ≤ .04) hoặc rất sáng (≥ .9) và cùng sáng / tối với app (`terminal-pane-surface.ts`, main.css:2320-2376). Với #282c34 (luminance .025) thì CÓ lấy.

## 5. Pane và đường chia

| Phần | Số đo | Nguồn |
|---|---|---|
| Thẻ pane | bo 0, viền 1 trong suốt | terminal.css:124-129 |
| Đường chia nhóm | 1 `split-divider`; dải bắt chuột 7; hover / kéo: dải 10 bo 4, nền 6% / 14%, vạch 2, 120ms, trễ 200ms | main.css:290-345, 2387-2537 |
| Mép sidebar | không tô khi hover | main.css:2539 |
| Đường chia terminal | 3, 100ms | terminal.css:39-100 |
| Pane không focus | opacity .9, 140ms | terminal-pane-opacity.ts:1 |

## 6. Header terminal và status bar

| Phần | Số đo | Nguồn |
|---|---|---|
| Header | h24, đệm 0 8 0 4, 11/500 | terminal.css:312-470 |
| Chữ header | trên nền tối trắng 49%, active 58%; trên nền sáng #18181b 59%, 60% | terminal.css:312-470 |
| Nhãn nhỏ | h16 px6, 10/500, bo full | terminal.css:443-455 |
| Ô sửa tên | nền 4% | terminal.css:323, 707 |
| Đệm terminal | 4 | terminal.css:738-742 |
| Status bar | h24, px14, cách 16, 12, nền `shell-frame` | status-bar/StatusBarSurface.tsx:92 |
| Cụm quota | 11, cách 12; thanh 48×6 | StatusBarUsageArea.tsx:105-218 |
| Nút | 20×20, bo 4, viền | StatusBarSurface.tsx:134 |
| Menu chi tiết | w440 | StatusBarUsageArea.tsx:177, usage/ProviderDetailsMenu.tsx:150 |

Chữ trắng 49% trên #282c34 thấp hơn 4.5: Orrery dùng `ink-muted` cho header thay vì copy opacity.

## 7. Chat

| Phần | Số đo | Nguồn |
|---|---|---|
| Cột chữ | max 736, lề 12 (từ 640 là 16) | main.css:359, 564; native-chat-appearance.css:121-157 |
| Chữ | 14 / 1.625 `chat-ink` | messages/rows/NativeChatAssistantMessageRow.tsx:97 |
| Khoảng cách dòng transcript | 16 | NativeChatTranscriptRow.tsx:175 |
| Bong bóng user | max 80%, bo 14, viền 1, px14 py10, nền `chat-user` | NativeChatUserBubble.tsx:13 |
| Nút dưới tin user | h24, cách 4, hiện khi hover | NativeChatUserMessageRow.tsx:63 |
| Dòng tool | h min 26, bo 8, 14, icon 14, cách 6; chữ mờ, hover đậm lên | tools/lines/NativeChatToolLine.tsx:118 |
| Kết quả tool | max h256, bo 10, viền `chat-code-line`, p8, mono 12/16 | NativeChatToolOutput.tsx:82 |
| Cụm tool gập | h min 24, py2, 14; tick 12 khi xong | tools/runs/NativeChatToolRun.tsx:176 |
| Dòng diff trong chat | h min 26, hover `accent` 20%; thân max h288, thụt 24 | tools/diffs/NativeChatDiffCard.tsx:75-137 |
| Suy luận | h min 24, spinner 16; thân max h320, thụt 22 | reasoning/NativeChatTurnActivityLine.tsx:156-169, NativeChatReasoningDisclosure.tsx:30 |
| Đang làm | h min 24, 14, chữ mờ, số đều cột | NativeChatWorkingStatus.tsx:99 |
| Vạch chia | 1, chữ 12 ở giữa, cách 12, py8 | NativeChatDividerRow.tsx:15 |
| Thẻ chung | bo 14, viền 1, p12, shadow-xs | NativeChatCardFrame.tsx:34 |
| Trống | vòng 48 nền `accent` icon 24; tiêu đề 14/500; mô tả 12 max 384; cách 12 | host-access/NativeChatEmptyState.tsx:66-88 |

### Composer và thẻ hỏi

| Phần | Số đo | Nguồn |
|---|---|---|
| Vỏ dock | nền `chat-pane`, pt8 pb16 | composer/editor/NativeChatComposerField.tsx:231 |
| Khung | bo 14, viền `composer-line`, nền `composer`, đệm 6 | NativeChatComposerField.tsx:266-276 |
| Ô gõ | 14, px8 py4, min 48, max 8 dòng hoặc theo chiều cao pane | NativeChatComposerField.tsx:343-367 |
| Hàng nút | cách 8; icon 16; gửi = mũi tên lên, dừng = ô vuông 14 | composer/controls/NativeChatComposerActions.tsx:203-207 |
| Bảng gợi ý | bo 10, p4; hàng h32 bo 8 px8, 14; chọn nền chữ 10% / 12% | pickers/NativeChatPickerParts.tsx:106-182 |
| Thẻ câu hỏi | bo 14, viền `primary` 28%; đầu h min 36 nền `primary` 9%, icon 14 | prompts/NativeChatQuestionCard.tsx:315, NativeChatQuestionCardHeader.tsx:58 |
| Lựa chọn | bo 10, px12 py10, cách 10, nền chữ 5%, hover 8%; chọn: `accent` + viền trong 1.5 | NativeChatQuestionOption.tsx:40-97 |
| Ô số | 22×22, bo 8, 12/600 | NativeChatQuestionOption.tsx:73 |
| Nút xác nhận | h32, min w92, bo 10, 13/600 | NativeChatQuestionConfirmButton.tsx:30 |
| Thẻ quyền | icon 14, tiêu đề 14/500; nút h24 px10 12/500 | NativeChatApprovalCard.tsx:205-221, NativeChatApprovalActions.tsx:97 |

## 8. Sidebar phải, changes, git log, files

| Phần | Số đo | Nguồn |
|---|---|---|
| Rộng | 350, min 220; cột icon 40 nếu để dọc | right-sidebar/layout/right-sidebar-width.ts:4-9 |
| Đầu | h36, viền dưới 1, nền `app-canvas`; nhãn 11/600 viết hoa giãn .05em | RightSidebar.tsx:344-352 |
| Tab icon | 28, bo 8, icon 14; chọn nền `tab-active`; có chữ thì 12/500 px8 cách 6 | activity-bar/activity-bar-buttons.tsx:235-278 |
| Chấm trạng thái | 7, viền 1 | activity-bar-buttons.tsx:156 |

### Changes

| Phần | Số đo | Nguồn |
|---|---|---|
| Thanh trên | px12 pt6 pb4, nút 28 icon 14 | source-control/panel/header-toolbar.tsx:137 |
| Thanh phạm vi | h34 px12, chữ 12/500 | panel/change-scope-bar.tsx:153 |
| Đầu nhóm | pt12, h min 24, 12/600 viết hoa chữ 70%; số đếm 11/500; chevron 14 | listing/section-header.tsx:33-58 |
| Hàng file | py4 (cao 24), pr12, cách 4, 12; icon 14; thư mục 11 muted; chữ trạng thái w16 10/700 | listing/uncommitted-entry-row.tsx:126-215 |
| Thụt | 12 mỗi cấp; file 20, thư mục 8 | listing/row-layout.ts:7-9 |
| Nền hàng | hover `accent` 40%, chọn 60%, đang mở 100% | listing/row-layout.ts:11 |
| Nút trên hàng | đè bên phải, hiện khi hover hoặc focus | listing/row-layout.ts:6 |
| Ô commit | min h56, bo 8, px8 py6, 12; lề px12 pb8 | commit/commit-message-composer.tsx:44 |
| Trống | px16 py24, 14/500, mô tả 12 | listing/empty-state.tsx:11 |

Diff: nền dòng thêm 13% / 16%, xoá 11% / 18%; gutter 26% / 30%, 22% / 32%; từ đổi 15% / 20% (main.css:728-775). Vùng đang chọn để ghi chú: `ring` 38%, gutter 26%, vạch trái 3 (main.css:5735-5745). Thẻ ghi chú max 420, đệm 4 24 6 0 (main.css:5753-5763).

### Git log

| Phần | Số đo | Nguồn |
|---|---|---|
| Hàng | 24; làn 11, bo cong 5, nét 1.5, nút r 3.5 | source-control/sync/git-history-graph-svg.tsx:9-14 |
| HEAD / merge | HEAD: vòng r 6.5 + chấm 1.5; merge: vòng r 4.5 rỗng giữa r 2 | git-history-graph-svg.tsx:176-242 |
| File trong commit | py4 pl36 pr12, 12, icon 14; số +/- mono 11; nền muted 20% vạch trái 1 | git-history-commit-files.tsx:37-132 |
| Menu | w224 | git-history-commit-context-menu.tsx:34 |

### Files

| Phần | Số đo | Nguồn |
|---|---|---|
| Thanh công cụ | h28 px8 cách 6, tên 12/500, icon 12 | file-explorer/panel/FileExplorerToolbar.tsx:91 |
| Hàng | h26, bo 6, px8, cách 4, 12; chevron, icon 12 | file-explorer/panel/FileExplorerRow.tsx:149-230 |
| Hover, chọn | hover `accent`; chọn light #e2e2e2 + viền trong, dark `accent` 70% | main.css:3125-3143 |
| Chữ trạng thái | 10/600, bên phải | FileExplorerRow.tsx:259 |
| Kết quả tìm | hàng 24 / 28 / 20 | file-explorer/combined-search/CombinedSearchResults.tsx:12-15 |
| Đang tải, lỗi, trống | spinner 16 hoặc chữ 11 giữa khung | tree/FileExplorerTreeStatus.tsx:79-128 |
| Đầu editor | min h32, đệm 3/14, đường dẫn mono 12 muted | main.css:2898-2943 |

## 9. Settings

| Phần | Số đo | Nguồn |
|---|---|---|
| Bố cục | chiếm cả vùng chính, không phải dialog; nav trên nền khung, thân là thẻ bo góc | main.css:2067-2089 |
| Mở | 180ms ease-out, trượt 8 | main.css:4297-4381 |
| Đầu nav | h48 px12, nút quay lại h32 | settings/navigation/SettingsSidebar.tsx:226 |
| Mục nav | h min 32, bo 8, px12 py4, 13/20, icon 16; chọn `fill` + 500; hover 70% | SettingsSidebar.tsx:203-206 |
| Nhóm nav | nhãn 12/500 chữ 65%, cách nhóm 20 | SettingsSidebar.tsx:290-299 |
| Ô tìm | h32, icon 16 | SettingsSidebarSearch.tsx:50-60 |
| Breadcrumb | h48 px16, 13 | SettingsHeader.tsx:45-95 |
| Tên trang | 24/600 | section-layout/SettingsSection.tsx:83 |
| Cột nội dung | max 720, lề ≥ 32; các nhóm cách 40 | main.css:4297-4381, SettingsSection.tsx:163 |
| Nhóm | tiêu đề 15/600, mô tả 12; thẻ bo 14 viền 1 shadow-xs, đệm ngang 20 | section-layout/SettingsGroup.tsx:9-135 |
| Hàng | min h44 py9, vạch 1 giữa hàng; nhãn 14, mô tả 12; select h28 | main.css:4297-4381, form-controls/SettingsFormControls.tsx:47-80 |
| Segmented | viền 1 bo 8 p2; ô 12 px10 py2, chọn `accent` + 500 | form-controls/SettingsSegmentedControl.tsx:90-148 |

## 10. Palette

| Phần | Số đo | Nguồn |
|---|---|---|
| Khung | w660, cách trên 20%, bo 14 | ui/command.tsx:114-117 |
| Ô gõ | h48, icon 20 | ui/command.tsx:138 |
| Danh sách | max 400 (bản chính max 600) | ui/command.tsx:308, worktree-jump/worktree-jump-palette-surface.tsx:238 |
| Hàng | lệnh px8 py12 14; mục lớn bo 10 px12 py10 cách 12 | ui/command.tsx:138, command-list-variants.ts:40 |
| Chọn | light #dfdfdf + viền trong 19%; dark `accent` + 16% | main.css:3040-3069 |
| Chip phạm vi | h24, 11, bo 6 px6 | cmd-j/PaletteFilterChips.tsx:55-76 |
| Chân | viền trên, py10, 10, gợi ý phím | worktree-jump-palette-surface.tsx:300 |
| Trống, đang tải | py24; skeleton chữ 7%, 1.45s | ui/command.tsx:327, main.css:3098-3115 |

## 11. Thành phần chung

| Thành phần | Số đo | Nguồn |
|---|---|---|
| Nút | bo 8, 14/500, cách 8, icon 16; h36 px16, h32 px12, h24 px8 chữ 12, toolbar h28 px10 chữ 12; icon 36 / 32 / 28 / 24 | ui/button.tsx:26-206 |
| Nút theo loại | primary hover 90%; secondary hover 80%; outline nền + shadow-xs; ghost hover `accent` (dark 50%); xoá nền `destructive` chữ trắng (dark 60%) | ui/button.tsx:8-33 |
| Input | h36 px12 14 bo 8, gọn h28 12; dark nền `input` 30% | ui/input.tsx:35, 88 |
| Textarea, select | min 64; select h36 / 32 / 28, hàng py6 14 | ui/textarea.tsx:30, ui/select.tsx:60-61, 134 |
| Switch | 36×20 núm 14; gọn 24×14 núm 10; bật `ink`, tắt muted 30% | ui/switch.tsx:7-12 |
| Checkbox, radio, slider | 16 bo 4; 16; núm 16 | ui/checkbox.tsx:24, radio-group.tsx:26, slider.tsx:46 |
| Segmented | h28 p2, ô 24, nền `muted` bo 10 | ui/tabs.tsx:34-37, 74 |
| Badge | px8 py2 12/500 bo full; gọn 11 | ui/badge.tsx:8-25 |
| Phím tắt | h20 min w24 px6 12 bo 4; gọn 11 px4 | ShortcutKeyCombo.tsx:15, 68 |
| Menu | bo 12, p6, min w176, cách 4; hàng h26 13/16 px10 bo 8, icon 15 nét 1.5 muted; hover 8% / 14%; disabled .4; nhãn 11/600; vạch lề 6 | ui/menu-item.ts:21-121 |
| Menu xoá | light #b20010, dark `destructive` | ui/menu-item.ts:47 |
| Dialog | nền mờ đen 55%; bo 10, p20 cách 12; w 420 / 480 / 520 / 680; tiêu đề 15/600, mô tả 13; nút h32; X 16 ở 16/16; 200ms mờ + phóng từ 95% | ui/dialog.tsx:69, 115, 134-139, 201, 281, 379 |
| Sheet | max 560, vào 300, ra 200 | ui/sheet.tsx:55-61 |
| Tooltip | nền `ink` chữ `canvas`, 12, px12 py6 bo 8, mũi tên 10, trễ 600 | ui/tooltip.tsx:11, 119, 140 |
| Toast | góc phải dưới, cách 16, w416, bo 10, đệm 14/16, icon 16, tiêu đề 500, nút h32, X tròn 24 ở góc | main.css:905-1075 |
| Card | bo 14, viền 50%, shadow-sm | ui/card.tsx:7 |
| Scrollbar | làn 12, tay nắm 6 bo 0, min 28, chữ 28% / 48% / 36%; editor 14 | src/shared/styles/scrollbar-sleek.css:13-49 |
| Lỗi trong form | chữ 13 `destructive` | ui/dialog-parts.tsx:49 |

## 12. CHƯA RÕ

- Hex của bảng màu cú pháp Monaco `vs` / `vs-dark`.
- Chiều cao dòng mặc định của Monaco khi người dùng không đặt (tính trong thư viện, không có trong repo).
- Chiều cao thật của hàng palette lớn: phụ thuộc số dòng chữ, chỉ đo được bằng app chạy.
- Chênh lệch render chữ Chromium và DirectWrite: cùng cỡ, cùng font vẫn khác độ đậm.
