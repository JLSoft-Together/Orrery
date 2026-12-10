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

GPUI (cặp pin gpui-kit 0.13.0 + gpui-pre 0.3.16) + wry 0.58.2 `build_as_child` vào HWND GPUI, WebView2 Evergreen. Máy: 1 màn 3440x1440, 60 Hz, DPI 96 (100%). Build profile `measure` (opt-level 2, không Debug). Lệnh: `F:work.cargo-targetorrery-gpuimeasures5win.exe --out out/final --hide-seconds 60`; chạy MỘT MẠCH hết 14 kịch bản (~15 phút), CSV tổng commit ở `win/results/s5-win.csv`, `s5-win-verdict.csv`, log `s5-win-run.log`. S5.10 chạy 60 s thay vì 300 s. CPU (S5.1, S5.8) đo khi máy tải (agent khác build, tải cả máy 71%), chưa đo lại lúc rảnh. `cargo test --locked -j 4` trong `win/`: 39 test xanh.

| Kịch bản | Windows | Số đo |
|---|---|---|
| S5.1 resize + splitter 10 s | đạt (đo lại 10/12, xem "Tối ưu 10/12") | lệch rect max 0 px, settled 0 px; flash 0/237 mẫu pixel ở mép (nền mặc định và nền theo theme); 613 frame, gap p50 16.3 ms, p95 18.8 ms, max 47.4 ms, 8 frame > 25 ms; CPU host 26.8% + WebView2 55.4% (1 nhân); webview ẩn thì host 31.0% (vòng điều khiển + GPUI, nên chi phí do webview chủ yếu ở process WebView2). Tải cả máy lúc đo 71% (agent khác chạy nền), chưa đo lại lúc rảnh |
| S5.2 ẩn/hiện 100 lần | không đạt ngưỡng 1 frame | A `SetIsVisible`: show tới pixel đầu p95 29.5 ms (màn 60 Hz, 1 frame = 16.7 ms), nháy 0/100, state giữ, visibilitychange đủ. B bounds ngoài màn: p95 51.8 ms, loại. C `ShowWindow` HWND cha: p95 23.6 ms, nháy 0, không phát visibilitychange |
| S5.3 cách (a) | KHÔNG ĐẠT, không ổn định | webview HWND con luôn che overlay GPUI. (a1) CapturePreview PNG: chụp tới ẩn 141-202 ms tuỳ lần (ngưỡng 150 ms). (a2) PrintWindow + BMP: chụp tới ẩn 81-83 ms; 2 lần chạy một mạch cho 0 thủng và 8 thủng, nên chưa đáng tin. Lựa chọn của chủ nhân ở mục dưới |
| S5.4 overlay trên WKWebView | n/a Windows | chỉ mac |
| S5.5 palette popup | cách (c) mở 60 ms, chưa đạt | (c) popup tạo sẵn + ẩn bằng ShowWindow: Ctrl+K tới pixel p95 60.5 ms, nháy 0, focus đúng; popup tạo mới p50 ~130 ms, p95 170.7 ms; rAF trang 59.5/s khi popup mở. (a) CapturePreview ~193 ms, PrintWindow ~128 ms |
| S5.6 focus | Tab đạt, IME chờ QA tay | 50 lần click qua lại: gõ sai chỗ 23-25/50 nếu không làm gì, 0-1/50 khi gọi `focus_parent` lúc click pane native; mất ký tự 0. Tab đi đủ vòng native -> trang -> native (`results/s5-win-s56.csv`): (1) native -> trang: Tab trong pane native tới action `NativeTab` (key context `S5Native`), gọi `MoveFocus(NEXT)` của controller wry; `activeElement = f`, `hasFocus true`, gõ `tt` vào trang đủ; GetFocus `Zed::Window` -> `Chrome_WidgetWin_1`. (2) trang -> native: Tab 1 vào `#sc` (khung cuộn được Chromium cho focus), Tab 2 phát `MoveFocusRequested` reason NEXT; handler `SetHandled(true)` + `focus_parent` + focus native, native nhận `zz`, GetFocus về `Zed::Window`. Nguyên nhân lượt trước: Root của gpui-base bind `tab` -> action `root::Tab` (focus_next) nên phím không tới `on_key_down`/`capture_key_down`; còn trang có khung cuộn nhận focus nên 1 Tab chưa ra khỏi trang. IME Telex: chờ QA tay |
| S5.7 phím tắt | đạt | focus trong trang: Ctrl+K, Ctrl+Tab, Ctrl+= tới action native 3/3 cho App và Guest; trang nhận 0 keydown phím tắt (đã sửa cách đếm: số cũ 3/3 là chính phím Control, `AcceleratorKeyPressed` + `SetHandled(true)` đã chặn đúng). Focus trong ô native 1/1 mỗi phím |
| S5.8 bridge | đạt (đo lại 10/12, xem "Tối ưu 10/12") | invoke nối tiếp 10 000: p50 0.2 ms, p95 0.3 ms, p99 0.7 ms, max 2.8 ms; 2000 ev/s gom 60/s: mất 0, sai thứ tự 0, host 3.4% + WebView2 15.3%; 1 evaluate/event: host 12.2% + WebView2 49.4%; 200 ev/s: host 2.8% + WebView2 20.5% (vượt 10%; phần lớn do canvas animation của trang đo, và đo khi máy tải) |
| S5.9 DPI | chờ QA tay | máy 1 màn 100%: dpr trang 1 = scale 1.0. Cần 2 màn (100% và 150%): `s5win --manual dpi` |
| S5.10 RAM | không đạt ngưỡng 1 App | 1 webview App +168 MB (6 process); +1 Guest +199 MB; +3 Guest +247 MB; ẩn 60 s +222 MB (CPU 1.7% một nhân); `MemoryUsageLevel::Low` +222 MB (không giảm); destroy trả 99.9%, 0 process sót (sửa: trước đó chỉ hủy slot 0-3 nên còn 9 process) |
| S5.11 crash | đạt một phần | kill renderer: `ProcessFailed` (RENDER_PROCESS_EXITED) tới native 39 ms; `reload()` trang sẵn sàng 111 ms, rAF chạy lại, app không crash. Lớp lỗi native chưa thấy bằng pixel (-1), chưa đạt |
| S5.12 profile | đạt | đọc bản sao (`results/s5-win-s512.csv`): `ccm.nextTheme = "random"` tại `http://127.0.0.1:4317`, `localStorage.length` 84, 83 khoá `ccm.*` (quét byte chỉ thấy 13 vì khối `.ldb` nén snappy). Nguyên nhân lượt trước: `--out out/final` là đường dẫn TƯƠNG ĐỐI; `std::fs` copy theo cwd, còn WebView2 hiểu user data folder tương đối theo thư mục exe. Đo: chạy `--out out/rel12` từ cwd `win/`, `--user-data-dir` thực của msedgewebview2 (Get-CimInstance, process con của spike) là `...\orrery-gpui\measure\out\rel12\wv-profile\EBWebView` trong khi CSV nằm `win\out\rel12`; LevelDB lượt trước ghi "Creating DB ... since it was missing" = WebView2 mở thư mục rỗng. Sửa: `std::path::absolute` cho mọi UDF đưa vào `WebContext::new`. Bố cục khớp Tauri 4.1: `<UDF>\EBWebView\Default\Local Storage\leveldb`, profile `Default`, không partition; origin + cổng phải khớp từng byte (`127.0.0.1:4317`, không `localhost`). File `.ldb` của bản sao còn nguyên sau khi WebView2 mở, LOCK do WebView2 tự tạo, không copy LOCK của nguồn |
| S5.13 một instance nhiều vùng | đạt | `SetBounds` + `SetWindowRgn`: 6/6 điểm khe tới native (5/6 theo pixel màu khe), 4/4 vùng web tới webview; đổi vùng p50 1.4 ms, p99 4.5 ms, max 15.8 ms (1 frame = 16.7 ms); 100/100 lần đổi tab nhất quán |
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

