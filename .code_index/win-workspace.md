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

- FIX12A: Changes / Git log trong sidebar chế độ gọn (`compact`): chỉ danh sách file / bảng commit, bấm mở `ToolTab` qua `app/root_side.rs::adopt`, `open_changes_at`, `open_commit_at` + cờ global (`features/changes/wanted.rs`, `gitlog/wanted.rs::want_commit`); view gọn không lấy cờ push / file / commit; `side_view.rs::set_adopt`; selector `changes-compact`, `gitlog-compact`; test `side_compact_fix12a.rs`. Hàng Changes: `changes/row.rs` `line_counts` (+a -r khi đã tải diff), `staged_mark`, `actions_shown`.
- FIX12B: `features/workspace/hover.rs` (`divider_visible`, `tab_hover`, `seam_hover` trễ `Panes::SPLIT_DELAY` 200ms), `ui/kit/drag.rs::seam_hit_delayed`, `chat.rs::chat_margin` (viewport >= 640 thì 16); selector `ws.seam.{g}.hot`, `<tab-id>.divider`, `chat-turns`; test `ws_fix12b.rs`.
- FIX12D: cột sidebar cao hết cửa sổ (Orca bản Windows): hàng đầu `side-right.title` 36 `Drag`, nút ẩn `occlude` cách nút cửa sổ 4, chừa `Frame::CAPTIONS_W`; dải tab `side-right.head` 40 trong thẻ; mac / fullscreen giữ đầu 36 cũ | `side_view.rs::title_row`, `head`; test `side_title_fix12d.rs`.
- Popover job nền của pane Claude (W3): `features/workspace/jobs_pop.rs`, model thuần `vm/agent_jobs.rs`, chip trong `agent_bar.rs` / menu `head_menu.rs`; Dừng = 1 confirm, `VmModel::stop_job`, `CoreCommand::JobStop`. Không có output job (core không đọc). Bản web cũ: `ConsolePopover` là console của Browser pane, `JobPopover` là nhãn PR / job người dùng gõ; cả 2 chưa port.

## Pane list chung với core (23/12, điện thoại / Telegram / MCP điều khiển pane Windows)
- `features/workspace/pane_sync.rs`: `PaneBook` giữ `TabId -> PaneIdent` (uuid cho mỗi tab `Local` trừ review); `link_panes` chạy 1 vòng lặp nền: `poke_panes` (sau mỗi `after_change`, `UiCall::WorkspaceChanged`) -> `ui_layout` -> `PaneLink::sync` -> `apply_panes` (mở pane mới phía sau, không cướp focus, chạy terminal ngay; đóng tab đã đóng từ xa; đổi tên tab). Có poke mới hơn thì bỏ kết quả cũ.
- Tên tab: `SavedTab::Shell.name` lưu trong bố cục, `UiPane.name` gửi sang core khi `add` nên mở lại Orrery vẫn giữ; sau lần sync đầu tên ở core thắng. Tab core có nhiều pane: chỉ pane đầu mang `tab_name`.
- Chuyển pane từ điện thoại (`ws.move`): `PaneBook.tabs` nhớ tab core của từng pane, đổi thì `join_moved` -> `Layout::join` (`layout_join.rs`) đưa tab tới cạnh pane cùng tab core, giữ tab đang dùng. Kéo tab trên Windows không gửi ngược về core.
- Pane key == pty id: `PaneHost::open_as(ident)` -> `TermHub::open_keyed`. `vm/pane_link_core.rs::CorePaneLink` gọi `facade::ws_sync`.
- `UiCall::Select(id)`: `Root::open_pane_or_session` (id là pane key thì focus pane, chưa tới thì chờ lần sync sau).
- Chưa làm: chuyển pane giữa các tab từ điện thoại chỉ đổi nhóm trên điện thoại, Windows không đổi vị trí tab.
- Test: `tests/pane_sync.rs`, `tests/core_host.rs` (điện thoại gõ / đóng pane thật).
- Tab chưa bấm tới sau khi mở lại app = `parked`. Điện thoại mở pane đó gửi `ws.wake` -> `Host::wake` -> `WorkspaceService::wake` -> `workspace_changed` -> `apply_panes` dựng terminal phía sau.
- Pane điện thoại mở luôn có tab riêng trong core (`ui_sync.rs::own_tab`), nếu không đổi tên một tab sẽ đổi cả tab kia.

## Chia trên / dưới (23/12)
- `Layout.groups` vẫn là danh sách phẳng; `Group.below` = nằm dưới group trước trong cùng cột, `height` = tỉ lệ cao, `weight` chỉ đọc ở group đầu cột. `features/workspace/layout_rows.rs`: `columns`, `column_of`, `dock`, `aim`, `split_down`, `resize_row`. Xoá group qua `remove_group`, thêm cột qua `insert_column`, không gọi thẳng `groups.remove` / `insert` (mất group đầu cột thì group dưới phải lên thay). Số pane tối đa = cài đặt `maxPanes` (`vm/pref_defs.rs`, 4 đến 16, mặc định 12) -> `Layout.max` qua `dock.rs::sync_max`; giảm xuống không đóng pane đang mở; `vm/layouts.rs::GROUPS_MAX` 16 chỉ chặn bố cục lưu.
- Kéo thả `features/workspace/dock.rs`: `drop_zone` trên thân pane, gần mép < 30% thì chia về mép đó, giữa thì gộp tab (`side_at`); vùng sáng `ws-drop`; vạch ngang `ws.seam.row.{g}`. `SavedGroup.below` / `height` có default nên bố cục cũ đọc được. Chưa có: một hàng chạy dài dưới nhiều cột. Test `layout_rows_tests.rs`, `tests/ws_rows.rs`.
- Chat: `chat_pane.rs::ChatPane` (1 entity / tab, giữ nháp, poll `ccm:chat` 1,5s khi đang hiện), `chat.rs::chat_view` chỉ vẽ; ô gõ là `kit::TextArea::chat()` (`textarea_chat.rs`); gửi qua `PaneInput::prompt`.

## Tab shell chạy agent bên trong (30/12)
- Gõ `claude` / `codex` trong pane shell: `pane_agent.rs::sync_hosted` (mỗi lần `VmModel` đổi) tìm session sống theo pid shell (`session_under`), ghi vào `Tab.hosted`; `Tab::session()` trả id cho cả tab `Session` lẫn `Local`. Tab lấy tên, trạng thái, header, Chat của session; sidebar tự chọn; bấm session thì về đúng tab đó, không mở tab thứ hai. Agent thoát thì về lại shell (Terminal).
- `has_session` / `close_session` chỉ tính tab `Session` thật (`Layout::session_tab`): đóng tab shell là kill agent, trái câu "agent keeps running" của hộp xác nhận.
- `vm/worktrees.rs::native`: git trả `D:/x`, cwd là `D:\x`; đổi về `\` để tra được branch cho session chưa có transcript. Test `tests/pane_hosted_session.rs`.
- Nhấn chuột bất kỳ đâu trong pane = chọn pane: `render_group` (capture) -> `ops.rs::select_group`. Test `ws_click_select.rs`.
