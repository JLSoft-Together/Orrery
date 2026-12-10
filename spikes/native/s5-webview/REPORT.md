# REPORT S5 webview

Phần mac: WKWebView trong SwiftUI macOS 15, M5, 1 màn Retina. Lệnh đo: `spikes/native/s5-webview/mac/build/Build/Products/Debug/S5Mac.app/Contents/MacOS/S5Mac --out out/final --hide-seconds 300 --profile-src <store> --profile-uuid <uuid>` (CSV: `mac/out/final/s5-mac.csv`, `s5-mac-verdict.csv`). Số dưới đây lấy từ các lần chạy lẻ từng kịch bản (Debug). S5.10 và lần chạy đầy đủ còn chạy nền, xem `mac/out/final.log`.

Phần Windows: xem mục "Phần Windows" cuối file (WP-07.0@win).

| Kịch bản | Mac | Số đo |
|---|---|---|
| S5.1 resize + splitter 10 s | đạt | frame p50 16.67 ms, max 16.9 ms, 0 frame > 25 ms; lệch rect max 0.25 pt, settled 0.09 pt; CPU app 12-16%, WebContent 8.7% một nhân. Flash trắng/đen không đo bằng ảnh (thiếu quyền Screen Recording) |
| S5.2 ẩn/hiện 100 lần | đạt | native show tới rAF đầu rồi tới native p50 0.35-1.0 ms, p95 0.5 ms; rAF phía trang sau show 0-8 ms; visibilityState hidden/visible đúng. Chưa đo pixel đầu tiên |
| S5.3 cách (a) | đạt | snapshot cửa sổ 1200x900 pt p50 12.8 ms; 1920x1080 pt (3840x2160 px) p50 23.0 ms max 23.3 ms; trạng thái trang (scrollY, input) khôi phục 20/20. "Thủng" qua overlay chưa kiểm bằng ảnh |
| S5.4 overlay SwiftUI trên WKWebView | đạt | hitTest tại tâm và góc overlay không vào web; page nhận 0 click, 0 wheel; control không overlay nhận click và wheel; overlay_taps đúng. Dùng được cách (c)-mac, không cần (a) |
| S5.5 | n/a mac | chỉ Windows |
| S5.6 focus | đạt (tổng hợp) | 50 lần chuyển: sai 0, mất ký tự web 0/25, native 0/25. Tab từ ô native không vào web qua selectNextKeyView (cần xử lý riêng ở P3). IME Telex: chưa đo, QA tay |
| S5.7 phím tắt | đạt | local monitor bắt Cmd+K, Ctrl+Tab, Cmd+= trên App và Guest (2/2 mỗi phím), trang không nhận keydown |
| S5.8 bridge | đạt về event, p50 xem ghi chú | JS `performance.now()` làm tròn 1 ms nên đo bằng khoảng cách 2 lần nhận ở native; 2000 ev/s gom 60/s: mất 0, sai thứ tự 0; naive 1 evaluateJavaScript/event: mất 0, CPU app 8%; 200 ev/s: CPU app 3.4% + web 0.4% (< 10%). Số invoke p50/p99: lấy từ CSV lần chạy đầy đủ |
| S5.9 DPI | chưa đo | máy 1 màn; dpr trang 2 = backing scale 2 |
| S5.10 RAM | chờ lần chạy đầy đủ | log `mac/out/final.log` |
| S5.11 crash | đạt | kill -9 WebContent: event DidTerminate 0.5 ms, lớp lỗi 0.05 ms sau event, tải lại (loadHTMLString) 44 ms; app không crash. `reload()` sau crash không đủ với trang loadHTMLString |
| S5.12 profile | đạt | copy store shell-webview 4.1.x thật vào bundle id của spike: `ccm.theme = galaxy`, 19 key. Origin trong profile thật là 127.0.0.1:4399, không phải 4317. Store gắn với đường dẫn `~/Library/WebKit/<bundle id>/WebsiteDataStore/<uuid>`: app mới đổi bundle id phải copy store + giữ UUID |
| S5.13 một instance nhiều vùng | đạt cấu trúc, pixel chưa đo | mask CAShapeLayer + hitTest nil ngoài vùng: 6/6 điểm gap tới native, 4/4 vùng web; đổi vùng p99 0.11-0.26 ms, max 0.37 ms (<= 1 frame); kéo splitter frame max 16.8 ms; CPU app 0.5%; 100 lần đổi tab mask nhất quán 100/100. Orientation mask chưa kiểm bằng ảnh: chạy lại `--only 13` với quyền Screen Recording |
| S5.14 cờ native badge | đạt cơ chế | WKUserScript atDocumentStart: cờ bật 0 nguồn badge, tắt 1 nguồn; kiểm với App.vue thật ở WP-07.5 |

