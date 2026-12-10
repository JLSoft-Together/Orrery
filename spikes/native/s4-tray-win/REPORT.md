# S4 tray + toast Windows (WP-05.1), REPORT

Máy: Windows 11 26200 (20 luồng), 10/12/2026. GPUI pin `gpui-kit =0.13.0` + `gpui-pre =0.3.16`, Rust 1.100.1, `tray-icon =0.28.0` (muda 0.22.2), `windows =0.62.2`. Máy chủ nhân đang bật **Do not disturb**, nên toast không hiện banner mà vào thẳng Action Center: các kịch bản cần nhìn / bấm toast bằng chuột ghi "chờ QA tay".

## Kết luận

**Giữ `tray-icon` 0.28.0** cho `apps/win/src/os/tray.rs`. Rủi ro R3 (message của cửa sổ ẩn `tray-icon` không chạy trong vòng lặp GPUI) **không xảy ra**: tạo tray trong foreground task đầu tiên sau `Application::run` (12 ms), `TrayIconEvent` / `MenuEvent` tới handler ngay trong vòng lặp GPUI, `async_channel::try_send` từ handler đánh thức đúng foreground task (35 ms từ lúc post click tới lúc task chạy). Không cần đường lùi Shell_NotifyIconW. Toast WinRT tự dựng XML chạy tốt trên worker thread riêng (COM MTA).

## Bảng 9 kịch bản (SPEC-05 mục 9.3)

| # | Kịch bản | Kết quả | Số đo | Trạng thái |
|---|---|---|---|---|
| 1 | Tạo tray sau `Application::run`, menu 8 chờ + cố định; click phải; đổi menu 10 lần/giây trong 10 s | Menu 17 dòng: 1 header (disabled) + 8 mục chờ + Open, Compact, "Start with Windows" (check), Open log folder, Quit = 5 cố định + 3 phân cách. Click phải mở popup `#32768` sau 23 ms, phím Down x2 + Enter chọn `wait:t0` (header disabled bị bỏ qua), `MenuEvent` về handler và task. 100 lần `set_menu`: trung bình 1 ms, max 19 ms. GDI **51 -> 51**, USER **27 -> 26**, handle 519 -> 519 (CSV `results/handles.csv`, nhãn `rebuild-N`). Lần mở popup đầu tăng 1 lần GDI 42 -> 51, USER 17 -> 27 rồi đứng yên | ĐẠT, tự động |
| 2 | Đổi icon 4 trạng thái x 3 biến thể x 4 cỡ; gate 1 s; đổi DPI | 48 tổ hợp `set_icon` 0 lỗi, 1 499 ms gồm 48 x 20 ms chờ, GDI 42 -> 42, USER 17 -> 17. Gate: 30 đổi trong 3,27 s chỉ áp 3 lần, khoảng cách nhỏ nhất 1 088 ms (cần >= 1 000). Bảng cỡ theo scale: 1,0->16; 1,25->20; 1,5->24; 1,75->24; 2,0->32; 2,5->32. Biến thể theo `SystemUsesLightTheme` đọc được (máy này Dark) | ĐẠT phần tự động. **Đổi DPI thật và nhìn icon đúng cỡ: chờ QA tay** (mục QA tay 1) |
| 3 | Toast 3 nút trả lời + Open + Snooze + Dismiss, app đang chạy | XML dựng giống byte-by-byte bản Tauri (test). Toast 6 nút `Show` thành công, vào Action Center (History có tag). WinRT nói max 5 nút nhưng `Show` **không lỗi** với 6 (Dismiss `activationType='system'`). Link protocol `orrery-s4://menu?...` (tương đương nút bấm: Windows chạy ShellExecute): từ lệnh tới primary nhận link **157, 159, 172, 174, 216 ms** (5 lần), tới pane + key đúng (`Menu { pane, key }`) | Phần chuỗi link ĐẠT < 500 ms. **Bấm nút bằng chuột thật và xem banner / Action Center hiển thị đủ 6 nút hay cắt: chờ QA tay** (mục QA tay 2) |
| 4 | Như 3, thoát app trước khi bấm | Toast `s4` tạo rồi process thoát (exit 0, tray gỡ). Gọi link: process mới thành primary, **tray tạo + UI_READY xong rồi mới xử lý link** (`LINK_COLD_HANDLED` sau UI ready 371 ms), tổng 1 027 ms từ lệnh tới lúc xử lý (gồm khởi động GPUI debug 59 MB) | ĐẠT phần link lạnh. Bấm bằng chuột thật: chờ QA tay (mục 2) |
| 5 | AUMID chưa đăng ký | AUMID riêng `dev.ccm.monitor.s4spike` (không đụng khoá của bản thật). Xoá khoá `HKCU\Software\Classes\AppUserModelId\<aumid>` rồi `Show`: không lỗi, `Setting` = Enabled, History có toast. Đăng ký lại `DisplayName` thì `Show` cũng ổn. `SetCurrentProcessExplicitAppUserModelID` gọi đầu `main` không lỗi | Mặt API ĐẠT. **Tên hiển thị "Orrery" khi thiếu khoá vs có khoá: chờ QA tay** (DND che banner, mục QA tay 3) |
| 6 | Overlay badge 0, 1, 9, 9+; flash Critical / Informational / Cancel | `ITaskbarList3::SetOverlayIcon` (HICON từ BGRA qua `CreateIconIndirect`) trả OK cho 0, 1, 9, 10 (nhãn "9+"). `FlashWindowEx` Critical (`FLASHW_ALL \| FLASHW_TIMERNOFG`), Cancel, Informational (`FLASHW_TRAY` 3 lần) chạy không lỗi. 200 lần đặt overlay: GDI **46 -> 46**, USER 18 -> 18, handle 516 -> 516 (không rò). Spike chỉ vẽ đĩa đỏ, chưa vẽ chữ số (giữ `badge::icon_rgba` của Tauri khi làm WP-05.7) | Mặt API + rò handle ĐẠT. **Nhìn badge / nháy đúng: chờ QA tay** (mục 4) |
| 7 | Single instance + link | Cổng loopback 47481 làm khoá: exe lần 2 có `orrery-s4://focus?pane=x` forward tới instance 1 rồi thoát code 0, instance 1 nhận sau **109 ms**. Đúng PID instance đầu | ĐẠT phần cùng kênh. **Khác kênh / Tauri 4.1 chạy cùng lúc: không đo** (luật chung cấm đụng Orrery.exe của chủ nhân), thuộc SPEC-10 mục 3.2 + `core-instance` |
| 8 | Sleep 2 phút rồi wake | Chế độ `s8` ghi heartbeat 1 s (khoảng cách, GDI, USER, còn cửa sổ tray hay không) | **Chờ QA tay** (mục 5), không tự suspend máy chủ nhân |
| 9 | Toast có ô nhập + Send | XML có `<input id='reply'>` + nút Send `activationType='foreground'` `hint-inputId='reply'`, tổng 3 nút, `Show` OK. App chạy: handler `Activated` đã code đọc `UserInput["reply"]`, log chỉ ghi độ dài + cờ "bằng 'ok'", không ghi chữ | Chưa kiểm click thật: **chờ QA tay** (mục 6). App đã thoát cần COM activator (`INotificationActivationCallback`, CLSID + shortcut), **spike chưa dựng**, để WP toast của 05.x / 10.5 |

