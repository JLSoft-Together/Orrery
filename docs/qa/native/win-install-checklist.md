# G3: cài bản native Windows đè Orrery 4.1.x (checklist cho chủ nhân)

Bộ cài: `apps/win/release/Orrery_Setup_<version>.exe` (dựng bằng `node scripts/dist-native.mjs --win --stable`). Không ký Authenticode: SmartScreen hiện "Windows protected your PC", bấm More info, Run anyway.

Bộ cài tự làm (gói G2-INSTALLER):

- Nhận bản Tauri qua khoá `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Orrery` (hoặc `dev.ccm.monitor`): `DisplayVersion` major dưới 5, `UninstallString` = `<InstallLocation>\uninstall.exe` và file có thật.
- Đóng app đang chạy từ thư mục cài (`Orrery.exe`, `orrery-core.exe`, `orrery-bridge.exe`, chỉ process có đường dẫn trong thư mục đó). Cài có giao diện: hỏi trước, Cancel là dừng, chưa đổi gì. `/S`: đóng luôn.
- Chạy `uninstall.exe /S /UPDATE _?=<thư mục>` của Tauri, chờ max 60 giây (quá thì dừng uninstaller, vẫn cài đè). `/UPDATE` giữ shortcut và giá trị `Run\Orrery`; không có cờ xoá dữ liệu nên `%LOCALAPPDATA%\ccm`, keyring `Orrery`, `%LOCALAPPDATA%\dev.ccm.monitor` còn nguyên.
- Cài native cùng thư mục `%LOCALAPPDATA%\Orrery`, cùng khoá uninstall `Orrery`, cùng shortcut `Start Menu\Programs\Orrery.lnk`. Ghi `agent-monitor://` (HKCU Classes) trỏ `Orrery.exe` native (chỉ bản stable). Autostart đang bật thì ghi lại thành `"<thư mục>\Orrery.exe" --hidden`.
- Trang "Already Installed / Uninstall before installing" không hiện khi gặp bản Tauri (đã xử lý ở trên).
- Gỡ native: không có ô xoá dữ liệu, dữ liệu giữ nguyên.

## 0. Trước khi cài

- [ ] Thoát hẳn Orrery 4.1.x: tray, Quit. Task Manager không còn `Orrery.exe`, `orrery-core.exe`.
- [ ] Backup dữ liệu (thoát app trước), ví dụ:
  `robocopy "%LOCALAPPDATA%\ccm" "D:\backup\ccm-2026-12-18" /E /XD shell-webview layoutlib /XF index.bin`
  Ghi số file robocopy báo: ____
- [ ] Ghi trạng thái trước (để so sau cài), PowerShell:
  ```
  Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Orrery' | Select DisplayVersion, UninstallString, InstallLocation
  (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run').Orrery
  (Get-ItemProperty 'HKCU:\Software\Classes\agent-monitor\shell\open\command').'(default)'
  Get-ChildItem "$env:LOCALAPPDATA\Orrery" -Name
  ```
- [ ] (Nên) Chạy thử trong Windows Sandbox trước: mục 9.
- [ ] Đọc thêm phần "Chủ nhân làm trước lần chạy release đầu" của `.planning/native-ui/wp/WIN-FIRSTRUN19-report.md` (kiểm đọc LevelDB trên bản chép, gỡ ghép điện thoại "chỉ xem" nếu định quay về 4.1).

## 1. Cài đè (có giao diện)

- [ ] Chạy `Orrery_Setup_<version>.exe`. Không hiện trang "Already Installed".
- [ ] Nếu 4.1.x còn chạy: hộp "Orrery is running from ... Click OK to close it" hiện; bấm Cancel thì cài dừng, app cũ vẫn nguyên; chạy lại, bấm OK thì app cũ tắt.
- [ ] Trang tiến độ (Show details) có dòng `Removing Orrery 4.1.0 (Tauri) from ...` và `Orrery 4.1.0 (Tauri): removed`. Nếu là `failed <mã>` hoặc `failed timeout`: chụp lại, cài vẫn chạy tiếp (đè file).
- [ ] Sau cài, chạy lại khối lệnh ở mục 0:
  - [ ] `DisplayVersion` = bản native (5.x), `UninstallString` = `"...\AppData\Local\Orrery\uninstall.exe"`.
  - [ ] Thư mục cài có `Orrery.exe`, `orrery-core.exe`, `orrery-bridge.exe`, `uninstall.exe`, `apk\`, `layout-daemon\`; thư mục `web\` không còn file.
  - [ ] `Run\Orrery` (nếu trước có) = `"C:\Users\<bạn>\AppData\Local\Orrery\Orrery.exe" --hidden`.
  - [ ] `agent-monitor` = `"...\Orrery\Orrery.exe" "%1"` (trước là `C:\Program Files\Orrery\Orrery.exe`, đồ cũ bản Electron).
  - [ ] Start menu chỉ có 1 `Orrery` (không có thư mục `Programs\Orrery\`).
  - [ ] Apps & features: 1 dòng Orrery, version 5.x.
- [ ] `%LOCALAPPDATA%\ccm` còn đủ file như trước (so số file với backup).

## 2. Lần mở đầu

- [ ] Mở từ Start menu. Có cửa sổ, không báo "đang chạy nhưng không trả lời".
- [ ] Có `ccm\native-first.json`, `ccm\backups\native-first-<ts>\`, `ccm\backups\prefs-import-<ts>.json`; `prefs.json` có `"imported"`.
- [ ] Theme, layout, ghim, phím từ bản 4.1 hiện đúng (prefs đã nhập).
- [ ] Telegram, GitHub hiện là đã đăng nhập (keychain mở được token cũ).

## 3. Tray

- [ ] Icon tray hiện; bấm trái hiện cửa sổ; menu Mở hiện cửa sổ.
- [ ] Đóng cửa sổ (X): app còn ở tray.
- [ ] Quit từ tray: Task Manager không còn `Orrery.exe` / `orrery-core.exe` sau max 5 giây.
- [ ] Mở lại ngay sau Quit: cửa sổ hiện.

## 4. Deep link

- [ ] App đang chạy: Win+R `agent-monitor://focus` hiện cửa sổ.
- [ ] App đã Quit: Win+R `agent-monitor://focus` mở app.
- [ ] Link từ toast / Telegram (nếu có) mở đúng pane.

