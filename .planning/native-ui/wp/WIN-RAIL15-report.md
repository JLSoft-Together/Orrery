# WIN-RAIL15 report: rail gộp / tách tab, menu hàng đủ, kéo thả (RAIL-015, 016, 020, 021)

Trạng thái: PARTIAL. CHƯA COMPILE, CHƯA CHẠY TEST (chủ nhân cấm build 17/12). CHƯA NHÌN (không chụp được harness).

## Bước 1 AUDIT (bảng 4 dòng spec)

Quy ước map: win không có "tab chứa nhiều pane lưới" như web. Đơn vị tương đương là nhóm (`Group` của `Layout`, tối đa 4 cột, mỗi nhóm có strip tab). "Gộp thành 1 tab" = dồn các session vào 1 nhóm. "Tách tab" = mỗi session ra nhóm riêng (dừng khi đủ 4 nhóm).

| Dòng | Mục | Trước | Sau |
|---|---|---|---|
| RAIL-015 | Gộp thành 1 tab | thiếu | CÓ `BulkItem::Group` (`Layout::merge_sessions`); disabled kèm lý do: khác máy, chọn < 2, đã cùng 1 tab |
| RAIL-015 | Tách tab | thiếu | CÓ `BulkItem::Ungroup` (`Layout::split_sessions`); disabled: khác máy, mỗi session đã 1 mình, đủ 4 nhóm |
| RAIL-015 | Đóng | có | giữ, vẫn qua `CloseMany` -> hộp xác nhận sẵn có |
| RAIL-016 | Focus, đổi tên, ghi chú, copy cwd, Explorer, thay đổi, xem trong Orbit, đóng | có (P4.7) | giữ |
| RAIL-016 | Split phải (chọn loại pane) | thiếu | CÓ chỉ loại shell cùng cwd (`split_beside`); chọn agent không có đích trong menu (dùng Session mới Ctrl+N), ghi vào Ngoài phạm vi |
| RAIL-016 | Split xuống | không có đích (win chỉ chia cột) | hiện disabled, lý do "Windows chỉ chia theo cột" |
| RAIL-016 | Chuyển sang tab | thiếu | CÓ `MoveTo(n)` một mục cho mỗi nhóm khác; không có nhóm khác thì `MoveToNone` disabled |
| RAIL-016 | Tách ra | thiếu | CÓ `MoveOut` (`detach_session`); disabled: chưa mở, tab chỉ 1 pane, đủ 4 nhóm |
| RAIL-016 | Đóng các pane khác | thiếu | CÓ `CloseOthers`: chỉ các tab session cùng nhóm, qua `CloseMany` (hộp xác nhận); shell / tool KHÔNG bị đóng |
| RAIL-016 | Thay đổi của lượt | thiếu | CÓ `TurnReview` -> `RailEvent::Agent` -> `agent_tool(TurnReview)`; disabled khi không có thay đổi |
| RAIL-016 | Compact, Background context | thiếu | CÓ -> `agent_tool(Compact / CtxSources)` (sheet sẵn có); Compact disabled khi session đã kết thúc |
| RAIL-016 | Fork, link Telegram | không có đích trên win | hiện disabled "Chưa có trên Windows" |
| RAIL-020 | Thả lên tab khác = chuyển / gộp | chỉ thả hàng ghim, thả vào strip / canvas | CÓ: thả hàng session lên hàng session cùng project = `MergeInto` (mở hàng đích nếu chưa mở, không tạo pane trùng). Cặp cùng ghim vẫn là đổi thứ tự ghim |
| RAIL-020 | Thả khoảng trống = tách | thiếu | CÓ: thả lên đầu project / dòng worktree cùng project = `Isolate` (mở thành nhóm riêng bên phải) |
| RAIL-020 | Project khác = chặn có nhãn | thiếu | CÓ: vùng đỏ + dải nhãn "Khác project, không gộp được" (hoặc "Máy khác") dưới list khi kéo; thả không làm gì |
| RAIL-020 | Ghost + vạch chỉ + vùng sáng | ghost + vạch ghim | thêm vùng sáng theo `theme.focus` (gộp 18%, tách 10%), đỏ theo `Status::Error` (chặn); không thêm motion mới nên không cần nhánh giảm chuyển động |
| RAIL-021 | Kéo hàng vào canvas | CÓ sẵn (strip, thân nhóm, mép, canvas rỗng) | giữ |
| RAIL-021 | Kéo đầu project vào canvas | thiếu | CÓ: thả `DraggedProject` lên vùng chính khi đang ở trang Workspace -> `open_project` sẵn có (focus tab của project, không thì mở session đầu); tô nền nhẹ khi kéo qua |

