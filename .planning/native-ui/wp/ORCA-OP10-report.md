# ORCA-OP10: report

Trạng thái: DONE phần test + ảnh + danh sách lệch. Không sửa `src/` (không thêm id nào: mọi selector cần đọc đã có sẵn).

## Đã đổi (`apps/win/`, `apps/e2e-native/`)
| File | Nội dung |
|---|---|
| `tests/orca_parity.rs` (mới, 146 dòng) | 5 test dựng `Root` thật (fixture, 1280x800): khung, app rail, cây, status bar, workspace (tab, header, đường chia, chat), 1 nhóm, palette, toast, trang Cài đặt |
| `tests/orca_parity_parts.rs` (mới, 136 dòng) | 5 test: nút 4 cỡ + nút icon, dialog 4 cỡ + chân dialog, menu, Files / Quick open / Changes / Git log, dòng code + diff, trạng thái có icon + chữ (en, vi, đọc JSON) |
| `tests/orca_parity_support/mod.rs` (mới) | `Sheet`: mỗi số đo 1 dòng (Orrery, Orca, nguồn Orca), sai số ±0.5; `DEVIATIONS` = danh sách lệch có lý do. Test đỏ khi có lệch chưa ghi HOẶC dòng trong danh sách đã hết lệch. In bảng markdown khi chạy `--nocapture` |
| `tests/scene_support/orca.rs` (mới) + `mod.rs` (+2 dòng) | cảnh `win-chat`, `win-workspace-single`, `win-settings-page` (trang trong cửa sổ chính, có nút quay lại), `git-log` (bản win) |
| `tests/scene_shots.rs` (+5 dòng) | biến `ORRERY_SCENES_THEMES` (danh sách theme, không đặt thì vẫn đọc `themes.core`) |
| `e2e-native/scenarios/shots/scenes.json` | `git-log` thêm `win`; thêm 3 cảnh `win-chat`, `win-workspace-single`, `win-settings-page` |

Mục 4 còn lại đã có test tương đương, chỉ ghi tên: `kit_orca::every_status_has_an_icon_and_words_in_both_languages` (+ bản chặt hơn `orca_parity_parts::every_status_has_an_icon_and_words`, kiểm chữ khác rỗng), `orca_theme::every_i18n_character_has_a_glyph_in_geist_or_a_fallback`, `ui-base orca_tokens::neutral_passes_contrast_with_the_colour_the_user_sees`.

Theme: brief ghi `orrery-dark` + `orrery-light`, nhưng 2 theme Orca mới là `neutral-dark` / `neutral-light` (DECISIONS 18/12 số 1, SPEC-12 mục 4), nên test và ảnh dùng neutral. Chụp orrery-* chỉ cần đổi `ORRERY_SCENES_THEMES`.

