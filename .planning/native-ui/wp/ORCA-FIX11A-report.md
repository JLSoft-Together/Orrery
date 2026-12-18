# ORCA-FIX11A: report

Trạng thái: DONE (4/4 mục brief). Test xanh, clippy sạch ở file của gói, ảnh đã tự xem. Lệch `side-right.w` đã bỏ khỏi `DEVIATIONS` (danh sách giờ rỗng).

## Quyết định cần chủ nhân biết

- **Mặc định đóng** (`side_right.open = false`). Orca mở sẵn ở cửa sổ chính. Mở sẵn sẽ thu workspace 1280 từ ~954 còn ~604, kéo theo đổi số đo của FIX10A (header 1 nhóm bậc 0), cột chat 364 trong parity và gần hết cảnh ảnh của 2 gói FIX11B / FIX11C đang chạy song song. Muốn giống Orca: đổi default ở `vm/prefs.rs` `RightSide::default` (1 dòng) rồi chạy lại parity / ảnh.
- **Ctrl+B ở mức root**: khi focus ở terminal, Ctrl+B mở / đóng sidebar, không còn gửi `^B` vào shell (tmux prefix, emacs backward-char). Khi focus nằm trong view Files / Changes (kể cả bản trong sidebar), Ctrl+B vẫn là phím cũ ẩn / hiện danh sách bên trong view (context sâu hơn thắng).

## Đã đổi (`apps/win/`, trừ dòng cuối)

| File | Nội dung |
|---|---|
| `src/features/workspace/side_right.rs` (mới, 142 dòng) | Logic thuần: `SideTab` (Changes / Files / Log: id, icon, khoá chữ, `tool(root)` ra `ToolTab`), `room` / `fit` (:54-65: tự ẩn khi `row - 320 < 220`, kẹp 220..max 2000), `clamp_width`, `labels` (tab chưa chọn chỉ icon khi < 300), `remember` (:77, cache LRU 6 view theo tab + project). 4 unit test |
| `src/features/workspace/side_view.rs` (mới, 236 dòng) | `SideRightView`: trạng thái sống (open, width, tab) đọc từ prefs lúc tạo, mỗi lần đổi ghi lại `prefs.side_right`. `place(row)` (:106) Root gọi mỗi frame. `sync_root` (:112) lấy `WorkspaceView::active_cwd` = project của pane đang focus. `pane` (:119) tạo view qua chính `ToolPanes::create` của workspace (không có view thứ 2). Đầu 36 (`side-right.head`, nền `app_canvas`, viền dưới), tab 28 bo 8 icon 14 chữ 12/500 px8 cách 6, chọn nền `tab_active`, nút ẩn `side-right.close` (tooltip có Ctrl+B). Thân nền `side_right`. Tay kéo `kit::seam_hit` ở mép trái (`side-right.handle`), kéo đổi rộng (`DragMoveEvent<SideDrag>`), double-click về 350. Viền trái 1 `side_divider` |
| `src/features/workspace/mod.rs`, `view.rs:94` | export; `WorkspaceView::tool_panes()` |
| `src/app/root_side.rs` (mới, 43 dòng) | `Root::side_right()`, `toggle_side_right` (trang khác thì về Workspace rồi mở), `show_side_right(tab)`, `side_right_slot` (:30): chỉ trang Workspace, không compact / focus mode; `row = viewport - app rail 40 - cây trái` |
| `src/app/root.rs:47,81,163` | trường `side_right` |
| `src/app/root_view.rs:89-90, :116, :125` | sidebar là con thứ 4 của hàng (sau thẻ nội dung), thẻ bỏ lề phải 6 khi sidebar hiện (sidebar chạm mép cửa sổ như `main.css:2063`); action `ToggleSideRight` |
| `src/app/shell_card.rs` | `Inset.right` |
| `src/app/titlebar.rs:102-106, :120` | nút `titlebar.side-right` (chỉ trang Workspace) cạnh nút cửa sổ |
| `src/app/keymap.rs:8, :31, :56` | action `ToggleSideRight`, `ctrl-b` (mac thêm `cmd-b`) ở context root |
| `src/app/commands.rs:38, :186`, `root_modes.rs:37` | lệnh palette `Command::SideRight` "Hiện / ẩn sidebar phải" (Ctrl+B) |
| `src/vm/prefs.rs` | trường mới `side_right: RightSide { open, width, tab }` (serde default + `or_default`, không đổi khoá cũ), `sanitized`; test `right_sidebar_round_trips_and_bad_values_fall_back` |
| `src/ui/tokens/shell.rs` | `SideRight::{MAX 2000, MAIN_MIN 320, LABELS_MIN 300, STRIP_PAD_X 8, CACHE 6}` |
| `src/ui/icons.rs` + `assets/icons/sidebar-right.svg` | `Icon::SidebarRight` (khung có vạch bên phải) |
| `i18n/en.json`, `vi.json` | thêm `keys.ToggleSideRight`, `cmd.sideRight`, `side.toggle`, `side.hide`, `side.empty.title`, `side.empty.body`; tab dùng lại `tab.changes`, `tab.files`, `tab.log` |
| `tests/side_right_fix11a.rs` (mới, 246 dòng) | 8 test (dưới) |
| `tests/orca_parity.rs:56-62`, `orca_parity_support/mod.rs` | frame mở sidebar rồi đo: rộng 350, đầu 36, tab 28, khe thẻ / sidebar 0, mép phải 0; `DEVIATIONS` rỗng |
| `tests/scene_support/side.rs` (mới) + `mod.rs` | cảnh `win-side-right`, `win-side-right-files`, `win-side-right-log` (mở xong trả prefs về như cũ để không lây cảnh sau) |
| `apps/e2e-native/scenarios/shots/scenes.json` | 3 cảnh trên, 1280, win |

