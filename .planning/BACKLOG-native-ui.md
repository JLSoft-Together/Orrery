# Backlog: UI native thay WebView (để sau)

Chủ nhân 02/12/2026: phần viết bằng native để sau trong kế hoạch.

## Số đo (máy chủ nhân, bản 4.0.11 chạy 6,5 giờ, `--hidden`)

| Phần | RAM private | CPU đã dùng |
|---|---|---|
| WebView2 (7 process) | 725 MB | 8.859 giây (trung bình ~38% 1 nhân) |
| Orrery.exe (Rust) | 109 MB | 312 giây |
| orrery-core ×2 (serve + disk) | 568 MB | 45 giây |

## Thứ tự đề xuất

1. ~~Huỷ WebView khi app ẩn xuống tray~~: chủ nhân chốt không làm (02/12/2026).
2. Profile CPU WebView trên bản riêng (data dir + port riêng): tìm animation / timer chạy khi không hiện.
3. Sau 1 + 2 vẫn nặng thì mới làm native từng phần (vd cửa sổ tray mini); không viết lại toàn bộ UI (Vue lớn, 2 nền tảng, pane browser vẫn cần webview).
