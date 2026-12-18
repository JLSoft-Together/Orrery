# ORCA-FIX10A: report

Trạng thái: DONE (2/2 lệch đã sửa, test xanh, clippy sạch, ảnh đã xem). Còn 1 điểm không kiểm được bằng test (vùng kéo cửa sổ ở mức OS, xem "Còn thiếu").

## Đã đổi (`apps/win/`)

| File | Nội dung |
|---|---|
| `src/features/workspace/head_fit.rs` (mới, 134 dòng) | Logic thuần: `Fit { level, need[6], crumb, right, inner, tail }`, `settle(gap, crumb_min)` lên / xuống 1 bậc mỗi frame theo số đo thật; cờ bậc `tools_in_menu` (>=1), `icons_only` (>=2), `chips_in_menu` (>=3), `crumb_free` (>=4), `tight` (5). 7 unit test |
| `src/features/workspace/head.rs` (206 dòng) | `render_head` tách `session_head` (:141): breadcrumb `flex_1` + `min_w(PaneHead::CRUMB_MIN)` (bỏ min ở bậc 4); nhóm phải `min_w_0` + `overflow_hidden` (`ws.head.{g}.agent`), trong đó `lead` co được (`ws.head.{g}.lead` / `.inner`) và `tail` `flex_none` (nút "..." + ô chế độ, luôn ở cuối). `probe` (:83) là `canvas` đo bề rộng crumb / nhóm phải / hàng chip tự nhiên / tail, gọi `settle` ở probe cuối, đổi bậc thì `cx.refresh_windows()`. `fold_pill` (:35): pill chỉ còn icon + tooltip khi `bare`. `mode_switch` (:192): bậc 5 ô chế độ thành icon Terminal / Chat. Selector mới: `ws.head.{g}.crumb/.lead/.inner/.status/.mode/.more/.menu` |
| `src/features/workspace/head_menu.rs` (mới, 143 dòng) | Nút "..." (`pane-more`, tooltip `pane.more`) mở `kit::Menu` "pane-more" bằng `deferred`; `menu_entries`: bậc >=3 có Xem thay đổi, meter, giới hạn, quyền bị chặn, hàng đợi; bậc >=1 có 7 công cụ `AgentTool::BAR`. `menu_pick` map id về đúng `WorkspaceEvent` như khi bấm chip. Bấm nút lần 2 đóng menu (so vị trí mouse down, không giữ cờ cũ). 2 unit test |
| `src/features/workspace/agent_bar.rs` (208 dòng) | Tách dữ liệu `agent_chips` (meter, limit, denied, queue) khỏi phần vẽ; `agent_items(.., chips, level, ..)` bỏ chip khi `chips_in_menu`, bỏ 7 nút khi `tools_in_menu`, pill chỉ icon khi `icons_only` |
| `src/features/workspace/clash.rs:55` | `clash_chip(.., bare, ..)` dùng `fold_pill` |
| `src/features/workspace/render.rs` | `strip_in_titlebar` (:46) = `title_host && groups.len() == 1`; `title_strip(host)` (:50) trả dải tab nhóm 0 (`flex_1 min_w_0`) + màu nền dải (nền terminal nếu lấy, không thì `app_canvas`); `group_look` gom infos / nền; `render_strip(.., lift)`: tab và nút + `occlude()` khi nằm trên titlebar (:97, :105) để là vùng no-drag; `render_group` bỏ dải khi đã lên titlebar (:122); dọn `head_fit` của tab đã đóng (:188) |
| `src/features/workspace/view.rs` | 4 trường: `head_fit`, `head_menu`, `head_press`, `title_host` |
| `src/features/workspace/mod.rs` | `pub mod head_fit; mod head_menu;` |
| `src/app/titlebar.rs` | `title_bar` (:70) luôn báo workspace có được giữ dải tab không (`host` = titlebar tự vẽ, không fullscreen, trang Workspace), rồi mới thoát sớm; có dải thì dải thay tên cửa sổ, thanh lấy màu dải, phần trái giữ `chrome` (:97). Tên cửa sổ tách ra `title_name` (:118). `window_control_area(Drag)` và nút cửa sổ không đổi: double-click vùng trống vẫn phóng to, snap layout ở nút phóng to giữ nguyên |
| `src/ui/tokens/shell.rs` | `PaneHead::CRUMB_MIN` = 96 |
| `i18n/en.json`, `i18n/vi.json` | thêm `pane.more` ("More agent tools" / "Thêm công cụ agent") |
| `tests/ws_head_titlebar.rs` (mới, 152 dòng) | 5 test (xem dưới) |
| `tests/orca_parity_support/mod.rs` | bỏ dòng `ws.strip.in-titlebar` khỏi `DEVIATIONS` |
| `tests/ws_orca5.rs:35` | test cỡ dải / header mở thêm 1 nhóm (dải 1 nhóm giờ nằm trên titlebar nên "header ngay dưới dải" chỉ đúng khi 2 nhóm) |