Máy ghép: mọi hành động workspace mới chỉ cho hàng local; hàng của máy khác hiện disabled "Máy khác"; kéo từ / thả lên hàng máy khác bị chặn. Map `id -> (machine, path, local, pinned)` dựng từ rows; id trùng giữa 2 máy bị coi là không local (chặn).

## Giữ shell đang chạy và scrollback (yêu cầu cứng)

Mọi thao tác gộp / tách / chuyển chỉ dùng `move_tab`, `drop_to_new_group`, `drop_session` có sẵn: giữ nguyên `TabId`, nên `terms` (TerminalView theo TabId) và scrollback không bị tạo lại. Không có đường nào gọi `close` trừ "Đóng". Test khẳng định `TabId` của t-rail / t-review và tab shell không đổi qua Gộp rồi Tách (`bulk_group_merges_into_one_tab_and_split_apart_keeps_every_tab_alive`) và test layout `merge_pulls_sessions_into_one_group_and_keeps_tab_ids`. Focus theo tab vừa chuyển nhờ `drop_session` + `after_change` -> `focus_active`.

## Đã đổi

Mới:
- `apps/win/src/features/workspace/regroup.rs` (285 dòng): `Layout::{merge_sessions, merge_onto, detach_session, split_sessions, split_beside, move_session, session_peers, shape}` + các hàm `WorkspaceView` tương ứng + 7 unit test.
- `apps/win/src/features/rail/shape.rs` (210): `Gate`, `RailShape` (hình dạng layout cho rail, gate gộp / tách / chuyển / đóng khác), `RegroupOp`, `RailAgent`, các khoá lý do `WHY_*`, 4 unit test.
- `apps/win/src/features/rail/dnd.rs` (~260): `row_infos`, `project_above`, `aim`, `drop_style`, `RailView::{drop_target, drop_on, set_drag_hint, drag_hint_layer}` + 5 unit test.
- `apps/win/src/features/rail/menu_ui.rs` (189): phần `impl RailView` của menu tách khỏi `menu.rs` (menu hàng + menu chọn nhiều render mục disabled kèm lý do).
- `apps/win/tests/rail_win15.rs`: 6 gpui test.

Sửa:
- `rail/menu.rs`: `MenuItem` +12 biến thể (`MoveTo(u8)`), `MenuEntry`, `BulkItem::{Group, Ungroup}`, `bulk_gate`, `menu_items(facts, shape, id) -> Vec<MenuEntry>`; 4 unit test thay test cũ.
- `rail/view.rs`: `RailEvent::{Regroup, Agent}`, trường `shape`, `proj`, `drag_hint`, `set_shape`, `shape()`, dải hint trong `render`.
- `rail/render.rs`, `rail/project.rs`: hàng session / project / worktree nhận thả qua `drop_target`.
- `rail/select.rs`: `bulk` xử lý Group / Ungroup. `rail/mod.rs`: module + export mới.
- `workspace/mod.rs`: `mod regroup`.
- `app/root.rs` (397 dòng): xử lý 2 `RailEvent` mới, `Focused` -> `set_shape`, vùng thả `DraggedProject`. `app/root_ops.rs` (316): `rail_shape`, `regroup`, `rail_agent`, `drop_project_on_canvas`.
- `vm/model.rs` 303 -> 289 dòng (chuyển `state_for`, `questions_of` sang `vm/model_marks.rs`, 238 dòng; không đổi hành vi).
- i18n `apps/win/i18n/{en,vi}.json`: 29 key mới `rail.menu.*`, `rail.bulk.group / ungroup`, `rail.why.*`, `rail.drop.*` (en + vi đủ).