### Sửa lượt 2 (Windows)

- Treo S5.10: lần chạy một mạch trước bị kill khi tưởng treo; nguyên nhân thật chưa tái hiện được. Đã thêm `ES_DISPLAY_REQUIRED` (chống màn tắt/khóa), timer ngủ chia từng 1 s, thread deadline chờ UI (`stall_deadline.rs`: log giai đoạn + kiểm UI thread bằng `WM_NULL`, thoát code 3 nếu không tiến triển 180 s), ghi CSV sau mỗi kịch bản. Lần chạy một mạch mới xong không treo. Deadline chờ UI đã bắt 1 lần UI thread không trả lời ~60 s quanh S5.12 khi tải xấu (chưa xác định hàm; giai đoạn được log ở lần sau).
- S5.10 trả bộ nhớ: lần trước chỉ hủy slot 0-3 nên còn 9 process; nay `destroy_all`, trả 99.9%.
- S5.7: số cũ "trang nhận keydown 3/3" là keydown của chính phím Control. Đếm lại bỏ phím modifier: 0 rò, action native 3/3.

### Sửa lượt 3 (Windows, S5.6 Tab + S5.12)

- Đường dẫn chuẩn cho WP-10 migration: UDF của Tauri 4.1 là `%LOCALAPPDATA%\ccm\shell-webview`; WebView2 tự thêm `EBWebView`, localStorage ở `%LOCALAPPDATA%\ccm\shell-webview\EBWebView\Default\Local Storage\leveldb`, origin `http://127.0.0.1:4317`, khoá theme `ccm.nextTheme`. App native giữ dữ liệu bằng 1 trong 2 cách: (a) trỏ `WebContext::new(Some(<đường dẫn TUYỆT ĐỐI tới shell-webview>))` và phục vụ web đúng `127.0.0.1:4317`, không cần copy (Tauri 4.1 phải đóng trước, 1 UDF chỉ 1 browser process); (b) copy `EBWebView\Default\Local Storage` + `EBWebView\Local State` (bỏ LOCK, chụp nhất quán) sang UDF mới rồi trỏ tuyệt đối vào đó. Không đổi cổng / host: `localhost:4317` hay cổng khác là origin khác, đọc ra rỗng.
- Bẫy: UDF tương đối được WebView2 nối vào thư mục exe, không phải cwd. Mọi đường dẫn UDF phải qua `std::path::absolute` (đã sửa cả `wv-profile` của spike).
- S5.6 Tab, cách làm cho P3: pane native đặt key context riêng + `KeyBinding("tab", NativeTab, Some(ctx))` để thắng binding `tab` của Root gpui-base; action gọi `ICoreWebView2Controller::MoveFocus(NEXT)` (wry 0.58.2 cho `controller()` qua `WebViewExtWindows`, không thiếu API). Chiều ra: `add_MoveFocusRequested` (webview2-com 0.39.1) + `SetHandled(true)`, rồi `focus_parent` + focus handle native. Shift+Tab (PREVIOUS) chưa đo.
- Lệnh: `s5win.exe --only 6 --out <thư mục tuyệt đối>`, `s5win.exe --only 12 --out <thư mục tuyệt đối>`. `cargo test --locked -j 4`: 47 test xanh (thêm `profile.rs`, `focus.rs`).

