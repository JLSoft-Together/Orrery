# ORCA-FIX12D: report

Trạng thái: DONE (4/4 mục brief), có 1 lệch so với câu chữ brief theo đúng nguồn Orca (xem "Còn lại / lệch" 1). Test xanh, clippy sạch, ảnh đã tự xem.

## Nguồn Orca (file:line, `D:\work\ref\orca\src\renderer\src\`)

| Điểm | Nguồn |
|---|---|
| Cột sidebar phải là con của khung ngoài, nằm ngoài cột trái chứa titlebar: cao hết cửa sổ, titlebar workspace dừng ở mép trái sidebar | `app-shell/AppWorkspaceShell.tsx:188-196` ("Keep the non-workspace titlebar from spanning the right sidebar"), `:305-326` |
| Bản Windows (có `hasDesktopWindowChrome`): hàng đầu cột cao `--app-header-height` (36), là vùng kéo (`right-sidebar-header-drag`), viền dưới, chừa phải `--window-controls-width` (138), chỉ có nút ẩn sidebar `ml-auto pr-1` sát bên trái nút cửa sổ | `components/right-sidebar/activity-bar/right-sidebar-top-activity-bar.tsx:93-107`, `assets/main.css:2741-2743` (drag), `:2761-2763` (nút no-drag), `:2779-2782` (inset) |
| Tab icon (Changes / Files / Log) xuống đầu thẻ panel: dải `h-10` (40), `px-2`, viền dưới, nền `--sidebar` | `right-sidebar-top-activity-bar.tsx:39-40, :111-125` ("Keep navigation in the body so custom desktop titlebars remain visually native"), `layout/right-sidebar-titlebar-drag-regions.ts:11-12`, `RightSidebar.tsx:363-366`, `layout/right-sidebar-panel-card.tsx:15-22` |
| Nút min / max / close cố định góc trên phải, nằm đè lên hàng đầu sidebar | `assets/main.css:2693-2702` (`.window-controls` fixed top 0 right 0) |
| Nút bật sidebar trên titlebar chỉ hiện khi sidebar đóng; mở thì nút ẩn nằm trong đầu sidebar | `app-shell/chrome/TitlebarMainStrip.tsx:53-54`, `RightSidebar.tsx:266-285` |
| Sidebar mở thì dải tab workspace không chừa chỗ cho nút cửa sổ / nút bật | `components/tab-group/panel/TabGroupHeaderStrip.tsx:41-44, :61` |
| Tay kéo đổi rộng `h-full`, no-drag | `layout/right-sidebar-resize-handle.tsx:67` |
| Hàng đầu sidebar nằm trên nền khung (trong suốt), viền trái 1 px của cột chạy cả chiều cao | `assets/main.css:2056-2060`, `:2433-2437` |

## Đã đổi (`apps/win/`)

| File:dòng | Nội dung |
|---|---|
| `src/app/root_view.rs:96, :128-133` | Sidebar hiện: thân = hàng [cột trái (titlebar + hàng rail / cây / thẻ), cột sidebar cao hết]. Sidebar không hiện: cột [titlebar, hàng] như cũ (bounds không đổi) |
| `src/app/titlebar.rs:70, :102, :116` | `title_bar(.., side_right, ..)`: sidebar hiện thì bỏ `pr` 138 cho nút cửa sổ và ẩn `titlebar.side-right` |
| `src/app/root_side.rs:78-79` | `place(row, title)`: có hàng đầu khi titlebar tự vẽ và không fullscreen |
| `src/features/workspace/side_view.rs:129` | `place` nhận `title`, lưu cờ |
| `src/features/workspace/side_view.rs:191-218` | `close_button` (thêm `occlude`), `title_row`: `side-right.title` cao `TITLEBAR_H`, `window_control_area(Drag)`, `justify_end`, `pr(CAPTIONS_W + 4)`, viền dưới `side_divider`, không nền (nền khung) |
| `src/features/workspace/side_view.rs:221-242` | `head`: có hàng đầu thì dải tab cao 40, nền `side_right`, không nút ẩn; không có (mac / fullscreen) thì 36 + nút ẩn như cũ |
| `src/features/workspace/side_view.rs:256, :291` | tay kéo `occlude` (no-drag như Orca, khỏi bị coi là caption ở 36 px trên); `children(title)` |
| `src/ui/tokens/shell.rs:13, :196-197` | `Frame::CAPTIONS_W` 138, `SideRight::CARD_STRIP_H` 40, `SideRight::TITLE_PAD_R` 4 |
| `tests/side_title_fix12d.rs` (mới, 206) | 4 test (dưới) |
| `tests/side_right_fix11a.rs:65-69` | `beside_the_card`: cột top 0, đáy = đáy thẻ, hàng đầu 36, dải tab 40 (trước: top = top thẻ, dải 36) |
| `tests/orca_parity.rs:59-61` | `side-right.title` 36, `side-right.top` 0, `side-right.head` 40 (nguồn ghi kèm) |