## Test

| Lệnh (trong `apps/win`) | Kết quả |
|---|---|
| `bash ../../.jin/logs/wc.sh fix10a-lib test --locked -j 2 --lib workspace::head` | exit 0, 9 đạt (head_fit 7, head_menu 2) |
| `bash ../../.jin/logs/wc.sh fix10a-t4 test --locked -j 2 --no-fail-fast --lib workspace` | exit 0, 40 đạt |
| `bash ../../.jin/logs/wc.sh fix10a-final test --locked -j 2 --no-fail-fast --test ws_head_titlebar --test orca_parity --test orca_parity_parts --test ws_orca5 --test window_titlebar --test window_orca_frame --test chrome --test term_paint_op5 --test ui_round8` | exit 0, 9 bộ, 46 đạt, 0 đỏ |
| `... wc.sh fix10a-t3 test ... --test ws_orca5 --test fix_1217 --test fix_1218 --test launch_p510 --test launch_p510b --test rail_orca4 --test ui_round10 --test ui_round3 --test ui_round6 --test ui_round7 --test ui_round9 --test e2e_bridge --test window_look --test window_bounds --test window_reopen --test term_paint --test term_paint_gpui` | exit 0, 17 bộ, 119 đạt |
| `... wc.sh fix10a-t2 test ... --test window_frame` (cùng lượt với bộ trên) | đạt |
| `... wc.sh fix10a-t5 test --locked -j 2 --test i18n_keys` | exit 0, 2 đạt |
| `... wc.sh fix10a-clip2 clippy --locked -j 2 --all-targets -- -D warnings` | sạch (chỉ warning `deprecated` có sẵn ở `host-core/remote/relay.rs`, không phải của gói) |

Test mới trong `ws_head_titlebar.rs`:
- `a_split_header_keeps_the_mode_switch_and_stays_inside_at_1280_and_900`: 2 nhóm ở 1280, 900, rồi 1280 lại: mỗi header có ô chế độ, crumb / nhóm phải / lead / inner / status / "..." nằm trong bounds header, hàng chip không bị cắt (`inner.right <= lead.right`), crumb không chui dưới nhóm phải; 1280 chia đôi phải gập ít nhất bậc 1.
- `a_wide_single_group_keeps_every_tool_in_the_header`: 1 nhóm 1280 giữ bậc 0, không có "...".
- `the_more_menu_lists_the_folded_tools_and_closes_on_a_second_click`: 900, bấm "..." nhóm phải thấy menu có `agent-turn`, bấm lần 2 đóng.
- `one_group_puts_its_tabs_in_the_titlebar_and_two_groups_take_them_back`: 1 nhóm: dải tab top = top titlebar, nằm trong titlebar, không chạm nút cửa sổ, bắt đầu đúng mép phải `titlebar.left`, không còn `titlebar.name`, header vẫn trong thẻ; bấm vùng trống không đổi gì, bấm tab trên titlebar vẫn chọn tab; thêm nhóm 2 thì dải về thẻ, tên cửa sổ hiện lại.
- `other_pages_keep_the_title_in_the_bar`: trang Inbox giữ tên cửa sổ, quay lại Workspace thì dải lên lại.

Kiểm đỏ thật (đã chạy rồi trả lại code): tắt `settle` trong `probe` và cho `strip_in_titlebar` luôn false: `orca_parity` đỏ 1 (`a_single_group_puts_its_tabs_in_the_titlebar`), `ws_head_titlebar` đỏ 4/5 (log `fix10a-mut`).

## Ảnh (đã tự xem)

