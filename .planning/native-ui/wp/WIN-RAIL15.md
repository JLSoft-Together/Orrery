# WIN-RAIL15: rail gộp / tách tab, menu hàng đủ, kéo thả (RAIL-015, 016, 020, 021)

- Mục tiêu: rail Windows làm nốt 4 dòng trước đây chờ P5: menu chọn nhiều có Gộp thành 1 tab / Tách tab / Đóng; menu hàng có split phải / xuống, chuyển sang tab, tách ra, đóng các pane khác và các mục còn thiếu đã có đích trên win; kéo hàng lên tab khác = chuyển / gộp, thả chỗ trống = tách, project khác = chặn có nhãn; kéo hàng / đầu project vào canvas.
- Spec: SPEC-08a dòng 162, 163, 167, 168. Nguồn web: `apps/web/src/features/rail/lib/{railSelect,railMenu,railDrag}.ts`, `features/next/components/rail/LiveRail.vue:221-506`. Index: `.code_index/win-monitor.md`, `core-vm-rail.md`, `core-vm-workspace.md`. Report trước: `WIN-P4.7-report.md`.
- Có sẵn: core-vm `derive/rail_ui/drag.rs::{drop_target, RailDropAim, RailDragSource}` và phần menu / chọn cùng thư mục; win `features/rail/{select,menu,rows,view,render,project}.rs`, `kit::DraggedSession`, `features/workspace/{layout,layout_ops,ops,view,render}.rs` (`Layout::drop_session`, `drop_session_edge`).
- Bước 1 AUDIT: bảng từng mục của 4 dòng (đã có / thiếu / không có đích trên win). Mục không có đích: hiện disabled kèm lý do như spec, không dựng tính năng mới.
- Luật: rail win là cây O1 (project > worktree > session), không phải danh sách tab: hàng của session chưa mở pane thì Gộp = mở vào tab, không được tạo pane trùng. Gộp / tách / chuyển không giết shell đang chạy, không mất scrollback, focus theo pane vừa chuyển. Đóng nhiều đi qua 1 hộp xác nhận sẵn có. Khác project thì chặn. Máy ghép (remote) khoá theo (machine, id), không dùng id trơn.
- Ghost + vạch chỉ + vùng sáng theo token theme; motion theo token có sẵn, tắt khi giảm chuyển động.
- Phạm vi: `apps/win/src/features/rail/*`, `apps/win/src/features/workspace/*`, `apps/win/src/app/{root.rs,root_ops.rs}`, `apps/win/src/vm/{model.rs,model_marks.rs}` (model.rs đang 303 dòng, tách cho ≤ 300), test `apps/win/tests/`.
- Nhìn thấy được: có. Chụp qua harness `scene_shots` vào `docs/qa/native/win/RAIL15/` nếu được; không thì CHƯA NHÌN.

## Nhật ký
- 2026-12-17 AUDIT xong: 4 dòng RAIL-015/016/020/021, bảng trong WIN-RAIL15-report.md; map spec "tab" sang nhóm (group) của Layout, "gộp" = dồn tab vào 1 nhóm, "tách" = mỗi session 1 nhóm (max 4).
- 2026-12-17 Logic thuần xong: workspace/regroup.rs (Layout merge / split / detach / merge_onto / split_beside, giữ TabId), rail/shape.rs (Gate, RailShape, RegroupOp), rail/dnd.rs (Aim theo hàng), rail/menu.rs (menu_items có Gate); test unit viết, CHƯA COMPILE.
- 2026-12-17 UI xong: rail/menu_ui.rs (menu hàng + menu chọn nhiều có mục disabled kèm lý do), drop_target trên hàng session / project / worktree, hint kéo, Root.regroup / rail_agent / thả project vào canvas, i18n en + vi, tests/rail_win15.rs; model.rs 303 -> 289 dòng. CHƯA COMPILE, CHƯA NHÌN.