Ghi chú đo: process con WebKit nhận diện bằng responsibility pid + bỏ baseline lúc khởi động. Chạy trong terminal của Orrery thì responsible = Orrery, vẫn đúng nhờ baseline. Màn tắt (displaysleep) làm WebKit báo hidden, chạy với `caffeinate -d`.

## Phần Windows (WP-07.0@win)

GPUI (cặp pin gpui-kit 0.13.0 + gpui-pre 0.3.16) + wry 0.58.2 `build_as_child` vào HWND GPUI, WebView2 Evergreen. Máy: 1 màn 3440x1440, 60 Hz, DPI 96 (100%). Build profile `measure` (opt-level 2, không Debug). Lệnh: `F:\work\.cargo-target\orrery-gpui\measure\s5win.exe --out out/final --hide-seconds 60` (ghi `s5-win.csv`, `s5-win-verdict.csv` khi chạy hết; `out/` bị .gitignore). Số trong bảng lấy từ các lần chạy lẻ cùng bản build (S5.1-S5.2, S5.3+S5.5, S5.6/7/14, S5.8-S5.13); lần chạy tất cả một mạch bị treo ở S5.10 (bước ẩn 60 s, chưa rõ nguyên nhân) nên chưa có CSV tổng, log thô `win/out/final/s5-win-run.log`. S5.10 chạy 60 s thay vì 300 s. Bản đo CPU lúc máy còn agent khác build, nên CPU là cận trên. `cargo test --locked -j 4` trong `win/`: 36 test xanh.

| Kịch bản | Windows | Số đo |
|---|---|---|
| S5.1 resize + splitter 10 s | không đạt (CPU) | lệch rect max 0 px, settled 0 px; flash trắng/đen 0/231 mẫu pixel ở mép (nền mặc định WebView2 và nền theo theme); 545 frame, gap p50 16.8 ms, p95 29.2 ms, max 96.1 ms, 48 frame > 25 ms; CPU host 33.4% + WebView2 59.7% (1 nhân), cao hơn mac 12-16%; có chạy cạnh build của agent khác |
| S5.2 ẩn/hiện 100 lần | đạt về trạng thái, p95 23.9 ms | A `SetIsVisible`: show tới pixel đầu p50 16.9 ms, p95 23.9 ms (màn 60 Hz, 1 frame = 16.7 ms), rAF đầu p50 17.4 ms, nháy 0/100, visibilitychange 100 hidden + 100 visible, state giữ. B bounds ngoài màn: nháy 100/100, loại. C `ShowWindow` HWND cha: p50 15.8 ms, p95 24.5 ms, nháy 0, nhưng không phát visibilitychange. Ngưỡng 16 ms chạm 1 frame, p95 vượt 1 frame |
| S5.3 cách (a) | KHÔNG ĐẠT | webview HWND con luôn che overlay GPUI (pixel tâm = màu webview). (a1) CapturePreview PNG 1920x1080: p50 95 ms, "4K" p50 173 ms; chuỗi bắt đầu chụp tới ẩn webview p50 141 ms max 158 ms, 0 thủng, pixel overlay đúng 10/10, state khôi phục. (a2) PrintWindow + BMP: chụp 33-42 ms nhưng ảnh không lên trong 1.5 s, thủng 10/10 (chưa rõ nguyên nhân). Lựa chọn của chủ nhân ở mục dưới |
| S5.4 overlay trên WKWebView | n/a Windows | chỉ mac |
| S5.5 palette popup | cách (c) đạt, cách (a) chậm | (c) popup HWND tạo sẵn + ẩn bằng ShowWindow: Ctrl+K tới pixel p50 43 ms, p95 49 ms, nháy 0; popup tạo mới mỗi lần p50 108 ms, p95 128 ms; focus đúng, gõ 'ab' vào popup, Esc trả foreground 13.5 ms; rAF trang 59.5/s khi popup mở. (a) CapturePreview 241 ms, PrintWindow 99 ms |
| S5.6 focus | đạt một phần, IME chờ QA tay | 50 lần click qua lại: gõ sai chỗ 24/50 khi không làm gì thêm, 0/50 khi gọi focus_parent lúc click pane native; mất ký tự 0. Tab từ ô native vào trang và Tab ra khỏi trang (MoveFocusRequested) chưa chứng minh được trong harness (sự kiện không tới), cần xử lý riêng P3. IME Telex: chờ QA tay, `s5win --manual ime` |
| S5.7 phím tắt | đạt kèm điều kiện | focus trong trang: Ctrl+K, Ctrl+Tab, Ctrl+= đều tới action native 3/3 (App và Guest) nhưng trang cũng nhận keydown 3/3 (không chặn được qua AcceleratorKeyPressed của wry, trang phải bỏ qua phím); focus trong ô native: 3/3 |
| S5.8 bridge | round trip đạt, CPU 200 ev/s không đạt | invoke nối tiếp 10 000: p50 0.1 ms, p95 0.3 ms, p99 0.6 ms, max 4.3 ms; 2000 ev/s gom 60/s: mất 0, sai thứ tự 0, CPU host 3.3% + WebView2 18.4%; 1 evaluate/event: mất 0, host 9.7% + WebView2 39.8%; 200 ev/s: host 3.0% + WebView2 17.8% (vượt 10%, phần lớn do canvas animation của trang đo) |
| S5.9 DPI | chờ QA tay | máy 1 màn 100%: dpr trang 1 = scale 1.0. Cần 2 màn (100% và 150%) hoặc đổi scale khi chạy: `s5win --manual dpi` |
| S5.10 RAM | không đạt ngưỡng 1 App | 1 webview App +168 MB (6 process); +1 Guest +196 MB; +3 Guest +244 MB; ẩn 60 s +223 MB (CPU 1.9% một nhân); `MemoryUsageLevel::Low` +223 MB (không giảm); destroy trả 99.9%, 0 process sót |
| S5.11 crash | đạt một phần | kill renderer: `ProcessFailed` (RENDER_PROCESS_EXITED) tới native 8.8 ms; `reload()` trang sẵn sàng 88 ms, rAF chạy lại, app không crash. Lớp lỗi native chưa thấy bằng pixel (-1), chưa đạt |
| S5.12 profile | không đạt | copy profile 4.1.x (`%LOCALAPPDATA%\ccm\shell-webview\EBWebView`, chỉ Local Storage + Local State, 8 file); origin trong profile là `http://127.0.0.1:4317` (mac ghi 4399, spec ghi 4317); đọc `ccm.theme` ra null: có thể do copy LevelDB đang bị khoá hoặc đọc sai thư mục data, chưa kết luận được |
| S5.13 một instance nhiều vùng | đạt | `SetBounds` + `SetWindowRgn`: 6/6 điểm khe tới native, 4/4 vùng web tới webview; đổi vùng p50 0.95 ms, p99 2.2 ms, max 3.7 ms (1 frame = 16.7 ms); 100/100 lần đổi tab nhất quán |
| S5.14 cờ native badge | đạt cơ chế | `with_initialization_script` chạy trước script trang: cờ bật 0 nguồn badge, tắt 1 nguồn; kiểm với App.vue thật ở WP-07.5 |