Diff / file mở từ view trong sidebar đi qua callback cũ (`open_source` của Changes → `Root::open_source` → tab Files), nên vẫn mở thành `ToolTab`. Lệnh "Changes / Files / Git Log của project này" vẫn mở tab công cụ như cũ (test `tabs_switch_...` kiểm Files).

## Test (trong `apps/win`)

| Lệnh | Kết quả |
|---|---|
| `bash ../../.jin/logs/wc.sh fix11a-lib2 test --locked -j 2 --lib side_right` | exit 0, 4 đạt |
| `... wc.sh fix11a-lib3 test --locked -j 2 --lib -- prefs:: keymap:: workspace:: icons:: shell_card app_rail commands` | exit 0, 73 đạt |
| `... wc.sh fix11a-t4 test --locked -j 2 --no-fail-fast --test orca_parity --test orca_parity_parts --test ws_head_titlebar --test ws_orca5 --test window_titlebar --test window_orca_frame --test side_right_fix11a` | exit 0, 7 bộ, 40 đạt, 0 đỏ |
| `... wc.sh fix11a-t5 test --locked -j 2 --no-fail-fast --test i18n_keys --test chrome --test term_paint_op5 --test ui_round8 --test git_log --test orca_theme --test kit_orca --test window_frame --test fix_1218` | exit 0, 9 bộ, 56 đạt |

Test mới `side_right_fix11a.rs`: Ctrl+B + lệnh palette mở / đóng (sidebar sát phải thẻ, chạm mép cửa sổ, thẻ lấy lại lề 6 khi đóng, prefs `open`); nút titlebar + nút ẩn; kéo mép 100 px ra ~450 và lưu prefs, kéo quá thì kẹp theo chỗ trống (`row - 320`), double-click về 350; tab Files / Log đổi view, lưu tab, quay lại Changes dùng view cache; focus pane khác project (tab Files của `/Users/dev/work/other` ở nhóm phải) thì sidebar đổi project, bấm lại tab nhóm trái thì về `orrery`, 2 view; cửa sổ 900 / 860 / 800 / 1280: 260, 220, ẩn (vẫn `open`), 350; trang Inbox không có sidebar, Ctrl+B ở trang khác thì về Workspace và mở; cửa sổ mới đọc prefs (rộng 300, tab Log).

Kiểm đỏ thật: cho `fit` luôn trả `None` (`side_right.rs:61`): `side_right_fix11a` đỏ 8/8, `orca_parity` đỏ 2 (frame dark / light). Đã trả code (so `cmp` với bản backup).

Clippy: `... wc.sh fix11a-clip clippy --locked -j 2 --all-targets -- -D warnings` exit 1, nhưng 2 lỗi đều ở `src/features/files/md_view.rs:64, :132` (file gói FIX11C đang sửa, không đụng); không lỗi nào ở file của gói. Vì lib lỗi nên target test chưa được clippy lượt này, cần chạy lại sau khi FIX11C sửa xong.

Gate: bỏ qua (chỉ sửa Rust apps/win). Ghi chú lượt trước khi bỏ: `npm run qa -- --no-e2e` không chạy được: bản có cargo chạy cả bộ `cargo test apps/win` (luật đợt cấm), bản `--no-cargo` bị kill ở timeout 300s. Chạy thẳng 4 scan native qa sẽ gọi: `lint-ui-strings` (5 lỗi cũ: `boot/first_run.rs` + mac), `lint-test-ids` (0 lỗi, 78 warning cũ), `lint-feedback` (10 own-timer cũ, toàn mac), `e2e-coverage` (0 lỗi). Không lỗi nào ở file của gói. `node scripts/native-arch-check.mjs`: 2 vi phạm cũ (`generated.rs`, `tokens/parts.rs`), không phải file của gói.

