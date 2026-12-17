# ORCA-OP3: report

Trạng thái: PARTIAL. 3A và 3B compile, test xanh, clippy sạch. CHƯA đo perf, CHƯA bấm thật (`live.ps1`), CHƯA NHÌN ảnh: chờ main báo máy rảnh.

## 3A (đã compile)
| Phần | Kết quả | File (`apps/win/`) |
|---|---|---|
| Tách file | `root.rs` 398 còn 280 dòng | `src/app/{root,root_view}.rs` |
| App rail | Cột 40, 8 nút trang + Cài đặt, nút 28, icon 15, cách 14, chấm báo 7 khi có session chờ | `src/app/app_rail.rs` |
| Khung và thẻ | Nền khung xám; nội dung là thẻ bo 8, viền 1, cách phải 6; màn gọn cách thêm trái và dưới 6. 4 góc được tô lại vì GPUI chỉ cắt theo hình chữ nhật | `src/app/shell_card.rs` |
| Status bar | Cao 24, đệm 14, quota chữ 11, bỏ vạch ngăn; cửa sổ hẹp thì cuộn ngang, không tràn | `src/features/statusbar/view.rs` |
| Toast | Rộng 416, cách phải 16, cách đáy 40, X tròn ở góc, nút nằm dưới chữ, hiện mờ dần | `src/app/toasts.rs` |
| Banner, ô tên layout | Nút 24; ô nhập có vòng focus | `src/app/{banners,root_modes}.rs` |

File khác của 3A: `src/app/mod.rs`, `i18n/{en,vi}.json` (khoá `rail.inboxCount`), `src/features/rail/peek.rs` (main giao: thẻ xem nhanh cộng `AppRail::W`), `tests/window_orca_frame.rs`.

Danh sách đủ 3A: `src/app/{root,root_view,app_rail,shell_card,toasts,banners,root_modes,mod}.rs`, `src/features/statusbar/view.rs`, `src/features/rail/peek.rs`, `i18n/{en,vi}.json`, `tests/window_orca_frame.rs`.

## 3B
Titlebar tự vẽ cao 36: icon Orrery, nút mọi lệnh, nút đổi kiểu cây, tên cửa sổ, 3 nút 46x36. Nút cửa sổ dùng font icon của Windows (Orca trên Windows cũng để hệ thống vẽ). Nút đóng trả `HTCLOSE`, GPUI gửi `WM_CLOSE`, nên đi qua `close_guard` như cũ. Mất focus thì chữ và icon mờ 80%.

- File riêng: `src/app/titlebar.rs`, `src/window/{chrome,mod,frame,compact,main_win}.rs`, `src/os/dwm.rs`, `tests/window_titlebar.rs`.
- Hunk trong file chung: `src/app/mod.rs` (`pub mod titlebar`), `i18n/{en,vi}.json` (5 khoá `window.*`), `src/app/root_view.rs` (`bar`, `caption`, `.children(bar)`, `.children(caption)`, `.occlude()` ở scrim).
- Bản 3A nguyên vẹn của các file chung: `.jin/tmp/op3/3A/`. Gỡ 3B = chép 4 file đó về và bỏ các file riêng.

## Test
| Lượt | Kết quả |
|---|---|
| `window_orca_frame` (3A) | 7 đạt |
| 33 bộ liên quan (3A), gồm `arch`, `window_*`, `boot`, `chrome`, `ui_toasts`, `kit_orca*`, `fix_121*`, `rail_*`, `ui_round*` | 224 đạt, 1 đỏ: `perf_orbit::board_and_rail_modes_30x6` |
| `window_orca_frame` thêm test thẻ xem nhanh | đỏ trước khi sửa (280, đúng phải 320), sau khi sửa đạt |
| `cargo check --tests` (3A + 3B, -j 2) | sạch |
| op3b: 21 bộ gồm `window_titlebar` 5, `window_orca_frame` 8, `window_reopen`, `boot`, `window_*`, `arch`, `chrome`, `ui_toasts`, `kit_orca*`, `fix_1216`, `fix_1218`, `compact_p46`, `rail_*`, `ui_round6`, `palette_win` | 153 đạt, 0 đỏ |
| `--lib` không lọc | 1102 đạt, 0 đỏ |
| clippy `--all-targets -D warnings` | sạch (1 cảnh báo có sẵn trong `host-core`) |

- `perf_orbit`: ngưỡng 60ms, đo 59 tới 74ms lúc máy 99% CPU. Đo so với bản cũ bị dừng giữa chừng, số bỏ. CHƯA BIẾT 3A có làm chậm hay không.
- `window_titlebar` 5 test và 7 test đầu của `window_orca_frame` viết sau code, KHÔNG có lượt đỏ trước: test dùng tên selector mới nên code cũ không compile được.
- Để đo bản cũ, con đã tạm đổi 8 file 3A về bản HEAD khoảng 2 phút (04:41 tới 04:44) rồi trả lại, đã so khớp từng byte. Lượt `data17-cores` mở 04:42 có thể đã compile lẫn bản tạm đó, nên chạy lại.

## Còn lại khi máy rảnh
1. Đo `perf_orbit`: bản cũ dựng ở `D:\work\_full17`, không đổi file trong cây chung. `.jin/tmp/op3/before.exe` có thể lẫn file của WIN-DATA17, chỉ dùng tham khảo.
2. `cargo build --locked -j 4`, rồi `pwsh .jin/op3/live.ps1 -Exe <exe>`: kiểm vùng kéo, 3 nút, viền, double-click, menu chuột phải, không cắt mép, đóng xuống tray 3 vòng, vị trí sau khi mở lại. Thư mục `D:\work\_op3live`, cổng 45873.
3. Ảnh vào `.jin/shots-op3/`.

## CHƯA KIỂM, chủ nhân thử
- Kéo cửa sổ bằng chuột thật; rê vào nút phóng to xem bảng snap Win 11.
- Kéo qua màn khác DPI; phóng to trên màn phụ.
- Windows 10: icon nút cửa sổ.

## Lệch Orca
- Titlebar chạy hết chiều ngang; Orca đưa dải tab lên đó. Dải tab thuộc OP5.
- Workspace còn đệm 8 và khung riêng nên hiện 2 lớp viền cho tới khi OP5 bỏ.
- Toast xếp dọc, không gập chồng; chỉ mờ dần, không trượt.
- Không có nút lùi / tới, app rail chưa đi bằng phím mũi tên, tooltip theo con trỏ.
- Viền phải của cây sát viền trái của thẻ nên thấy 2 vạch.

## Ngoài phạm vi
- Sidebar phải (Changes / Files / Git log) có trong SPEC-12 nhưng brief không chia vào 3A / 3B, và cần `vm/prefs.rs`: CHƯA LÀM.
- `features/rail/head.rs`: Cần bạn, Quỹ đạo, Cài đặt giờ trùng với app rail; `rail/view.rs`: bỏ `border_r_1`.
- `features/workspace/render.rs`: bỏ đệm và khung ngoài.

## Commit message
- 3A: `feat(win): Orca-style shell frame with app rail, content card, 24px status bar and 416px toasts`
- 3B: `feat(win): draw our own 36px titlebar with native caption hit areas`
