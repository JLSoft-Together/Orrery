# R-relay: relay web + PWA (apps/relay, apps/pwa)

Ngày 2026-12-14. Chỉ nghiên cứu, không sửa code. Đề xuất cũ (`.planning/site/public/new_feat_2611/nf-data.js`: R1-R6, P1-P6, D2-D3, E1-E6) không lặp lại: R1/R5/R6 (trợ lý kết nối, thiết bị chung, kiểm kết nối) là phía desktop; P1/P3 (trả lời menu / thông báo đang chạy) là thông báo điện thoại; W bên dưới chỉ nói về relay web / PWA.

## Đã có, bỏ qua

- Web Push iOS (standalone), `push-sw.js` theo máy, mute theo nhóm, "Kèm nội dung" (`docs/remote-integration.md` §7.6, `apps/pwa/src/push/webPush.ts`).
- PWA khoá app bằng WebAuthn (`LockView`, `storage/keyStore.ts`), nhiều máy (`remote/hub.ts`), Monitor / Workspace / Chat / Terminal, ghép bằng QR hoặc dán mã (`PairView.vue:20`).
- Relay chặn IP, trust list, rate limit (`apps/relay/src/guard.ts`), `/o/<machine>/<pane>` bounce, `/app/*` có CSP + HSTS (`apps/relay/src/app.ts:25-47`).
- Thu hồi từng thiết bị (`POST /revoke`), cảnh báo thiết bị mới / quốc gia lạ (§5.2).

## Audit: điểm đau (file:line)

1. **Quyền thiết bị là tất cả hoặc không.** `Device` chỉ có `push_mute`, `push_token`, `countries`, không có role / scope (`apps/shell/src/remote/devices.rs:18-40`); route PWA đều có type, gõ terminal, sửa file (`apps/pwa/src/router.ts:3-13`). Ngoại lệ 7 cho phép điều khiển đầy đủ, nhưng không có mức "chỉ xem" cho laptop mượn / người khác.
2. **Relay không có trạng thái cho người dùng.** Chỉ có `GET /health` trả `ok` (`apps/relay/src/index.ts:83`), observability tắt (`apps/relay/wrangler.jsonc:8`, `README.md:49`). Khi PWA báo offline, không phân biệt được "relay chết" / "desktop không nối" / "token hết hạn"; `dialer.ts:42-49` chỉ có `noRoute` / `networkLost`. Hộp "block.list" chỉ nằm ở desktop.
3. **Mở trang tải nặng và cứng.** SW precache toàn bộ file build kể cả wasm Noise và chunk lazy (`apps/pwa/vite/serviceWorker.ts:22-28`, `vite/sw.template.js:6-9` `cache.addAll(FILES)`); lần cài đầu trên 4G tải hết rồi mới chạy offline, bundle worker 1.9 MB (`apps/shell/resources/relay/worker.js`). Relay phục vụ asset bằng base64 giải mã trong isolate (`apps/relay/src/app.ts:7-18`).
4. **LAN không dùng được từ web app.** Trang `https://<relay>/app/` chỉ mở `wss://*:4320` mà desktop chưa có TLS LAN (`docs/remote-integration.md` §1 mục "Web app và LAN", `apps/relay/src/app.ts:5` `LAN_SOURCES`). Hệ quả: iPhone / laptop luôn đi qua relay (tốn 100k request DO / ngày Free plan, README "Giới hạn"), kể cả khi cùng Wi-Fi.
5. **Dùng trên laptop khác / máy mượn khó.** Ghép cần camera quét QR hoặc dán chuỗi dài 410 ký tự (`PairView.vue:20,132-164`, QR 410 ký tự §2); khoá thiết bị niêm phong ở IndexedDB của trình duyệt đó (`storage/keyStore.ts:26,55`) nên không có "phiên tạm", mỗi lần dùng máy lạ là một thiết bị mới trong `devices.json` (max 16 phiên). Không có cách đăng xuất sạch ngoài "Xoá toàn bộ" (`SettingsView.vue:74-81`).
6. **Hết hạn token im lặng.** `dialer.ts:42` hết `relayTokenExp` thì offline `reason` riêng, nhưng Home không có hướng dẫn "ghép lại" kèm tên máy; token phone sống bao lâu thì user không thấy (`Device.token_exp`, `devices.rs:29`). Chưa có màn "Phiên của tôi" cho biết còn bao nhiêu ngày.