## Phát hiện cho spec

- Spec 4.2 nghi "max 5 nút": `Show` nhận 6 nút không lỗi. Việc UI cắt bớt hay không cần mắt người (QA tay 2); toast reply chỉ có 3 nút nên an toàn.
- Link từ ShellExecute thêm `/` sau host (`menu/?pane=...`): parser deep link phải chịu cả `menu?` và `menu/?`.
- Menu Win32: mục disabled (header) bị phím Down bỏ qua, nên E2E chọn mục theo id qua `MenuEvent` thay vì đếm phím.
- Khoá GDI 42 -> 51 một lần khi popup menu mở lần đầu (cache của Windows), không tăng theo số lần dựng lại.
- `cargo tree -d`: `windows` chỉ 1 bản (0.62.2), trùng chỉ ở `windows-sys` 0.61.2 / 0.101.0 và `windows-link`: không xung đột type (R10 nhẹ).
- Giả lập tray bằng `PostMessage(WM_USER+... 6002, WM_RBUTTONUP)` vào cửa sổ `tray_icon_app` của chính process, không SendInput nên không cướp focus: dùng được cho E2E bridge `tray.*` của WP-09.4.

## Tái dùng cho WP-05.6 / 05.7 / 10.5

Pure code đã có test trong spike, chuyển thẳng sang `host-core` / `apps/win`:
- `tray_state.rs`: bản sao `host-core/src/tray_state.rs` (Gate, Look, size_for, tooltip). Khi làm WP-05.6 thì dep `host-core`, không giữ bản sao.
- `tray_model.rs`: `MenuItemModel` + `menu_items` (header, 8 dòng, 60 ký tự, cố định, check login) là bản đầu của `TrayModel` mục 4.1.
- `toast_xml.rs`: `xml`, `tag_of`, `esc` khớp byte với `apps/shell/src/toast.rs`, thêm nhánh reply (`input` + `Send`) và `action_count`.
- `win/`: `toast` (worker COM MTA, `Activated`, History, health), `aumid` (khoá `AppUserModelId`, protocol), `badge` (overlay + flash), `handles` (`GetGuiResources`).
- `core-toast` chỉ chứa script / text collector, không có XML toast; XML toast hôm nay nằm trong `apps/shell/src/toast.rs` (Tauri), nên spike sao chép phần thuần, WP-01.10 dời vào `host-core`.