## Bảng đo (bounds thật, neutral-dark và neutral-light)
| Phần | Orrery | Orca | Kết quả | Nguồn Orca |
|---|---|---|---|---|
| Titlebar | 36 | 36 | đạt | main.css:2629-2647 |
| Nút cửa sổ x3 | 46x36 | 46x36 | đạt | main.css:2692-2726 |
| App rail / nút | 40 / 28x28 | 40 / 28 | đạt | app-rail-layout.ts:8, AppRail.tsx:350-419 |
| Status bar / đệm | 24 / 14 | 24 / 14 | đạt | StatusBarSurface.tsx:92 |
| Lề phải thẻ nội dung | 6 | 6 | đạt | main.css:1843-1960 |
| Cây rộng / nav / nhóm | 280 / 32 / 32 | 280 / 32 / 32 | đạt | constants.ts:128, SidebarNav, SidebarSectionHeader |
| Hàng máy / project / agent | 32 / 28 / 24 | 32 / 28 / 24 | đạt | HostSectionHeader, SectionHeader, compact-agent-row |
| Sidebar phải | không có | 350 | LỆCH | right-sidebar-width.ts:4-9 |
| Dải tab / tab | 36 / 26 (rộng 195) | 36 / 26 (88..220) | đạt | TabGroupPanel.tsx:259, tab-width-rules.ts |
| Đệm dải / cách tab | 6 / 6 | 6 / 6 | đạt | TabGroupPanel.tsx:259 |
| Nút đóng tab / nút + | 16 / 26 | 16 / 26 | đạt | EditorFileTabCloseButton.tsx:20, tab-bar-surface.tsx:223 |
| Header pane / đường chia | 24 / 1 | 24 / 1 | đạt | terminal.css:312-470, main.css:290-345 |
| Dải tab khi 1 nhóm | dưới titlebar (top +85, có banner) | nằm trong titlebar | LỆCH | TerminalTitlebarTabs.tsx:71-75 |
| Cột chat / bong bóng user | 364 / 148 | max 736 / max 80% | đạt | main.css:359, NativeChatUserBubble.tsx:13 |
| Palette rộng / top / ô gõ / hàng | 660 / 160 / 48 / 44 | 660 / 20% / 48 / 44 | đạt | ui/command.tsx:114-138 |
| Palette danh sách | 484 | max 600 | đạt | worktree-jump-palette-surface.tsx:238 |
| Palette: khung dưới danh sách | 66 (lệnh), 242 (jump) | 36 (chân) | LỆCH | worktree-jump-palette-surface.tsx:300 |
| Toast rộng / phải / đáy | 416 / 16 / 40 | 416 / 16 / 40 | đạt | sonner.tsx:54-62, notification-card-stack-height.ts:2 |
| Cài đặt nav / đầu nav / quay lại | 256 / 48 / 32 | 256 / 48 / 32 | đạt | SettingsSidebar.tsx:226 |
| Cài đặt mục nav / breadcrumb | 32 / 48 | min 32 / 48 | đạt | SettingsSidebar.tsx:203, SettingsHeader.tsx:45 |
| Cột Cài đặt / hàng | 720 / 78 | max 720 / min 44 | đạt | main.css:4297-4381 |
| Nút 36 / 32 / 28 / 24 (cả nút icon) | đúng | đúng | đạt | ui/button.tsx:26-206 |
| Dialog Sm / Md / Lg / Xl | 420 / 480 / 520 / 680 | như vậy | đạt | ui/dialog.tsx:69, 115 |
| Chân dialog (chỉ có nút) | cách phải 287 | 21 (justify-end) | LỆCH | ui/dialog.tsx:351 |
| Menu min rộng / hàng / đệm | 246 / 26 / 7 | min 176 / 26 / 6 + viền | đạt | ui/menu-item.ts:21-121 |
| Files hàng / bước / toolbar / đầu editor | 26 / 26 / 28 / 32 | 26 / 26 / 28 / min 32 | đạt | FileExplorerRow, FileExplorerToolbar, main.css:2898 |
| Quick open rộng / ô / hàng | 660 / 36 / 28 | 660 / 36 (`!h-9`) / 28 | đạt | QuickOpen.tsx:267, 329 |
| Hàng Changes / Git log | 24 / 24 | 24 / 24 | đạt | uncommitted-entry-row.tsx, git-history-graph-svg.tsx |
| Dòng code viewer | 19 | 19 (Monaco 14px) | đạt | Monaco lineHeight 0 |
| Dòng diff | 18 | 19 | LỆCH | DiffViewer.tsx (Monaco DiffEditor) |

Tổng 101 dòng đo đạt (67 số đo khác nhau, nhiều số đo chạy cả 2 theme), 6 số đo lệch, cả 6 nằm trong `DEVIATIONS` có lý do. Không nới sai số nào.

