# ORCA-OP5: report

Trạng thái: PARTIAL. Code xong, test xanh, clippy sạch. CHƯA CHỤP ảnh, CHƯA bấm thật trên app chạy.

## Đã đổi (`apps/win/`)
| Phần | Kết quả | File |
|---|---|---|
| Dải tab | Cao 36, đệm 6, cách 6, nền `app-canvas`, viền dưới 1; tab nằm trong dải cuộn ngang; nút + 26 | `src/ui/kit/tab.rs`, `src/features/workspace/render.rs` |
| Tab | Cao theo shape (neutral 26), bo 8, px 8, chữ 12/16, min 88 max 220, không viền; chọn `tab_active`, chọn ở nhóm không focus `tab-active-unfocused` + chữ 82%; thường muted, hover `tab-hover`; vạch ngăn 1 thụt 6 chỉ giữa 2 tab không chọn, ẩn khi hover; nút đóng 16 bo 6, tab thường chỉ hiện khi hover; vạch thả 2 | `src/ui/kit/tab.rs`, `tabstrip.rs` |
| Header | Một thanh cao theo shape (neutral 24), đệm 4 / 8, chữ 11/500 `ink-muted`; gộp thanh agent cũ (h32): đồng hồ context 48×6 + %, pill giới hạn / quyền / hàng đợi / trùng file cao 16 chữ 10, 7 nút công cụ 24, ô Terminal / Chat cao 16 (tooltip có Ctrl+Alt+V) | `src/features/workspace/head.rs` (mới), `agent_bar.rs` (`agent_items`), `clash.rs`, `pane.rs` |
| Nền dải + header | Lấy nền terminal khi luminance ≤ .04 hoặc ≥ .9 và cùng sáng / tối với app (#282c34 có lấy) | `src/features/workspace/look.rs` (mới), `src/term/mod.rs::surface` |
| Khung | Bỏ đệm 8 và thẻ `ws-shell` (giờ nằm trong thẻ của OP3); nhóm nền `canvas` | `render.rs` |
| Đường chia | 1px màu `seam`; vùng bắt 7; hover dải 10 bo 4 nền chữ 6%, đang giữ 14%, vạch 2 `seam-hover` | `src/ui/kit/drag.rs` |
| Pane không focus | Terminal của nhóm không focus mờ .9 (chỉ terminal) | `look.rs`, `render.rs` |
| Ghost kéo tab | Dáng tab Orca 26 bo 8 | `drag.rs` |
| Chat | Cột max 736, lề 12, chữ 14 / 1.625 `chat-ink`, cách dòng 16; bong bóng user max 80% bo 14 viền 1 px14 py10 nền `chat-user`, căn phải, bỏ avatar; dòng tool min 26 bo 8 chữ 14 icon 14 cách 6, mờ, hover đậm; thẻ chờ bo 14 viền accent 28%, đầu min 36 nền 9%; trống: vòng 48 + icon 24; composer: dock pt8 pb16 nền `chat-bg`, khung bo 14 viền `composer-line` nền `composer` đệm 6, ô 14 min 48, gửi là nút icon | `src/features/workspace/chat.rs` |
| Terminal | Dòng 1.0: `line_px` = max(1em, ascent + descent của font), giống xterm lineHeight 1; con trỏ mặc định khối nhấp nháy (mất focus vẽ viền như cũ); đệm 4 | `src/term/{font,paint,session,view}.rs` |
| Cỡ chữ | `FONT_DEFAULT` 14. File prefs có `term_font` (kể cả 13) giữ nguyên; chỉ file mới / thiếu khoá ra 14 | `src/vm/prefs.rs` |
| i18n | Thêm `pane.modeTip` (en + vi) | `i18n/{en,vi}.json` |

Giữ đủ chức năng tab: bấm chọn, kéo thả trong nhóm / sang nhóm khác / ra mép để tách, thả session, đóng, +, phím tắt của `TabStrip`. Workspace native vốn KHÔNG có đổi tên tab và menu chuột phải trên tab: không thêm (ngoài phạm vi, Orca có).

## Test (số thật)
| Lượt | Kết quả |
|---|---|
| `ws_orca5` (mới) lượt đỏ trên code cũ | 4/4 đỏ, đỏ vì thiếu selector (`ws.strip.0`...), không phải vì số đo |
| `ws_orca5` 4, `term_paint_op5` 3, `term_paint_gpui` 10 | 17 đạt |
| 22 bộ `--no-fail-fast`: `ws_orca5`, `term_paint*`, `kit_lists`, `kit_orca*`, `window_orca_frame`, `window_titlebar`, `ui_flows`, `ui_round3/5/6/8/10`, `fix_1216/1217/1218`, `compact_p46`, `arch`, `chrome`, `motion_wiring` | 145 đạt, 2 đỏ ở `arch` (`rgb(` trong test `look.rs`, selector `chat.user` giống khoá i18n) → đã sửa, `arch` + `ws_orca5` + `term_paint_op5` chạy lại 12/12 đạt |
| `--lib` | 1108 đạt, 0 đỏ (lượt trước 1 đỏ ở `gitlog::model`, của OP6, đã hết sau commit OP6) |
| clippy `--all-targets -D warnings` | sạch (1 cảnh báo có sẵn ở `host-core`) |
| `native-arch-check` | 1 vi phạm có sẵn (`generated.rs`) |

Test viết sau code, không có lượt đỏ riêng: `term_paint_op5::saved_terminal_size_survives...`, `new_terminals_start_with_a_blinking_block_cursor`, unit `font::line_is_one_em...`, `tab::dividers_only...`, `look::*`.
Test cũ đổi kỳ vọng (theo quyết định 18/12 số 5, không nới): `term_paint_gpui::steady_block_stays_block_and_default_is_blinking_bar` → `steady_bar_stays_bar_and_default_is_blinking_block` (mặc định Block nhấp nháy, `\x1b[6 q` ra Bar, `\x1b[0 q` về Block); `font::cell_size_snaps...` đổi tham số thứ 2 thành chiều cao dòng px, giữ nguyên số mong đợi.

## Perf terminal (bản debug, `term_paint_op5::typing_frames_stay_cheap`, 120×40, 3000 dòng, 200 lần gõ + 60 lần xuống dòng)
Exe bản HEAD chép ra `.jin/tmp/op5/before.exe`, chạy xen kẽ với `after.exe`, 5 cặp, CPU 10-14%:

| | Trước, trung vị (min, max) | Sau |
|---|---|---|
| Gõ 1 ký tự + vẽ | 0.226 ms (0.222, 0.233) | 0.223 ms (0.221, 0.231) |
| Xuống dòng + vẽ | 0.285 ms (0.281, 0.318) | 0.293 ms (0.277, 0.296) |

Chênh lệch nằm trong dao động của chính bản cũ: không thấy chậm đi. `term_paint` idle frame 0.167 ms.

## Lệch Orca còn lại
- Dải tab chưa lên titlebar (cần `app/` của OP3); Orca đặt dải tab nhóm trên cùng vào titlebar.
- Không có mờ mép 24 khi tràn (cần gradient, luật cấm); thanh cuộn ngang của dải theo GPUI.
- Đường chia: không có trễ 200ms và chuyển màu 120ms (GPUI không có transition delay).
- Vạch ngăn tab chỉ ẩn khi rê vào tab bên trái, không ẩn khi rê vào tab bên phải.
- Header: Orca phủ lên terminal (absolute); Orrery xếp header trên, terminal dưới. Orca có ô sửa tên, nhãn phụ, ảnh gần đây: Orrery không có.
- Header chữ `ink-muted` thay chữ trắng 49% (contrast, theo SPEC-12b).
- Chat: lề 16 từ 640 chưa làm (cần biết bề rộng pane lúc vẽ), luôn 12. Chưa có nút dưới tin user, cụm tool gập, suy luận, vạch chia: dữ liệu chat hiện không có các loại đó.
- Dòng terminal = ascent + descent của font (Cascadia Mono), không đo hộp glyph "Ắ". CHƯA KIỂM bằng mắt dấu tiếng Việt có bị cắt không.
- Dòng 1.0 và đệm 4 áp cho mọi người (không phải setting); số hàng / cột PTY đổi nhẹ cả với người đã lưu cỡ chữ. SPEC-12 mục rủi ro muốn "chỉ đổi khi chưa lưu cỡ": main quyết có cần thêm cờ không.

## CHƯA KIỂM
- Ảnh: CHƯA CHỤP (`.jin/shots-op5/` trống). Cần build feature `qa-shot`; scene chat mới phải thêm vào `tests/scene_support/` + `scenes.json` (vùng OP10).
- Bấm thật: kéo tab giữa nhóm, tách ra mép, hover nút đóng, kéo đường chia, gõ tiếng Việt trong terminal 14px.

## Ngoài phạm vi
- `ui/kit/mod.rs`: nên export `TabLook`, `divider_between`; hiện truyền qua `From<bool>` / tuple `(active, group_focused, divider)` để không sửa mod.rs.
- `ui/tokens.rs`: `Size::TAB_MAX` 210, `TAB_STRIP`, `PANE_HEAD` 34 không còn dùng ở workspace / tab (còn ở changes, gitlog).
- `ui/fonts.rs::TERM_SIZE` 12.5 (khi không có prefs store) chưa đổi 14.
- `kit::pane_header` (changes, files, gitlog, orbit dùng) giữ đệm 12 chữ 13; header Orca của các trang đó thuộc OP6 / OP7.
- `window/gallery.rs` vẫn đưa `icon_button` 24 vào `kit::tab` (tab tự thu về 16).
- Đổi tên tab, menu chuột phải trên tab workspace: chưa có ở native.

## Đề xuất index (`win-workspace.md`)
`head.rs::render_head` (header 24 gộp thanh agent, `head_pill`, `status_pill`), `look.rs` (`takes_term_bg`, `body_opacity`), `agent_bar.rs::agent_items`; selector test `ws.strip.{g}`, `ws.tab.{g}.{i}`, `ws.head.{g}`, `ws.seam.{g}`, `ws.body.{g}`, `chat-column`. Terminal: `term/font.rs::line_px`, `term::surface`. Test `ws_orca5.rs`, `term_paint_op5.rs`.

## Commit message
feat(win): Orca-style workspace with 36px tab strip, 26px tabs (88..220), one 24px pane header, 1px seams, 736px chat column and 14px block-cursor terminal defaults
