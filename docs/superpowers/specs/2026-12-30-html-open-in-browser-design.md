# Mở file HTML bằng trình duyệt trên máy

Trạng thái: đã duyệt 30/12/2026. Cỡ việc: nhỏ đến vừa.

## Mục đích

Đang xem hoặc sửa file HTML trong Files thì bấm một icon là thấy trang thật trong trình duyệt của máy, giống thanh trình duyệt của JetBrains. App không cần webview.

## Người dùng đã chốt

- Thanh icon trình duyệt giống JetBrains, mở trình duyệt có sẵn trên máy.
- Mở qua server cục bộ, không mở `file://`.

## Cách làm đã cân nhắc

| Cách | Đánh đổi | Kết quả |
|---|---|---|
| Server cục bộ | JS module, `fetch` và đường dẫn `/...` chạy được; tab không tải lại được khi Orrery đã tắt; script trong trang đọc được file khác trong gốc dự án | **Chọn** |
| `file://` | Đơn giản, không phụ thuộc Orrery; JS module, `fetch`, đường dẫn `/...` thường hỏng | Bỏ |
| Webview trong app | Xem ngay trong app; phải đưa WebView2 trở lại sau khi đã gỡ 16/12, tốn RAM | Bỏ |

## Hành vi

Các mục dưới là đề xuất đã nêu trong lúc trao đổi, trừ mục có ghi "mới".

- Thanh nổi ở góc trên phải vùng code, chỉ với `.html` / `.htm`, cả khi xem lẫn khi sửa. Không che minimap và thanh cuộn.
- Mỗi trình duyệt là một nút: icon thật của app, tooltip và nhãn trợ năng là tên app. Trình duyệt mặc định đứng đầu, còn lại theo tên. Bỏ Internet Explorer. Không có nút preview trong IDE.
- Mới: máy không có trình duyệt nào thì không hiện thanh. Không lấy được icon thì dùng icon quả địa cầu của app.
- Mới: thanh luôn hiện, không đợi rê chuột.
- Bấm nút: file sạch thì mở ngay. File đang sửa dở thì lưu trước, lưu xong mới mở. Lưu lỗi hoặc xung đột thì không mở, banner lưu hiện có báo lý do.
- Mới: không lấy được URL hoặc không chạy được trình duyệt thì báo lỗi tại chỗ, có icon và chữ.

## Thiết kế

1. **Lấy URL**: dùng kênh có sẵn `ccm:preview-url`. Không thêm kênh, không thêm server.
2. **Chặn file bí mật** (`host-core/src/preview/serve.rs`): `PreviewServer::handle` trả 404 khi `core_store::secret::is_secret_path` đúng với đường dẫn yêu cầu hoặc đường dẫn thật sau symlink.
3. **Windows**: module mới trong `apps/win/src/os/win` đọc `SOFTWARE\Clients\StartMenuInternet` ở HKLM và HKCU, bỏ trùng, lấy icon từ exe. Mặc định lấy từ `UrlAssociations\https\UserChoice`. Chạy exe trực tiếp với URL là một tham số, không qua shell.
4. **Mac**: `NSWorkspace` liệt kê app mở được `https`, lấy icon và mở URL bằng app đã chọn. Danh sách có thể lẫn app không phải trình duyệt, nên chỉ giữ app mở được cả `https` và file HTML.
5. **UI**: Windows đặt thanh ở `features/files` cho cả viewer và editor; mac đặt ở `FeatureFiles/Views`. Danh sách nạp ở nền khi mở file HTML đầu tiên và giữ trong phiên chạy.
6. **Quy tắc dự án**: chuỗi qua i18n `en` / `vi`, màu và kích thước qua token, nền đặc, không blur, không comment trong code. Vẽ wireframe HTML trong `.planning/wireframes/` trước khi làm UI.

## Giới hạn đã biết

- Script trong trang vẫn đọc được file không bí mật trong gốc dự án, và có thể gửi ra mạng. Chỉ mở khi người dùng bấm.
- Đường dẫn `/...` tính từ gốc dự án, không phải thư mục con như `public/`.
- Sau khi khởi động lại Orrery, port và token đổi nên tab cũ hỏng; bấm lại icon để mở.

## Không làm

- Preview trong app, tự tải lại trang khi lưu, chọn / ẩn / sắp xếp trình duyệt trong Settings, menu chuột phải trên cây, file khác ngoài HTML, app điện thoại.

## Kiểm tra

- Rust, server: `.env`, `*.pem` và symlink trỏ tới file bí mật trả 404; HTML, CSS, JS vẫn trả 200.
- Rust, Windows: phân tích lệnh trong registry (có và không có ngoặc kép), bỏ IE, bỏ trùng HKLM / HKCU, mặc định đứng đầu.
- UI Windows và mac: thanh chỉ hiện với HTML; file dirty thì lưu rồi mới mở; lưu lỗi thì không mở. Trình duyệt giả, không mở trình duyệt thật trong test.
- Chạy thật trên Windows: mở một trang có CSS, JS module và `fetch` bằng Chrome, Brave, Edge. Phần mac cần một máy Mac để build và chạy thử.

## Để người làm tự quyết

Tên module, kích thước icon trong thang token hiện có, vị trí chính xác của dòng báo lỗi.