## QA tay (chủ nhân chạy, tắt DND nếu muốn thấy banner)

Mỗi lệnh dưới đây chạy trong `spikes/native/s4-tray-win`; bản build: `cargo build -j 4` với `CARGO_TARGET_DIR=F:\work\.cargo-target\orrery-gpui`. Log ở `out\s4.log`. Nội dung toast: "Orrery spike S4 test".

1. DPI: `scripts\run-app.ps1 -Mode s2 -Hold 5`, trong lúc chạy đổi scale màn hình 100% -> 125% -> 150% rồi nhìn icon tray có nét, đúng cỡ không.
2. Toast 6 nút: `scripts\run-app.ps1 -Mode s3 -Hold 120`, mở Action Center, đếm nút của toast "s3-six-actions" (kỳ vọng Choice 1, 2, 3, Open, Snooze, Dismiss); bấm "Choice 2", đọc `LINK_RX` trong log. Lặp lại sau khi chạy `s4`: `scripts\run-app.ps1 -Mode s4 -Hold 5`, đợi process thoát, bấm nút trong toast: app mở lại và log có `LINK_COLD_HANDLED`.
3. AUMID: `scripts\run-scenarios.ps1 -Only s5`, nhìn tên app ở đầu 2 toast trong Action Center: toast "s5-aumid-missing" (khoá bị xoá) và "s5-aumid-present" (có `DisplayName` "Orrery S4 spike").
4. Badge / flash: `scripts\run-app.ps1 -Mode s6 -Hold 5`, nhìn nút taskbar của cửa sổ "Orrery S4 spike" (đĩa đỏ 0 -> 1 -> 9 -> 9+ -> gỡ; nháy cam khi không focus, dừng khi click vào cửa sổ).
5. Sleep: `scripts\run-app.ps1 -Mode s8 -Hold 400`, cho máy sleep 2 phút, wake. Kỳ vọng log `HEARTBEAT` còn chạy, `gap_ms` lớn đúng bằng thời gian sleep, `tray_window=True`, GDI / USER không đổi, tray còn trong khay và click phải còn mở menu.
6. Reply: `scripts\run-app.ps1 -Mode s9 -Hold 120`, mở Action Center, gõ "ok" vào ô nhập, bấm Send, đọc `TOAST_ACTIVATED args=send:pane-d reply=len=2 equals_expected=True`. Rồi lần 2 sau khi app thoát (xem rủi ro COM activator bên trên).

Dọn máy sau QA: `scripts\run-scenarios.ps1 -Only cleanup` (xoá khoá AUMID + protocol `orrery-s4`, xoá toast của spike trong Action Center). Mọi khoá chỉ nằm trong `HKCU\Software\Classes\AppUserModelId\dev.ccm.monitor.s4spike` và `HKCU\Software\Classes\orrery-s4`.

## Lệnh đo và tự kiểm

- Test: `cargo test --locked -j 4` -> 35 pass, 0 fail (toast XML, tray model, gate, icons, link, badge).
- Tự động: `scripts\run-scenarios.ps1 -Only s1,s2,s3,s4,s5,s6,s7` (log đầy đủ `results\s4.log`, CSV handle `results\handles.csv`, tóm tắt `results\results.txt`).
- Toast đã gửi tới máy chủ nhân: khoảng 15 lần `Show` gồm các lần dò (tag lặp thay thế nhau, tối đa 7 toast cùng lúc), tất cả "Orrery spike S4 test", vào Action Center do DND, đã xoá bằng `cleanup`.