## Ảnh (đã tự xem)

`D:\work\web\claude-code-monitor\.jin\shots-fix11a\`: `win-side-right` (neutral-dark vi / en, neutral-light vi), `win-side-right-files` (dark / light), `win-side-right-log` (dark / light), `win-workspace-single` (dark, đối chiếu), 1280, 8 ảnh, 0 lỗi.

- Sidebar 350 bên phải thẻ, đầu 36 có 3 tab icon + chữ, tab chọn có nền, nút ẩn ở cuối; titlebar có nút sidebar phải cạnh nút cửa sổ.
- Files: cây + ô "Chọn 1 file" vừa khít. Git log: refs + graph + chi tiết commit đọc được nhưng chật.
- Changes: view giữ nguyên bố cục 2 cột (danh sách + diff) nên ở 350 diff bị cắt phải (cắt trong view, không tràn ngang trang).

## Còn thiếu / rủi ro

1. View Changes / Git log được dựng cho cả pane nên chật ở 350 (danh sách + diff / graph + chi tiết cùng lúc). Cần chế độ gọn trong `features/{changes,gitlog}/render*` (gói FIX11B) hoặc Files (FIX11C): sidebar chỉ hiện danh sách, bấm file / commit mở diff thành `ToolTab`. Gói này không đụng render của họ.
2. Đầu sidebar nằm dưới titlebar (Orca cho cột sidebar cao hết cửa sổ, đầu nằm ngang titlebar). Khi 1 nhóm, dải tab trên titlebar vẫn kéo dài qua phía trên sidebar.
3. Mặc định đóng (xem "Quyết định").
4. Chưa có chấm trạng thái trên tab (Orca dùng cho Checks), chưa kéo đổi thứ tự tab, chưa có kiểu thanh dọc 40.
5. Tab Files trong sidebar và tab Files cùng project trong workspace là 2 `FilesView` riêng (2 watch). Mở Git log qua `open_log_push` lúc sidebar đang ở tab Log mà chưa có view cho project đó: view sidebar có thể lấy mất cờ `want_push` trước tab mới.
6. Ctrl+B không còn tới terminal (xem trên).

## Chủ nhân cần thử tay

- Ctrl+B ở terminal, ở Files, ở Changes; nút sidebar phải trên titlebar; nút ẩn trong đầu sidebar.
- Kéo mép trái sidebar (con trỏ đổi thành col-resize), double-click về 350, tắt mở app thấy giữ rộng + tab.
- Thu cửa sổ hẹp dần: sidebar co tới 220 rồi biến mất, không tràn ngang; kéo rộng lại thấy hiện lại.
- Đổi focus giữa 2 pane khác project: sidebar đổi theo. Bấm 1 file trong Changes / Files của sidebar xem có mở đúng tab công cụ.
- Kéo cửa sổ ở vùng trống titlebar khi có nút mới (nút có `occlude`, vùng trống quanh nó vẫn kéo được).

## Đề xuất `.code_index`

- `win-workspace.md`, bảng: "Sidebar phải (Changes / Files / Git log), 350 min 220 max 2000, tự ẩn khi thẻ < 320, LRU 6 view, project = pane đang focus | `apps/win/src/features/workspace/side_right.rs::fit`, `side_view.rs::SideRightView` (`place`, `sync_root`, `pane`), `apps/win/src/app/root_side.rs::side_right_slot`; test `side_right_fix11a.rs`". Selector `side-right`, `side-right.{head,tab.<id>,close,body,handle,empty}`, `titlebar.side-right`.
- `win-shell.md`, bỏ dòng "Còn nợ: sidebar phải", thêm bất biến: "Sidebar phải hiện thì thẻ nội dung bỏ lề phải 6, sidebar chạm mép cửa sổ (`shell_card::Inset.right`); Ctrl+B / `Command::SideRight` ở context root; prefs `side_right { open, width, tab }`, mặc định đóng".
- `_meta.md`: "FIX11A 18/12: sidebar phải 350 cho Changes / Files / Git log, Ctrl+B, kéo rộng, nhớ prefs; `DEVIATIONS` rỗng".

## Commit message

feat(win): Orca right sidebar for Changes, Files and Git log with Ctrl+B toggle, drag resize, saved width and tab, auto hide on narrow windows