### Tối ưu 10/12 (Windows, đo lại S5.1 + S5.8)

Lệnh: `s5win.exe --only 1,8 --out <tuyệt đối>\out\opt1012` (profile `measure`), CSV: `win/results/s5-win-s51-s58-1012.csv`, `s5-win-s51-s58-1012-verdict.csv`, tải máy trước khi đo `win/results/s5-win-1012-load.csv` (`../s1-term-win/bench/load.ps1`): CPU tổng 23,1%, RAM trống 39 673 MiB, chờ 189 s, 16:14. Máy vẫn có tải nền (Defender, dismhost); trong lúc kéo S5.1 tải cả máy 52,6% (gồm chính spike + WebView2).

| Chỉ số | Số cũ (máy tải 71%) | Đo lại 10/12 | Ngưỡng | Kết quả |
|---|---|---|---|---|
| S5.1 CPU host lúc kéo 10 s | 26,8% | 25,7% (webview ẩn: 26,6%) | UI < 30% 1 nhân | đạt |
| S5.1 CPU WebView2 lúc kéo | 55,4% | 50,7% | không có ngưỡng | ghi lại |
| S5.1 frame gap p50 / p95 / max, > 25 ms | 16,3 / 18,8 / 47,4 ms, 8 | 16,2 / 18,2 / 47,5 ms, 7 | | ghi lại |
| S5.1 lệch rect, flash | 0 px, 0 | 0 px, 0 / 509 mẫu | <= 1 px, <= 1 frame | đạt |
| S5.8 invoke p50 / p99 / max | 0,2 / 0,7 / 2,8 ms | 0,1 / 0,4 / 1,4 ms | <= 1 / <= 5 ms | đạt |
| S5.8 200 ev/s gom 60/s, trang chạy canvas rAF (cách đo cũ) | 23,3% (host 2,8 + WebView2 20,5) | 19,8% (2,3 + 17,5); nền không event 16,7% | < 10% | không đạt theo cách cũ |
| S5.8 200 ev/s gom theo frame, trang tĩnh | | 4,5% (host 2,5 + WebView2 2,0); nền 0,8% | < 10% | đạt |
| S5.8 2000 ev/s gom theo frame, trang tĩnh | | mất 0, sai thứ tự 0, 5,9% | không mất, đúng thứ tự | đạt |