`D:\work\web\claude-code-monitor\.jin\shots-fix10a\`: `shell-workspace` (neutral-dark vi / en, neutral-light vi), `win-workspace-single` (neutral-dark vi / en, neutral-light vi), 1280, 6 ảnh, 0 lỗi. Lệnh: `ORRERY_SCENES_OUT=...\.jin\shots-fix10a ORRERY_SCENES_THEMES=neutral-dark,neutral-light ORRERY_SCENES_ONLY=<tên đủ dạng id--theme--locale--1280>`, bỏ `SHELL`, `scene_shots -- --ignored record_scene_shots`.

- `shell-workspace`: nhóm trái gập bậc 1 (chip có chữ, "..." rồi Terminal / Chat ở cuối), nhóm phải gập bậc 2 (chip trùng file và hàng đợi chỉ còn icon, "Cần bạn" giữ chữ). Không còn chữ bị cắt ở đường chia, ô chế độ thấy ở cả 2 nhóm.
- `win-workspace-single`: dải tab nằm trên titlebar, bắt đầu ở mép thẻ (x 320), titlebar phần giữa lấy màu dải (light: trắng, phần trái xám `chrome`); header đủ 7 nút ở bậc 0.
- Ghi chú: `ORRERY_SCENES_ONLY` so tên đầy đủ (`shell-workspace--neutral-dark--vi--1280`), chỉ ghi id thì ra 0 ảnh.

## Còn thiếu / rủi ro

1. Vùng kéo cửa sổ: tab và nút + dùng `occlude()` nên không nằm trong `mouse_hit_test` của titlebar (GPUI Windows trả `HTCAPTION` chỉ khi hitbox Drag có trong danh sách, `gpui-pre-0.3.16/src/window.rs:2533`); khoảng trống giữa / trên / dưới tab và phần sau nút + vẫn kéo được, double-click phóng to. `TestAppContext` không có API gọi hit test vùng điều khiển (callback private trong `TestWindow`), nên phần này chỉ kiểm bằng đọc code. Cần chủ nhân thử tay: kéo cửa sổ ở vùng trống dải tab, double-click phóng to, rê nút phóng to thấy snap layout, kéo thả tab trên titlebar.
2. Lăn chuột ngang khi trỏ đúng lên 1 tab trên titlebar không cuộn dải (tab `occlude` chặn cả scroll; `block_mouse_except_scroll` vẫn để titlebar thành vùng kéo). Trỏ vào khe giữa tab vẫn cuộn. Chỉ ảnh hưởng khi rất nhiều tab.
3. Bậc 5 (pane rất hẹp): pill trạng thái chỉ còn icon + màu + tooltip, không còn chữ; ô chế độ thành icon. Ở 900 chia đôi và 1280 không tới bậc này trong fixture. Nếu chủ nhân giữ cứng luật "icon + chữ", bỏ nhánh `tight` cho status ở `head.rs` (status sẽ bị cắt thay vì gọn).
4. Gập theo số đo của frame trước, mỗi frame 1 bậc: lúc đổi cỡ cửa sổ có thể thấy 1 đến 5 frame chuyển bậc. Không có timer, chỉ `refresh_windows` khi bậc đổi.
5. Không chụp được 900 chia đôi vì `scenes.json` (ngoài phạm vi) chỉ có 1280 cho 2 cảnh này; 900 được test bounds.

## Ngoài phạm vi (không sửa)
- `rustfmt --check` báo dòng dài có sẵn ở `src/app/titlebar.rs:89` (nút `titlebar.side`) và `src/features/workspace/view.rs:25` (`hub_agent`), không phải dòng của gói, để nguyên.
- Đề xuất cảnh mới `shell-workspace` ở 900 trong `apps/e2e-native/scenarios/shots/scenes.json` để soi header hẹp bằng mắt.

## Đề xuất `.code_index`
- `win-workspace.md`, bảng: "Header gập theo bề rộng đo thật (bậc 0..5: 7 nút vào menu '...', pill chỉ icon, chip vào menu, crumb nhả min 96, status + ô chế độ chỉ icon) | `features/workspace/head_fit.rs::Fit::settle`, `head.rs::session_head`, `probe`, `head_menu.rs::menu_entries`, `menu_pick`"; selector `ws.head.{g}.{crumb,lead,inner,status,mode,more,menu}`.
- `win-workspace.md`: "1 nhóm: dải tab lên titlebar (`render.rs::title_strip`, `strip_in_titlebar`), tab / nút + `occlude` để no-drag; test `ws_head_titlebar.rs`".
- `win-shell.md`, bất biến: "Titlebar trang Workspace 1 nhóm: giữa là dải tab, thanh lấy màu dải, trái giữ `chrome`; trang khác hoặc 2 nhóm trở lên hiện tên cửa sổ (`app/titlebar.rs::title_bar`, `title_name`)".
- `_meta.md`: "FIX10A 18/12: header pane gập theo bề rộng đo thật + dải tab lên titlebar khi 1 nhóm; bỏ lệch `ws.strip.in-titlebar`".

## Commit message
feat(win): fold the pane header by measured width into a more menu and lift the tab strip into the titlebar for a single group