Thay đổi hành vi cần biết: hàng session KHÔNG ghim giờ cũng nhận thả (trước chỉ hàng ghim). Thả hàng ghim lên hàng ghim vẫn đổi thứ tự ghim; ghim lên không ghim hoặc ngược lại là gộp. `RailView::set_open` còn nguyên nhưng Root dùng `set_shape`.

## Tiêu chí brief

1. Menu chọn nhiều Gộp / Tách / Đóng: đạt (chưa compile).
2. Menu hàng đủ, mục không đích disabled kèm lý do: đạt (chưa compile); split chỉ shell, split xuống / fork / Telegram disabled.
3. Kéo lên hàng khác = gộp, khoảng trống = tách, project khác = chặn có nhãn: đạt (chưa compile).
4. Kéo hàng / đầu project vào canvas: đạt (chưa compile).
5. Luật: không giết shell, giữ scrollback, focus theo tab vừa chuyển, đóng nhiều qua hộp xác nhận sẵn có, khác project chặn, khóa máy ghép: đạt theo thiết kế, test viết, chưa chạy.
6. Ghost + vạch + vùng sáng theo token: đạt; motion: không thêm motion nên không cần nhánh giảm chuyển động.
7. Nhìn thấy: CHƯA NHÌN. Không chụp được `docs/qa/native/win/RAIL15/`. Cần chủ nhân duyệt: menu dài (20 mục) có bị tràn đáy màn không (`kit::context_menu` chưa kiểm clamp), vùng thả đỏ / sáng dark + light, dải hint dưới list.

## Test (CHƯA COMPILE, CHƯA CHẠY)

Lệnh cần chạy sau (máy rảnh ổ đĩa): `cargo test --locked -j 4 -p orrery-win rail` rồi `cargo test --locked -j 4 -p orrery-win --test rail_win15 --test rail_p47 --test ui_round5 --test ui_round6 --test ui_round7 --test fix_1217`, cuối cùng `cargo clippy --locked -j 4 -p orrery-win --all-targets -- -D warnings` và `node scripts/native-arch-check.mjs` (đã chạy: chỉ còn lỗi cũ `ui-base theme/generated.rs 4122 dòng`, không thuộc gói này).

Test đã viết: 7 (regroup) + 4 (shape) + 4 (menu) + 5 (dnd) unit; 6 gpui trong `rail_win15.rs`. `rustfmt --check` đã chạy trên các file mới / sửa: sạch phần mới (còn vài diff cũ không thuộc gói trong `view.rs`, `render.rs`, `project.rs`).

## Điểm nghi ngờ khi compile

