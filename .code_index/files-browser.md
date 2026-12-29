# files-browser: mở file HTML bằng trình duyệt của máy (2026-12-30)

Thanh nổi góc phải trên của khung code trong Files, chỉ hiện với `.html` / `.htm` ở dạng chữ (xem và sửa). Thiết kế: `docs/superpowers/specs/2026-12-30-html-open-in-browser-design.md`. Bản mac chưa làm (cần máy Mac để build).

| Việc | File |
|---|---|
| Thanh nút, thứ tự lưu / hỏi URL / chạy, ghi chú lỗi | `apps/win/src/features/files/browser_bar.rs` |
| `Browser`, trait `BrowserHost`, global `BrowserHub` | `apps/win/src/vm/browsers.rs` |
| Đọc danh sách, sắp xếp, chặn URL lạ (phần thuần) | `apps/win/src/os/browsers.rs` |
| Registry `StartMenuInternet`, icon exe, chạy tiến trình | `apps/win/src/os/win/browsers.rs` |
| Nút chỉ có ảnh | `apps/win/src/ui/kit/controls.rs::image_button` |
| Server cục bộ, chọn gốc, chặn file bí mật | `apps/core/crates/host-core/src/preview/serve.rs` |
| Kênh `ccm:preview-url` | `apps/core/crates/host-core/src/ipc/files.rs::preview_url` |
| Test UI | `apps/win/tests/files_browser.rs` |

## Luồng

`open_in_browser(id)`: `save_then` (file sạch thì đi tiếp ngay) -> `ccm:preview-url` -> `BrowserHost::open(id, url)` ở luồng nền. `token` tăng khi đổi file hoặc bấm lần nữa, bước nào thấy token cũ thì dừng.

## Luật phải giữ

- URL chỉ được là `http://127.0.0.1:<port>/...` (`openable`); trình duyệt chạy thẳng exe, URL là tham số duy nhất, không qua shell.
- Lưu hỏng hoặc file bị đổi trên đĩa: không mở.
- File bí mật (`is_secret_path`) luôn trả 404, xét cả đường dẫn thật sau symlink.
- Gốc phục vụ không bao giờ là cả ổ đĩa. "Full access" mặc định bật nên gate trả về `C:\`; `target_for` bỏ các gốc đó. Gốc = dự án đang mở trong Files (tham số thứ 2 của kênh, phải được gate cho phép và chứa trang), không có thì thư mục sâu nhất trong pane đang chạy, thư mục đã cấp quyền và repo đã đăng ký; không có thì là thư mục chứa file.
- `/css/...` tính từ gốc đó: server chuyển hướng 307 theo `Referer`.
- `save_then` khi đang có người chờ thì nối thêm, không ghi đè (trước đây người chờ đầu bị bỏ).
- `BrowserHub` chỉ cài ở `window/core_boot.rs`, không ở `install_globals`: test không bao giờ chạy trình duyệt thật. Không có hub thì không có thanh.
- Lệnh chạy có `CREATE_NO_WINDOW` vì `tests/console_spawn.rs` bắt buộc.