## 5. Dữ liệu cũ và hook

- [ ] Lịch sử session, notes, aliases, favorites, layouts có đủ.
- [ ] Điện thoại đã ghép còn kết nối (role đúng).
- [ ] Run configs, templates còn.
- [ ] Mở 1 session Claude Code mới: Orrery nhận event (hook qua `orrery-bridge`), statusline chạy.
- [ ] Gõ tiếng Việt Telex trong terminal pane (TSF) đúng dấu.
- [ ] Toast khi agent chờ; trả lời từ toast vào đúng pane.

## 6. Tự khởi động

- [ ] Settings bật Open at login (nếu chưa). Đăng xuất / đăng nhập Windows: app chạy ẩn ở tray, không mở cửa sổ.

## 7. Gỡ và cài lại

- [ ] Settings > Apps > Orrery > Uninstall. Hộp xác nhận không có ô "Delete the application data".
- [ ] Sau gỡ: khoá uninstall `Orrery` mất, `Orrery.exe` mất, shortcut Start menu mất, `Run\Orrery` mất, `agent-monitor` mất.
- [ ] `%LOCALAPPDATA%\ccm` còn nguyên (so số file).
- [ ] Cài lại bằng cùng bộ cài: dữ liệu đọc lại được (mục 5), autostart theo cài đặt app.

## 8. Update

Chưa kiểm được tới khi có khoá updater stable (xem báo cáo G2 mục "Cần chủ nhân cung cấp"). Khi có bản 5.0.1 đã ký trên `feed-stable`:

- [ ] App báo có bản mới, tải, kiểm chữ ký + sha256.
- [ ] App thoát, chạy `Orrery_Setup_5.0.1.exe /S --updated --force-run`, mở lại chính nó.
- [ ] Shortcut Desktop đã xoá không bị tạo lại; autostart giữ nguyên; dữ liệu giữ nguyên.

## 9. Thử trước trong Windows Sandbox (tuỳ chọn)

Máy này chưa bật Windows Sandbox (`C:\Windows\System32\WindowsSandbox.exe` không có). Bật: Windows Features, Windows Sandbox, khởi động lại.

1. Dựng bộ cài native (mục đầu trang).
2. PowerShell ở gốc repo: `pwsh -File docs/qa/native/sandbox/prepare.ps1 -Download` (tải `Orrery-Setup-4.1.1.exe` bằng `gh`) hoặc `-Tauri <đường dẫn Orrery-Setup-4.1.x.exe>`. Script chép bộ cài vào `C:\OrreryInstallTest`.
3. Mở `C:\OrreryInstallTest\orrery-install.wsb`: tự cài Tauri, mở app, cài native `/S`, kiểm, gỡ, cài lại. Kết quả: `C:\OrreryInstallTest\results\silent-*.txt` (dòng cuối `DONE: 0 fail(s)`).
4. Muốn tự bấm bộ cài: mở `orrery-install-gui.wsb`, làm theo dòng hướng dẫn trong cửa sổ PowerShell, xong chạy `in-sandbox.ps1 -Mode check`.

Sandbox không có dữ liệu thật: chỉ kiểm phần cài / gỡ, không kiểm mục 2 tới 6.

## 10. Quay về 4.1 khi cần

1. Quit Orrery native.
2. Cài lại `Orrery-Setup-4.1.1.exe` (Tauri): nó thấy bản 5.x cài sẵn, chọn "Uninstall before installing". Dữ liệu `ccm` không bị xoá.
3. Nếu dữ liệu lỗi: Quit, chép backup ở mục 0 đè lại `%LOCALAPPDATA%\ccm`.