- `rail/dnd.rs` `drop_style`: closure trả về `impl Fn(StyleRefinement, &DraggedSession, &mut Window, &mut App) -> StyleRefinement`, suy luận higher-ranked; nếu lỗi thì chuyển thành `Box<dyn Fn>` hoặc inline closure.
- `rail/dnd.rs` `drop_target`: `ev.drag(cx).0.clone()` trong `cx.listener` của `on_drag_move::<DraggedSession>`; `ev.bounds.contains(&ev.event.position)`; `Status::Error.color(th)` với `th = theme(cx)` giữ borrow tới trước `cx.listener` (đã copy `focus`, `danger` ra trước).
- `rail/dnd.rs` `hint_key`: `Aim::Blocked(why) => Some(*why)`.
- `rail/menu_ui.rs`: closure `.map(|sid| self.title_of(sid, cx))` bắt `cx: &mut Context` rồi ép sang `&App`; `row.opacity(0.5)` trên `Stateful<Div>`; hai nhánh `match entry.gate` cùng kiểu `Stateful<Div>`.
- `app/root.rs` dòng ~322: `.when(drop_zone, |d| d.drag_over::<DraggedProject>(..).on_drop(cx.listener(..)))` cần `d` là `Stateful<Div>` (có `.id("main-area")`); `cx` bị mượn trong closure `when`.
- `workspace/regroup.rs` `merge_sessions`: `list.iter().find(|s| self.find_session(s)...)` ép `&&&String -> &str`; nếu lỗi thêm `.as_str()`.
- `tests/rail_win15.rs`: `assert_eq!(after[1], [TabKind::Session(..)])` (Vec so với mảng); `select_two` dựa vào hành vi `toggle_multi` (đã đọc `select.rs`).
- `tests/rail_win15.rs` test `row_menu_moves...`: SplitRight tạo shell thật (`TerminalView::spawn`) trong test, giống `ui_round8` nên chắc ổn.
- i18n: nếu có test quét key dư / thiếu, kiểm 29 key mới.

## Spec sai / quyết định cần chủ nhân

- SPEC-08a RAIL-015 / 020 viết cho mô hình tab-chứa-pane của web; win map sang nhóm (cột) như bảng AUDIT. Nếu chủ nhân muốn khác (vd tab strip của nhóm = "tab"), chỉ cần đổi nhãn.
- RAIL-020: `core-vm::derive::rail_ui::drag::drop_target` tính theo toạ độ y của danh sách pixel; GPUI cho sẵn đích theo từng hàng (`drag_over` / `on_drop`), nên win dùng `dnd::aim` cùng ngữ nghĩa Merge / Detach / Blocked trên từng hàng thay vì dựng toạ độ giả. Không đổi quy tắc, nhưng là bản thứ 2 ở tầng win; nếu muốn đồng nhất mac thì đề xuất đưa `aim` xuống core-vm (gói riêng).

## Ngoài phạm vi (không làm)

- Chọn loại pane khi Split phải (agent / browser): cần launcher có đích nhóm; hiện chỉ shell. Cần sửa `features/launch` (agent khác đang sửa).
- Split xuống: layout win chỉ có cột.
- Fork session, link Telegram: chưa có trên win (hiện disabled).
- Thả hàng session vào chế độ Icons (hàng icon không có drag sẵn) và kéo từ `Orbit` / `Inbox`.
- Canvas drop của hàng máy ghép vẫn mở như cũ (`DraggedSession` chỉ mang id); chặn ở canvas cần đổi `ui/kit/drag.rs` mang (machine, id).
- Menu dài: cần kiểm clamp ở `ui/kit/timeline.rs::context_menu` (ngoài phạm vi).

## Dòng index đề xuất (main ghi vào `.code_index/win-monitor.md`)

- `features/workspace/regroup.rs`: `Layout::{merge_sessions, merge_onto, detach_session, split_sessions, split_beside, move_session, session_peers, shape}` giữ TabId; `WorkspaceView` bọc + `after_change`.
- `features/rail/shape.rs`: `RailShape` (hình layout cho rail), `Gate` (On / Off(lý do)), `RegroupOp`, `RailAgent`.
- `features/rail/dnd.rs`: `aim` (Reorder / Merge / Detach / Blocked), `row_infos`, `drop_target` gắn lên hàng; hint kéo dưới list.
- `features/rail/menu_ui.rs`: impl menu của `RailView`; `menu.rs` giờ thuần (types + `menu_items` có gate).
- `Root::{regroup, rail_agent, rail_shape, drop_project_on_canvas}` trong `app/root_ops.rs`.

## Commit message đề xuất

feat(win): rail merge and split tabs, full row menu with gated items, drag rows to join, isolate or block by project, drop project heads on the canvas (WIN-RAIL15)