## W1 Link xem chỉ-đọc hết hạn (khách)
- Loại: Tính năng
- Vấn đề: Muốn cho đồng nghiệp xem tiến độ session phải ghép thiết bị đầy đủ, người đó gõ được vào terminal (`router.ts:3-13`, `devices.rs:18-40` không có role).
- Đề xuất: Desktop tạo link `https://<relay>/app/g#<mã>` hết hạn 30 phút - 24 giờ, mở ra dashboard chỉ-đọc (danh sách pane, trạng thái, chat đọc, không terminal tương tác, không gõ).
- Flow: 1) Desktop Settings > Remote > "Chia sẻ xem" chọn pane / project + hạn. 2) Link chứa khoá phiên Noise tạm trong fragment `#` (không tới relay). 3) Người nhận mở link, trang dựng phiên Noise, vào route `guest`. 4) Gateway chỉ trả `ws.snapshot` + `chat.patch` đã che, từ chối mọi request ghi. 5) Hết hạn hoặc bấm "Thu hồi" thì relay đóng `4401`.
- Dữ liệu có sẵn: snapshot đã che secret (`remote/chat_src.rs` `mask_menus`, `docs/remote-integration.md` §3), vé dùng-1-lần `pair.open` (`apps/relay/src/pair.ts`), thu hồi `POST /revoke`, router `chat` / `monitor` (`router.ts`).
- Công sức: L ; Rủi ro: cần ngoại lệ nguyên tắc mới. Ngoại lệ 7 chỉ nói "paired phone"; khách chưa ghép đọc nội dung session, phải ghi vào `docs/core-principle.md` trước khi làm. E2E giữ nguyên (relay không đọc), khoá nằm trong fragment. Rủi ro lộ link: hạn ngắn, 1 người dùng (vé tiêu), che secret bắt buộc, không có path / env.
- Gợi ý mockup: Trang web tối, thanh "Chế độ khách, còn 23:41" phía trên, danh sách 4 pane với chip trạng thái (working / waiting / done), không có ô nhập, nút "Thu hồi" bên desktop.

## W2 Quyền theo thiết bị (Xem / Chat / Đầy đủ)
- Loại: Tính năng
- Vấn đề: Mọi điện thoại ghép đều có quyền như nhau (`devices.rs:18-40`), laptop công ty hay iPad dùng chung cũng gõ được lệnh.
- Đề xuất: Mỗi thiết bị có role `view` / `chat` / `full` đặt trên desktop; gateway kiểm role trước khi xử lý request ghi, PWA ẩn nút tương ứng.
- Flow: 1) Desktop Settings > Thiết bị > chọn máy > đổi role. 2) Gateway lưu `role` vào `devices.json`. 3) PWA nhận `hello.role`. 4) Terminal / Files / Git pane ẩn theo role, request ghi bị `denied`. 5) Nhật ký ghi lại lần bị từ chối.
- Dữ liệu có sẵn: `Device` + `devices.json` (`devices.rs:18`), `phone_ws.rs` handler request, `hello` reply (§2), `SettingsMachines.vue`.
- Công sức: M ; Rủi ro: tăng `proto` nếu phá tương thích (field mới bỏ qua được nên có thể giữ proto 1); phải chặn ở gateway, không chỉ UI. Không cần ngoại lệ (hạ quyền, hẹp hơn ngoại lệ 7).
- Gợi ý mockup: Danh sách thiết bị (iPhone, MacBook công ty, iPad) mỗi dòng có segmented "Xem | Chat | Đầy đủ" và dòng "lần cuối thấy 12 phút trước".

## W3 Trang trạng thái nhiều máy và relay
- Loại: UX
- Vấn đề: Không biết vì sao không nối được; relay chỉ có `/health` (`index.ts:83`), Home chỉ hiện `LinkChip` (`HomeView.vue:63-66`).
- Đề xuất: Trang `/app/status` chẩn đoán một màn: relay (ping + region), từng máy (desktop online? token còn bao lâu? RTT), push (đăng ký?), phiên bản web / proto; mỗi lỗi kèm nút sửa (ghép lại, mở cài đặt thông báo).
- Flow: 1) Home bấm chip "Offline". 2) Mở Status. 3) Chạy song song: `GET /health`, `GET /app/version.json`, thử `/p/<id>?t=` lấy mã đóng (`4503` = desktop tắt, `4401` = token hỏng). 4) Hiện bảng kết quả + gợi ý. 5) Nút "Sao chép chẩn đoán" (không chứa token).
- Dữ liệu có sẵn: `/health`, `/app/version.json` (`app.ts:75-82`), mã đóng (`README` mục Envelope), `hub.rtt` (`HomeView.vue`), `Machine.relayTokenExp` (`dialer.ts:42`), `DebugView.vue`.
- Công sức: S ; Rủi ro: không có (đọc client + endpoint công khai). Không lộ gì mới vì mã đóng đã công khai với phone đã ghép; chỉ không thử đoán `machineId` của máy chưa ghép.
- Gợi ý mockup: Màn điện thoại 3 hàng dấu chấm xanh / vàng / đỏ: "Relay 84 ms Singapore", "MacBook Pro: desktop offline 5 phút", "Push iPhone: bật", cuối trang nút "Sao chép chẩn đoán".