## Ảnh đã chụp
`D:\work\web\claude-code-monitor\.jin\shots-op10\`: 55 cảnh x 2 theme (neutral-dark, neutral-light), vi, 1280 = 110 ảnh, 0 lỗi, 0 bỏ qua. Ảnh ghép xem nhanh (4 cảnh / tấm): `.jin/op10/sheets/neutral-{dark,light}-NN.png` (script `.jin/op10/sheet.py`).

Cảnh: devices, dialog-jump, dialog-palette, disk, git-diff, git-log, inbox, orbit-board, orbit-grid, prompts, rail, settings-general, settings-remote, shell-empty, shell-files, shell-monitor, shell-workspace, win-board-menu, win-board-note, win-changes-stash, win-chat, win-diff-inline, win-diff-options, win-diff-split, win-diff-split-select, win-files-{binary,denied,image,json,markdown,search,select-code,select-md,svg,todo,toolarge}, win-gitlog, win-gitlog-{new-branch,push,refs,stash}, win-inbox-reply, win-launch-{agent-choice,close-confirm,layouts,restore,switcher}, win-orbit-compact, win-quickopen, win-rail-{filter,nomatch,project-menu}, win-settings-access, win-settings-page, win-workspace-single.

Đã tự xem: 14 tấm ghép dark, 2 tấm light, ảnh đủ cỡ của win-workspace-single (2 theme), shell-workspace, win-chat (light), dialog-jump (light), orbit-board, win-changes-stash (light). CHƯA xem kỹ từng ảnh light còn lại.

## Danh sách lệch (xếp theo mức nhìn thấy)
| # | Lệch | Bên mình | Orca | Đề xuất sửa |
|---|---|---|---|---|
| 1 | Ô gõ chat hiện chữ thô "chat-composer" thay câu gợi ý (lỗi, hồi quy từ commit 76ac7542: khoá i18n `chat.composer` bị đổi tên cùng selector) | `src/features/workspace/chat.rs:116` | NativeChatComposerField.tsx:343-367 | đổi lại `t_args(cx, "chat.composer", ...)`; thêm test đọc khoá i18n của chat |
| 2 | Khung palette kéo dài tới đáy cửa sổ, mất góc bo dưới, mảng trống 242 px khi ít kết quả (đo được) | `src/app/root_view.rs:61` (lớp flex hàng không `items_start`) | ui/command.tsx:114-117 (khung theo nội dung) | `.items_start()` khi `top`; test `palette.foot` sẽ xanh, bỏ 2 dòng khỏi `DEVIATIONS` |
| 3 | Header pane tràn khi chia đôi 1280: ô Terminal / Chat bị cắt ở đường chia, nhóm phải mất luôn ô chuyển chế độ | `src/features/workspace/head.rs:74` (nhóm phải `flex_none`) | terminal.css:312-470 (header 11px, ít mục) | nhóm phải `min_w_0` + `overflow_hidden`, giữ ô chế độ `flex_none` ở cuối, dồn 7 nút công cụ vào menu "..." khi hẹp, pill chỉ còn icon |
| 4 | Không có sidebar phải: Changes / Files / Git log mở thành tab công cụ | `src/features/workspace/layout.rs:20` (`ToolTab`), `view.rs:168` | right-sidebar-width.ts:4-9 (350, min 220, tab icon 28) | gói riêng: sidebar phải 350 theo `tokens::shell::SideRight` (token đã có), vẫn cho mở thành tab |
| 5 | Quỹ Đạo chế độ Board ở 1280: chip trạng thái xếp dọc, "Đang chạy" bị segmented "Mọi agent" đè, chữ "Agent" bị cắt mép phải (trang riêng Orrery, phạm luật không tràn ngang) | `src/features/orbit/render.rs:64-75` | không có mẫu | toolbar `flex_wrap`, hoặc đưa nhóm "Nhóm theo" + mật độ xuống hàng 2 khi Board |
| 6 | Workspace 1 nhóm: dải tab vẫn nằm dưới titlebar | `src/features/workspace/render.rs:78`, `src/app/titlebar.rs` | TerminalTitlebarTabs.tsx:71-75, main.css:2629-2640 | khi `groups.len() == 1` vẽ dải tab vào vùng giữa titlebar (vùng no-drag), titlebar lấy màu dải tab |
| 7 | Dialog dùng `kit::dialog` / `dialog_sized`: chân chỉ có nút thì nút dồn trái (stash, lỗi git, secret, lưu / xoá layout); spacer `flex_1` của nơi gọi vô hiệu vì div chân co theo nội dung | `src/ui/kit/dialog.rs:46` | ui/dialog.tsx:351 (`sm:justify-end`, cách 8) | bọc `footer` trong `div().flex_1().flex().items_center()`; nơi có gợi ý bên trái giữ `mr_auto` |
| 8 | Ô nhập không khung (gạch chân) ở hầu hết hộp thoại, vd tên stash; chỉ 2 ô trong app gọi `framed` | `src/features/changes/view.rs:87` (stash input), `src/ui/kit/input.rs:94` | ui/input.tsx:35 (viền, bo 8, h36) | mặc định `framed(FieldSize::Lg)` cho ô trong dialog, `Sm` cho ô trong toolbar |
| 9 | Palette: chip phạm vi là segmented kit; trống chỉ là caption trái p6 | `src/features/palette/render.rs:67`, `:74-83` | PaletteFilterChips.tsx:55-76 (h24, 11, bo 6), ui/command.tsx:327 (py24 giữa) | chip riêng theo `parts::Palette`, trống căn giữa py24 |
| 10 | Chip composer lặp ký hiệu: "@ @ file", "/ / lệnh" (icon + chữ đã có ký hiệu) | `src/features/workspace/chat.rs:121-122`, `i18n/{en,vi}.json` `chat.file`, `chat.command` | NativeChatComposerActions.tsx:203-207 | bỏ ký hiệu trong chữ hoặc bỏ icon |
| 11 | Dòng diff 18, Monaco 19 | `src/ui/tokens.rs:97` (`Size::CODE_ROW`), `src/ui/kit/diff_line.rs:48` | DiffViewer.tsx (Monaco) | dùng `parts::CodeView::ROW` 19 cho diff; sửa kỳ vọng `diff_orca`, `diff_select*` |
| 12 | Nhóm Cài đặt "SESSION" viết hoa, nhóm khác viết thường | `i18n/vi.json:195`, `en.json` `settings.sessions` | SettingsGroup.tsx:9-135 (15/600) | "Session" / "Sessions" |
| 13 | Màn trống trong Files (binary, denied, chọn file) không có vòng 48 | `src/features/files/` (empty riêng) | NativeChatEmptyState.tsx:66-88, SPEC-12 số 34 | dùng `kit::Empty` (đã có vòng) |
| 14 | Chip TODO của Files xuống 3 hàng ở cột 220 | `src/features/files/explore_render.rs` | không có mẫu | 1 hàng cuộn ngang hoặc gộp vào menu lọc |

Lệch đã biết từ report trước, còn nguyên (không đo lại): header xếp trên terminal thay vì phủ (OP5); vạch ngăn tab không ẩn khi rê tab phải (OP5); đường chia không trễ 200ms (OP5); lề chat 16 từ 640 (OP5); hàng Changes chưa đổi thứ tự, nút stage hiện sẵn (OP6); đường cong graph bezier thay cung r5 (OP6); markdown bảng / code / quote (OP7); toast xếp dọc không gập (OP3); Esc 2 lần ở Phím tắt (OP11A); chỉ palette đặt 20%, dialog khác căn giữa (OP11A); `code_editor.rs` chưa 14/19 (OP11B).

## Test (số thật)
| Lệnh (chạy trong `apps/win`, trừ dòng ui-base) | Kết quả |
|---|---|
| `bash ../../.jin/logs/wc.sh op10i test --locked -j 2 --no-fail-fast --test orca_parity --test orca_parity_parts` | exit 0, 2 bộ, 10 đạt, 0 đỏ |
| `... wc.sh op10f test --locked -j 2 --no-fail-fast --test kit_orca --test orca_theme` | exit 0, 17 đạt (gồm test status + glyph) |
| `apps/core`: `... wc.sh op10g test --locked -j 2 -p ui-base --test orca_tokens` | exit 0, 9 đạt (gồm contrast neutral) |
| `ORRERY_SCENES_OUT=...\.jin\shots-op10 ORRERY_SCENES_THEMES=neutral-dark,neutral-light ORRERY_SCENES_ONLY=$(cat .jin/shots-op10/only.txt)`, bỏ `SHELL`: `... wc.sh op10shots test --locked -j 2 --features qa-shot --test scene_shots -- --ignored record_scene_shots` | 110 ảnh, 0 lỗi, 0 bỏ qua |
| `... wc.sh op10clip2 clippy --locked -j 2 --all-targets -- -D warnings` | sạch (exit 0) |
| `... wc.sh op10clip3 clippy --locked -j 2 --features qa-shot --test scene_shots -- -D warnings` | sạch |

Lượt đỏ thật trước khi ghi danh sách lệch: `side-right.w` (không có), `palette.foot` 66 / `palette.jump.foot` 242 (cần 36), `dialog.foot-right` 287 (cần 21). Các số đạt còn lại khớp ngay lần đầu (đã có test riêng của từng gói, OP10 đo lại trên `Root` thật).

## Đề xuất `.code_index`
- `win-e2e.md` (hoặc file test): `tests/orca_parity.rs` + `orca_parity_parts.rs` đo bounds `Root` thật so SPEC-12b; `orca_parity_support::DEVIATIONS` là danh sách lệch Orca có lý do, test đỏ khi lệch mới hoặc lệch đã hết mà chưa xoá dòng. `--nocapture` in bảng.
- `win-e2e.md`: `scene_shots` đọc `ORRERY_SCENES_THEMES` (danh sách theme); cảnh mới ở `tests/scene_support/orca.rs`: `win-chat`, `win-workspace-single`, `win-settings-page`, `git-log`.
- `_meta.md`: "OP10 18/12: parity test 10 + 110 ảnh neutral ở `.jin/shots-op10`, 6 lệch đo được + 8 lệch nhìn thấy trong `ORCA-OP10-report.md`".

## Ngoài phạm vi (không sửa)
- Lỗi #1 (`chat.rs:116`) và #2 (`root_view.rs:61`) là sửa 1 dòng, nên làm sớm.
- Fixture có banner xung đột cổng ở mọi cảnh `Root` (cao 49): đẩy mọi trang xuống, cả Cài đặt. Không phải lệch Orca, chỉ ghi để khi đọc ảnh không nhầm.

## Commit message
test(win): Orca parity bounds tests with an explicit deviation list, scene shots for chat, single group, settings page and win git log, theme override for shots