## Vòng 1 sửa theo review (không có HIGH)

Vẫn CHƯA COMPILE, CHƯA CHẠY TEST. `rustfmt --check` sạch trên phần sửa.

1. MED hồi quy ghim: `aim` (`rail/dnd.rs`) kiểm `from.pinned && to.pinned` TRƯỚC nhánh project / remote, nên ghim thả lên ghim luôn là `Reorder` (đúng `drop_pin` + `ref_of` cũ), kể cả khác project hoặc hàng máy ghép. Chỉ chặn khi id trùng giữa 2 máy. Đã đọc `git show HEAD:.../render.rs`: cũ chỉ hàng ghim nhận thả. Test `pinned_onto_pinned_always_reorders_even_across_projects_and_machines`.
2. Chưa ghim thả lên ghim = gộp: GIỮ. Test `unpinned_onto_pinned_merges_as_rail_020_asks`.
3. Hint treo: thêm `hint_owner` (đích đang giữ hint). Mỗi hàng báo `inside` trong `on_drag_move`: vào hàng thì ghi hint + owner; rời hàng chỉ xoá khi chính hàng đó là owner, nên 2 handler không tranh nhau; chỉ `notify` khi giá trị đổi (`track_drag`). Xoá khi thả hoặc hết kéo. Chưa có test tự động (cần drag thật), ghi vào CHƯA NHÌN.
4. `SplitRight` ở hàng chưa mở: `Off(WHY_NOT_OPEN)` (theo `RailShape::is_open`); test thêm trong `workspace_items_follow_the_layout`.
5. `Layout::split_beside` kiểm đủ `MAX_GROUPS` trước khi đổi `active` / `focused`; test thêm trong `split_beside_focuses_the_sessions_group_before_splitting`.
6. Thả lên đầu project khi đủ 4 nhóm: `aim` nhận `can_split`, trả `Blocked(WHY_MAX)` ("Đã đủ số tab") thay vì nhét vào nhóm đang focus; test `a_full_layout_blocks_isolating_with_a_reason`. `can_split` lấy từ `RailShape` lúc render và lúc thả.
7. Nhãn "Đóng các pane khác" đổi thành "Đóng các session khác trong nhóm…" / "Close other sessions in this group…" (en + vi).
8. Trùng id giữa 2 máy: bỏ phép đoán theo hàng đang hiện. `vm_dup(vm, id)` = id có cả trong state local lẫn một peer (toàn bộ state vm, không phụ thuộc máy thu gọn); `aim` nhận `dup` và chặn. `facts()` giờ dựng từ `SessionRef` của chính hàng (`ref_at` lấy machine từ hàng Machine phía trên; chuột phải gọi `open_menu_ref`) và đọc `vm.state_for(ref)` thay vì `state_of(id)` khớp đầu tiên; ghim, copy cwd, tiêu đề menu cũng theo ref đó. Test unit `an_id_shared_by_two_machines_is_blocked_whatever_the_rows_show`, `session_refs_carry_the_machine_of_their_own_row`; test gpui `a_shared_id_with_a_collapsed_machine_is_blocked_and_keeps_its_own_facts` (2 máy cùng id L00, máy ghép thu gọn).

Không sửa: không có mục nào bị bỏ. Lưu ý còn lại: `bulk()` và phím F2 vẫn tra `facts(id)` theo `ref_of` (hàng đầu tiên khớp id); id trùng đã bị chặn ở mọi thao tác workspace nên không gây sai, chỉ có thể hiện nhãn hơi lạc khi chọn nhiều hàng trùng id.

Điểm nghi ngờ compile thêm: `rail/dnd.rs` `drop_style` closure dùng `&|id| vm_dup(ctx.vm.read(cx), id)` với `cx: &mut App` bị bắt trong closure con; `render.rs` closure `match &menu_ref` trong `cx.listener`.
