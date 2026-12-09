# REPORT S5 webview

Phần mac: WKWebView trong SwiftUI macOS 15, M5, 1 màn Retina. Lệnh đo: `spikes/native/s5-webview/mac/build/Build/Products/Debug/S5Mac.app/Contents/MacOS/S5Mac --out out/final --hide-seconds 300 --profile-src <store> --profile-uuid <uuid>` (CSV: `mac/out/final/s5-mac.csv`, `s5-mac-verdict.csv`). Số dưới đây lấy từ các lần chạy lẻ từng kịch bản (Debug). S5.10 và lần chạy đầy đủ còn chạy nền, xem `mac/out/final.log`.

Phần Windows: chưa đo (WP-07.0@win).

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
