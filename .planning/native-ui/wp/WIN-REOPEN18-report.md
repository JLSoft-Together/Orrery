# WIN-REOPEN18 báo cáo: DONE (còn vài mục CHƯA KIỂM)

Ngày 2026-12-18. Bản native có lỗi cùng loại với bug chủ nhân báo. Đã tái hiện trên bản gốc, sửa, bấm lại.

## Từng chỗ nghi

| # | Kết luận | Bằng chứng |
|---|---|---|
| 1 pump tray dừng vĩnh viễn | ĐÚNG | `AsyncApp::with_window` trả `None` khi app đang được mượn, pump gặp là `break`. Test đỏ trước: sự kiện gửi lúc app bận bị mất (`window_reopen.rs`). Chưa thấy khi bấm thật (burst 3000 lần, bản gốc vẫn sống) |
| 2 cửa sổ chính mất mà process còn | ĐÚNG theo code, KHÔNG tái hiện được | GPUI `on_window_should_close` dùng `unwrap_or(true)`: X tới lúc app đang được mượn thì đóng hẳn; `QuitMode::Explicit` nên process ở lại |
| 3 thoát rồi mở lại ngay | ĐÚNG triệu chứng, SAI cơ chế | Khoá instance vốn nhả sau khi core dừng (thứ tự đăng ký `on_app_quit`). Lỗi thật: bản đang thoát vẫn trả lời "Show", bản mới tưởng xong nên tự thoát, không còn cửa sổ nào. Bản gốc 1/9 lần (mở cách 0 ms) |
| 4 mở lần hai lúc đang khởi động | ĐÚNG | Bản gốc 2/2 lần báo "đang chạy nhưng không trả lời", vì ctl chỉ publish sau khi core sẵn sàng |
| 5 reveal | ĐÚNG một phần | Ngoài màn hình: bản gốc hiện ở 30000,30000. Ẩn + minimize, ẩn + maximize: bản gốc đã đúng |
| 6 TaskbarCreated | ĐÚNG | Cửa sổ tray là `HWND_MESSAGE`, không nhận broadcast. Đường thêm lại icon thì chạy khi message tới |

Đường khác tìm thêm: `STATE.borrow()` trong lúc `Shell_NotifyIconW` đang chạy có thể panic; `ShowWindow` lúc app đang được mượn có thể panic nếu cửa sổ đổi màn hình (`on_display_changed` mượn lại app). Cả hai suy từ code, chưa tái hiện.

## Đã đổi

- `core-instance`: `turnover.rs` (mới: `begin_close`, `closed_within`, file `instance.closed`), `flow.rs` (chờ bản kia khởi động / thoát xong, max 20 giây, thoát xong thì tiếp quản), `peer.rs` + `sys_win.rs` (`AllowSetForegroundWindow`), `ctl.rs`, `proto.rs` (trả lời `closing`). Bỏ `Peer::hello_retry` (không còn ai gọi).
- `window/deliver.rs` (mới): giao việc cho cửa sổ, app bận thì thử lại, chỉ dừng khi cửa sổ đã đóng. Dùng ở `os_hub.rs`, `host_pump.rs`, `frame.rs`.
- `window/close.rs`, `frame.rs`, `os/win/tray.rs`: `WM_CLOSE` của cửa sổ chính bị chặn trước GPUI và đưa vào hàng đợi; cửa sổ chính vẫn mất thì app thoát gọn.
- `window/visibility.rs`: hiện cửa sổ ngoài lúc app đang được mượn, kéo về màn chính nếu nằm ngoài, rồi mới activate.
- `os/win/tray.rs`: cửa sổ tray top-level ẩn, bỏ qua `WM_CLOSE`, thêm lại icon khi sửa icon thất bại.
- `boot/single.rs` (+ `single/plain.rs` tách ra), `fatal.rs`, `mod.rs`, `core_boot.rs`, `main_win.rs`: publish ngay khi có cửa sổ; lúc thoát ẩn cửa sổ trước; cổng bận thì chờ max 10 giây nếu có bản vừa thoát trong 15 giây, còn lại 0,5 giây.

Đổi hành vi: bấm Thoát thì cửa sổ ẩn ngay, core dọn phía sau. `core-instance` dùng chung với mac: mac cũng chờ max 20 giây và có file `instance.closed`.

## Bấm thật (debug, thư mục / cổng 45871 / keyring riêng)

- 5 vòng x 3 cách (tray trái, menu Mở, mở exe lần hai): 15/15 hiện lại, cùng hwnd, 14 tới 31 ms.
- Pane terminal 3 vòng, thêm compact 3 vòng, Settings 5 vòng, sau khi Hủy hộp thoát 1 vòng: 36/36.
- Thoát rồi mở lại ngay: 9/9 trước khi máy khởi động lại, 3/3 sau đó. Mở lúc đang khởi động: 1/1, 54 ms.
- Ẩn + minimize, ẩn + maximize, ngoài màn hình: hiện đúng. Kill process rồi mở lại: được. App lạ giữ cổng: báo lỗi như cũ sau 612 ms.
- Xoá icon rồi gửi `TaskbarCreated` vào riêng cửa sổ thử: icon có lại. `WM_CLOSE` vào cửa sổ tray: vẫn sống.
- Foreground: mở exe lần hai 2/2 lên trước; tray 1/2 (lần trượt là lần đầu, bản gốc cũng vậy; bấm tray giả bằng `PostMessage` không có quyền foreground như click thật).
- PID, hwnd từng bước nằm trong output phiên, không lưu file. Script: `.jin/reopen18/`.

## Test

- apps/win: 13 file test 72/72 (gồm `arch`), lib `boot os window os_hub` 88/88, lib `boot` với `e2e` 17/17.
- core-instance 32/32 (3 test mới đỏ trước). host-core `instance` 10/10.
- clippy `--all-targets -D warnings`: apps/win (mặc định = `host`) và core-instance sạch.
- Không sạch, ở dòng gói này không đụng: `--features e2e` 2 lỗi trong `src/e2e/capture.rs:33,44`; `--no-default-features` 2 lỗi (import `SourceKind` thừa, `clone` trên `Option<()>`).

## CHƯA KIỂM

- Explorer khởi động lại thật; rút màn hình phụ thật; click tray bằng chuột thật.
- Core dọn đủ 5 giây khi thoát (bấm thật lâu nhất khoảng 4 giây, trường hợp đó không kèm mở lại); chờ lúc thoát mới kiểm bằng test 2 giây.
- Bản release, cùng Tauri 4.x đang chạy; mac.

## Dọn

Đã xoá `D:\work\_reopen18`, khoá `AppUserModelId\dev.ccm.orrery.shell.dev` do bản thử tạo; không còn process thử. App Orrery thật (PID 16000) không bị đụng.

## Đề xuất

Index `win.md`: "Giao việc cho cửa sổ từ task nền: `window/deliver.rs::Door`; không `break` khi `update_in` lỗi". `host-core-identity.md`: "Mở lần hai lúc khởi động / thoát: `core-instance/src/{flow,turnover}.rs`".

Commit: `fix(win,core-instance): always reopen the window from the tray or a second launch, and take over from a copy that is still quitting`