## W4 Dùng tạm trên máy khác (phiên tạm, không để lại dấu)
- Loại: Tính năng
- Vấn đề: Muốn mở Orrery trên laptop bạn bè phải ghép thành thiết bị thường trú; khoá lưu IndexedDB không xoá được từ xa (`keyStore.ts:55`, `SettingsView.vue:74`).
- Đề xuất: Chế độ "Phiên tạm": ghép bằng vé relay `pt` nhưng khoá chỉ giữ trong RAM / sessionStorage, tự đăng xuất khi đóng tab hoặc sau N giờ; desktop thấy thiết bị loại `temp` và tự thu hồi khi hết hạn.
- Flow: 1) Trên laptop lạ mở `https://<relay>/app/`, chọn "Phiên tạm". 2) Desktop hiện QR (có sẵn), laptop dán mã (không cần camera, mã ngắn thay QR 410 ký tự). 3) Ghép với `platform: web-temp`, `exp` max 8 giờ. 4) Đóng tab thì khoá biến mất. 5) Desktop tự `devices.remove` sau hạn.
- Dữ liệu có sẵn: vé `pt` + `pair.open` (§2), `PairView` tab paste (`PairView.vue:20`), `keyStore.ts` (đổi sang khoá không lưu), `token_exp` (`devices.rs:29`), `POST /revoke`.
- Công sức: M ; Rủi ro: giảm bảo mật vì khoá nằm RAM, XSS đọc được; CSP đã chặt (`app.ts:29-41`). Không cần ngoại lệ mới (ghép đã duyệt ở ngoại lệ 7), nhưng nên đặt max thiết bị temp và cảnh báo thiết bị mới đi kèm.
- Gợi ý mockup: Trang đăng nhập laptop, 2 thẻ "Ghép thường trú" và "Phiên tạm (8 giờ)", dưới thẻ hai là ô nhập mã 12 ký tự và đồng hồ đếm ngược.

## W5 Nhật ký truy cập relay (ai nối, từ đâu, lúc nào)
- Loại: Tính năng
- Vấn đề: Relay không log gì (`README.md:49`, `wrangler.jsonc:8`); desktop chỉ có cảnh báo khi quốc gia mới (`countries` max 8, `devices.rs:36`) và IP bị chặn, không có dòng thời gian từng lần nối.
- Đề xuất: Gateway ghi nhật ký cục bộ trên desktop (không trên relay) mỗi lần `open` / `good` / `close`: thiết bị, quốc gia, đường (LAN / relay), thời gian; PWA hiện "Hoạt động gần đây" của chính thiết bị đó và desktop hiện toàn bộ.
- Flow: 1) Relay đã gửi `open {ip, country}` (§1). 2) Gateway nối với `deviceId` sau `hello`, lưu vòng 500 dòng. 3) Settings > Bảo mật > "Hoạt động" liệt kê. 4) Bấm 1 dòng > "Không phải tôi" > thu hồi thiết bị + chặn IP. 5) PWA có thể xem 20 dòng cuối của mình qua request mới.
- Dữ liệu có sẵn: control `open {ip, country}` và `good`, `blocked` notice (`docs/remote-integration.md` §1), `countries` trong `devices.json`, `block.list`.
- Công sức: M ; Rủi ro: IP là dữ liệu cá nhân, chỉ lưu máy chủ nhân (không lên relay, giữ "relay không log"), che IP một phần khi gửi tới điện thoại; không vi phạm nguyên tắc (không thêm token / không gửi prompt).
- Gợi ý mockup: Bảng thời gian dọc: "iPhone của Jin, Hà Nội, relay, 21:04, 38 phút", dòng đỏ "Thiết bị lạ, Singapore, bị chặn", nút "Không phải tôi" mỗi dòng.

