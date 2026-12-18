# win-workspace: workspace kiểu Orca (OP5)

Report: `.planning/native-ui/wp/ORCA-OP5-report.md`. Khung cũ P5 nằm ở `win-monitor.md`.

| Việc | File |
|---|---|
| Header pane 24 gộp thanh agent, pill trạng thái | `apps/win/src/features/workspace/head.rs::render_head`, `head_pill`, `status_pill` |
| Thanh tab 36, tab 26 (88..220), vạch seam 1 px | `apps/win/src/features/workspace/render.rs` (selector `ws.strip.{g}`, `ws.tab.{g}.{i}`, `ws.seam.{g}`, `ws.body.{g}`) |
| Nền terminal thay nền app, độ mờ thân pane | `apps/win/src/features/workspace/look.rs::takes_term_bg`, `body_opacity` |
| Mục thanh agent | `apps/win/src/features/workspace/agent_bar.rs::agent_items` |
| Cột chat 736 | `apps/win/src/features/workspace/chat.rs` (selector `chat-column`) |
| Terminal 14 px, ô con trỏ khối, cao dòng | `apps/win/src/term/font.rs::line_px`, `apps/win/src/term/mod.rs::surface`, `apps/win/src/ui/fonts.rs::TERM_SIZE` |

| Header gập theo bề rộng đo thật, bậc 0..5: 7 nút vào menu `...`, chip vào menu, crumb nhả min 96, ô chế độ thành icon ở bậc 5 | `apps/win/src/features/workspace/head_fit.rs::Fit::settle`, `head.rs::session_head`, `head.rs::probe`, `head_menu.rs::menu_entries`, `head_menu.rs::menu_pick` |
| Pill trạng thái luôn icon + chữ, nằm nhóm đuôi không co (không có status chỉ icon ở bậc 5) | `apps/win/src/features/workspace/head.rs::session_head` (nhóm tail) |
| Dải tab lên titlebar khi 1 nhóm; tab và nút + `occlude` để không kéo cửa sổ | `apps/win/src/features/workspace/render.rs::title_strip`, `strip_in_titlebar`; test `ws_head_titlebar.rs` |
| Sidebar phải (Changes / Files / Git log), 350 min 220, tự ẩn khi thẻ < 320, LRU 6 view, project = pane đang focus | `apps/win/src/features/workspace/side_right.rs::fit`, `side_view.rs::SideRightView`, `apps/win/src/app/root_side.rs::side_right_slot`; selector `side-right.{head,tab.<id>,close,body,handle,empty}`, `titlebar.side-right`; test `side_right_fix11a.rs` |

Selector header: `ws.head.{g}`, con `ws.head.{g}.{crumb,lead,inner,status,mode,more,menu,agent}`. Test: `ws_orca5.rs`, `term_paint_op5.rs`, `ws_head_titlebar.rs`. Còn thiếu: đổi tên tab, menu chuột phải trên tab workspace.