### S5.3 không đạt: 2 phương án cho chủ nhân (theo dòng 586, con không tự quyết)

Overlay GPUI không đè được lên webview vì webview là HWND con. Cách (a) chụp ảnh rồi ẩn webview mất 141-158 ms (ngưỡng 150 ms), thủng 0, nhưng 4K và máy yếu sẽ vượt. Hai đường:
1. Visual hosting (SPEC-07 mục 2.1): webview vào DirectComposition visual dưới GPUI, overlay GPUI đè thật, không cần chụp ảnh. Công sức lớn, đi qua `CreateCoreWebView2CompositionController`, wry 0.58 chưa có sẵn.
2. (b) cho mọi overlay: overlay mở thành cửa sổ popup HWND riêng (đã đo ở S5.5: 43 ms p95 49 ms nếu tạo sẵn), không chụp ảnh. Đổi: overlay ngoài cửa sổ chính, nhiều hành vi focus/z-order phải tự xử lý.

### Ghi chú Windows

- `cargo tree -d`: chỉ 1 crate `windows` 0.62.2 dùng chung cho GPUI, wry, webview2-com (SPEC-05 9.4 không xung đột). Chưa kiểm tray-icon.
- SPEC sai: S5.12 ghi origin 4317; mac thấy 4399, Windows thấy 4317 trong profile thật.
- Mô hình đo: pixel bằng BitBlt màn hình, CPU bằng GetProcessTimes, RAM bằng PrivateUsage, input bằng SendInput (kiểm foreground trước, 0 lần bị từ chối).

### Hướng dẫn QA tay (chờ QA tay)

- IME Telex (S5.6): bật Telex, `s5win.exe --manual ime`, gõ `Vieejt` vào ô native rồi vào ô trong trang; ghi `s5-win-ime.csv`; đạt khi cả hai ra `Việt`, không mất ký tự khi click qua lại.
- DPI 2 màn (S5.9): `s5win.exe --manual dpi`, kéo cửa sổ giữa màn 100% và 150%; ghi `s5-win-dpi.csv` (dpr trang, bounds webview, lệch pixel); đạt khi lệch <= 1 px và dpr đổi theo.
- Kéo cửa sổ thật (S5.1): `s5win.exe --manual drag`, kéo tay 10 s; ghi `s5-win-drag.csv` (gap frame, flash).