Profile S5.8: phần lớn CPU của cách đo cũ không phải bridge mà là canvas animation của trang đo `dyn.html` (vẽ lại cả canvas 60 lần/s): không có event nào vẫn tốn 16,7% (WebView2 15,0%). Phần do 200 ev/s gây ra chỉ 3,1% (trừ nền). Host không notify GPUI theo event (event đi thẳng `evaluate_script`), JSON parse chỉ ở chiều trang về native (ipc 4 lần/s), nên không có gì để gộp thêm phía host ngoài vòng tạo event.

Thay đổi:
1. `pages/dyn.html`: thêm `window.__s5anim(on)` dừng / chạy lại vòng rAF canvas. S5.8 đo cả 2 trạng thái, mỗi trạng thái có 10 s nền không event để trừ. Verdict dùng trang tĩnh (gần trang App thật hơn: App không vẽ canvas liên tục).
2. `sc_f.rs`: thêm chế độ "gom theo frame": vòng tạo event ngủ tới mốc frame kế (16,7 ms) rồi gửi 1 `evaluate_script` cho mọi event tới hạn, thay vì thức mỗi 1 ms để đẩy từng event vào `Coalescer`. Trang tĩnh 200 ev/s: 5,9% (vòng 1 ms) xuống 4,5% (theo frame); host 3,0% xuống 2,5%, WebView2 3,0% xuống 2,0%. Đây là cách P3 nên làm: core đẩy event vào hàng đợi, UI xả 1 lần mỗi frame.
3. S5.1 không cần tối ưu: host 25,7% < 30%, và host gần như không đổi khi ẩn webview (26,6%), nên chi phí host là vòng kéo + GPUI vẽ lại, không do webview. WebView2 50,7% gồm canvas của trang đo đổi kích thước mỗi frame.

SPEC SAI (đề xuất, không tự đổi): SPEC-07 dòng 578 "CPU < 10% 1 nhân lúc 200 event/s" nên ghi rõ đo trên trang không có animation riêng (hoặc trừ nền không event), vì trang đo có canvas 60 fps đã tốn 16,7% khi không có event nào. `cargo test --locked -j 8` trong `win/`: 47 xanh.