Không đụng `src/os/win/**`: GPUI tự trả `HTCAPTION` cho hitbox `Drag` và `HTMINBUTTON / HTMAXBUTTON / HTCLOSE` cho nút (`gpui-pre-0.3.16/src/window.rs:2528-2537`, `elements/div.rs:2696-2700`); thêm vùng `Drag` thứ 2 không đổi đường đó. Nút cửa sổ vẫn vẽ sau cùng (đè lên hàng đầu sidebar), `HTMAXBUTTON` không đổi nên Snap layout giữ nguyên.

## Test số thật (trong `apps/win`)

| Lệnh | Kết quả |
|---|---|
| `bash ../../.jin/logs/wc.sh f12d-t1 test --locked -j 4 --no-fail-fast --test side_title_fix12d --test side_right_fix11a --test orca_parity` | exit 0, 3 bộ, 17 đạt |
| `... wc.sh f12d-t2 test --locked -j 4 --no-fail-fast --test ws_head_titlebar --test window_orca_frame --test side_compact_fix12a --test window_titlebar --test orca_parity_parts --test ws_orca5 --test ws_fix12b --test chrome --test window_frame --test fix_1218 --test term_paint_op5 --test ui_round8 --test i18n_keys` | exit 0, 13 bộ, 61 đạt |
| `... wc.sh f12d-clip clippy --locked -j 4 --all-targets -- -D warnings` | exit 0, sạch |
| Kiểm đỏ (`f12d-mut`): trả `root_view` về đặt sidebar trong hàng dưới titlebar | exit 1, 11 đỏ (`side_title_fix12d` 3/4, `side_right_fix11a` 6/8, `orca_parity` 2/2); đã chép lại bản sửa, `cmp` khớp |

`side_title_fix12d.rs`:
1. `one_group_keeps_its_tabs_in_the_titlebar_left_of_a_full_height_sidebar`: 1 nhóm, 1280: cột top 0, hàng đầu top 0 cao 36, phải = mép cửa sổ, đáy cột = đáy thẻ = top status bar, thẻ top 36; `titlebar` top 0, phải = mép trái sidebar; không còn `titlebar.side-right`; nút ẩn nằm trong hàng đầu, 3 nút cửa sổ top 0, không chồng nút ẩn (khe 4), tab sidebar nằm dưới hàng đầu; `ws.strip.0` top 0, phải <= mép sidebar; hit test (dưới).
2. `two_groups_keep_the_name_titlebar_left_of_the_sidebar`: 2 nhóm, light: như trên, `titlebar.name` và 2 dải nằm trái sidebar, dải ở dưới titlebar.
3. `a_closed_or_squeezed_sidebar_gives_the_titlebar_back`: đóng: titlebar hết bề rộng, có `titlebar.side-right` trái vùng nút cửa sổ, không có hàng đầu sidebar; mở; 800 (tự ẩn): như đóng; 900: cột cao hết, rộng 260; 1280 lại; Ctrl+Alt+B đóng: như đóng.
4. `the_caption_reserve_matches_the_window_buttons`: `CAPTIONS_W` = 46 x 3.

Hit test caption: `TestAppContext` không có API gọi callback hit test vùng điều khiển (`platform/test/window.rs:36, :663` private; `Frame::hit_test` `pub(crate)`). Test chép đúng luật GPUI (`window.rs:1186-1208`: đi ngược thứ tự vẽ, dừng ở hitbox `BlockMouse` = `occlude`; `:2533`: vùng điều khiển đầu tiên có trong danh sách) và chạy trên bounds thật: điểm trống hàng đầu sidebar = Drag, điểm trống dải tab workspace = Drag, nút ẩn / tay kéo / tab sidebar / `titlebar.menu` / tab workspace / nút + = client, nút phóng to = Max, nút X = Close. Phần "phần tử nào có `occlude`" lấy theo code (không đọc được từ test).

Sidebar đóng: `side_right_fix11a::closed`, `ws_head_titlebar`, `window_orca_frame`, `side_compact_fix12a`, `window_titlebar` xanh không sửa.

## Ảnh