## W6 Cài nhanh và mở offline (precache nhẹ + trạng thái cache)
- Loại: UX
- Vấn đề: SW tải hết file một lúc (`sw.template.js:6-9`), kể cả chunk ít dùng; không có cách biết app đã sẵn sàng offline, và iPhone không có thanh cài đặt (chỉ "Thêm vào MH chính", `webPush.ts:27-28` đã biết nhưng không dẫn cài).
- Đề xuất: Chia precache thành lõi (shell + wasm Noise, mở được Home / Chat) và lazy (Workspace, xterm, font), cache lazy khi dùng lần đầu; Home có thẻ "Cài lên Màn hình chính" (iOS hướng dẫn Share > Add) và chip "Sẵn sàng offline" / "Đang tải 62%".
- Flow: 1) Lần mở đầu tải lõi (đo bằng `Cache` API). 2) SW báo tiến độ qua `postMessage`. 3) Thẻ cài hiện khi `!standalone`. 4) Offline: Home hiện snapshot cache (IndexedDB `repos.ts`) có nhãn "dữ liệu lúc 21:04", nút gõ bị khoá. 5) Có mạng lại tự nối.
- Dữ liệu có sẵn: `vite/serviceWorker.ts` (danh sách file + hash), `storage/repos.ts` cache snapshot, `push/webPush.ts` phát hiện standalone, `UpdateChecker` (`stores/update.ts`).
- Công sức: M ; Rủi ro: SW sai có thể kẹt phiên bản cũ (đã có skip-waiting theo message). Không chạm bảo mật; nên giữ "không hiện token / secret trong cache".
- Gợi ý mockup: Home iPhone với banner "Thêm Orrery vào Màn hình chính" kèm 3 bước ảnh, và chip xám "Offline, dữ liệu 21:04" trên thẻ máy.

## W7 Trình duyệt máy khác mở session đang chạy (deep link + chọn máy)
- Loại: Tính năng
- Vấn đề: Link bounce `/o/<machine>/<pane>` chỉ mở app Android qua `orrery-remote://` (`apps/relay/src/bounce.ts`, `docs/remote-integration.md` dòng 222: "iPhone dùng web app, cách mở link sẽ bổ sung ở v98"); iPhone / laptop chạm link Telegram không vào đúng pane PWA.
- Đề xuất: Trang bounce có nút "Mở trên web" chuyển tới `https://<relay>/app/m/<machine>/p/<pane>` (đã có route `workspace` với `pane`, `router.ts:34`); nếu máy chưa ghép thì dẫn tới Ghép; nếu đang ở trình duyệt chưa cài, gợi ý cài.
- Flow: 1) Telegram / ntfy "Mở trên điện thoại" tới `/o/...`. 2) Bounce nhận diện UA: Android = intent, iOS / desktop = `/app/m/...`. 3) PWA mở workspace chờ summary max 20 s. 4) Thiếu máy: "Chưa ghép máy này" + nút Ghép. 5) Pane đã đóng: "Pane này không còn mở".
- Dữ liệu có sẵn: `bounce.ts`, route `/m/<id>/p/<pane>` (`router.ts:34`), cơ chế push `notificationclick` mở url (`push-sw.js`), hành vi "Máy không có trong danh sách" (§7.1).
- Công sức: S ; Rủi ro: link chỉ chứa machineId + paneKey (không bí mật, nhưng vẫn là metadata) đi qua Telegram, đã có. `machineId` ngẫu nhiên đủ dài. Không cần ngoại lệ.
- Gợi ý mockup: Trang bounce nền tối, tên máy + pane, hai nút lớn "Mở app Android" và "Mở trên web", dòng nhỏ "Chưa cài? Thêm vào Màn hình chính".

## W8 Báo "token sắp hết" và gia hạn im lặng
- Loại: UX
- Vấn đề: Token phone có `exp` (`relay/src/token.ts:51`, `Device.token_exp`); PWA chỉ biết khi đã hết (`dialer.ts:42`), người dùng thấy offline không rõ lý do, phải ghép lại.
- Đề xuất: Gateway gia hạn token khi phiên đang sống (còn dưới 7 ngày thì cấp token mới qua kênh Noise), PWA hiện "Phiên còn 12 ngày" trong thẻ máy và cảnh báo trước 3 ngày nếu máy ít khi nối.
- Flow: 1) Phiên ready, gateway so `token_exp`. 2) Gửi `relay.token` mới trong Noise. 3) PWA ghi đè vào `Machine`. 4) Thẻ máy hiện số ngày còn. 5) Hết thật thì hiện nút "Ghép lại" ngay trên thẻ.
- Dữ liệu có sẵn: `parseRelayToken` (`remote/relayToken.ts:18-22`), `Machine.relayTokenExp`, `token_exp` ở devices, `issueToken` (`token.ts:27`), thu hồi.
- Công sức: S-M ; Rủi ro: cấp token mới là thay đổi bảo mật nhỏ; vẫn do desktop đã xác thực khoá tĩnh cấp, relay không thấy. Không cần ngoại lệ.
- Gợi ý mockup: Thẻ máy với thanh nhỏ "Phiên còn 2 ngày" màu cam và nút "Gia hạn" (khi desktop offline thì "Ghép lại").