`D:\work\web\claude-code-monitor\.jin\shots-fix12d\`: `win-side-right`, `win-side-right-log`, `win-workspace-single`, neutral-dark + neutral-light, vi, 1280 (6 ảnh). Lệnh: PowerShell, bỏ `SHELL`, `ORRERY_SCENES_OUT=...\.jin\shots-fix12d`, `ORRERY_SCENES_THEMES=neutral-dark,neutral-light`, `ORRERY_SCENES_ONLY=<cảnh>--<theme>--vi--1280,...`, `cargo test --locked -j 4 --features qa-shot --test scene_shots -- --ignored record_scene_shots`. Đã xem: side-right dark, side-right-log light, workspace-single dark.

- Sidebar mở: cột chạy từ mép trên cửa sổ tới status bar; hàng trên cùng của cột chỉ có nút ẩn sát bên trái 3 nút cửa sổ, còn lại trống (kéo được); dải tab Thay đổi / Files / Git Log ở hàng dưới, cao 40. Dải tab workspace + nút + dừng ở mép sidebar (x 930).
- Light: phần titlebar giữa lấy màu dải (trắng), hàng đầu sidebar màu khung (xám), có đường ranh tại mép sidebar.
- Sidebar đóng (`win-workspace-single`): như trước, nút bật sidebar cạnh nút cửa sổ.

## Chủ nhân cần thử tay

- Kéo cửa sổ ở vùng trống hàng đầu sidebar (trái nút ẩn) và vùng trống dải tab workspace; double-click 2 vùng đó phóng to / thu lại.
- Rê nút phóng to thấy Snap layout; bấm min / max / X khi sidebar mở.
- Bấm nút ẩn trong hàng đầu sidebar (không bị kéo cửa sổ thay vì bấm); rê nó thấy tooltip.
- Kéo mép trái sidebar ở đoạn 36 px trên cùng (ngang titlebar) và ở giữa: đổi rộng, không kéo cửa sổ.
- Thu hẹp cửa sổ: tới < ~860 sidebar ẩn, titlebar trở lại dạng thường, nút bật hiện lại; kéo rộng ra sidebar hiện lại cao hết.
- DPI 125% / 150% và màn thứ 2: vùng kéo / nút vẫn đúng chỗ.
- Fullscreen (F11 nếu có) và 2 nhóm pane.

## Còn lại / lệch

1. Brief ghi "thanh tab icon ... nằm cùng hàng titlebar". Orca bản Windows (có nút cửa sổ tự vẽ) KHÔNG đặt tab lên hàng đó: hàng đầu chỉ có nút ẩn + vùng kéo, tab xuống dải 40 trong thẻ (`right-sidebar-top-activity-bar.tsx:93-107, :111-125`). Tab lên hàng titlebar chỉ là bản mac / không có nút cửa sổ (`:128-150`). Con làm theo bản Windows. Muốn tab lên hàng titlebar thì ở 350 chỉ còn ~170 px sau 138 px nút cửa sổ + nút ẩn.
2. Dải tab sidebar đổi 36 thành 40 và nền thành `side_right` (Orca `h-10` trong thẻ `bg-sidebar`); test cũ `side_right_fix11a::beside_the_card` và `orca_parity` đổi số theo.
3. Hit test chỉ kiểm bằng mô phỏng luật GPUI trên bounds thật (xem trên); việc phần tử có `occlude` hay không thì không đọc được từ test.
4. Mac (`own_titlebar()` = false) và fullscreen: không có hàng đầu, sidebar giữ đầu 36 có tab + nút ẩn như cũ; cột vẫn cao hết vùng dưới thanh hệ thống.

## Ngoài phạm vi

- `rustfmt --check` báo dòng dài có sẵn ở `root_view.rs:2, :90`, `titlebar.rs:87`, `side_view.rs:247` (không phải dòng của gói).

## Đề xuất `.code_index`

- `win-workspace.md`, dòng sidebar phải thêm: "Cột cao hết cửa sổ: hàng đầu `side-right.title` (36, `Drag`, nút ẩn `occlude` cách nút cửa sổ 4, chừa `Frame::CAPTIONS_W`), dải tab `side-right.head` 40 trong thẻ; không có titlebar tự vẽ thì đầu 36 cũ | `apps/win/src/features/workspace/side_view.rs::title_row`, `head`; test `side_title_fix12d.rs`".
- `win-shell.md`, bất biến: "Sidebar phải hiện: thân = [cột trái (titlebar + hàng), cột sidebar]; titlebar dừng ở mép sidebar, bỏ chừa 138 và nút `titlebar.side-right`; nút cửa sổ vẫn vẽ sau cùng đè lên hàng đầu sidebar (`app/root_view.rs` render, `app/titlebar.rs::title_bar`)".
- `_meta.md`: "FIX12D 18/12: sidebar phải cao hết cửa sổ theo Orca bản Windows, titlebar dừng ở mép sidebar".

## Commit message đề xuất

feat(win): full height right sidebar with a draggable caption row holding its hide button, tabs in a 40px card strip, titlebar and tab strip stopping at the sidebar edge as in Orca

## File đã sửa

- `apps/win/src/app/root_view.rs`
- `apps/win/src/app/titlebar.rs`
- `apps/win/src/app/root_side.rs`
- `apps/win/src/features/workspace/side_view.rs`
- `apps/win/src/ui/tokens/shell.rs`
- `apps/win/tests/side_title_fix12d.rs` (mới)
- `apps/win/tests/side_right_fix11a.rs`
- `apps/win/tests/orca_parity.rs`
- `.planning/native-ui/wp/ORCA-FIX12D.md` (Nhật ký)
