# Cài đặt: đổi trang vẫn giữ mức cuộn của trang trước

- Triệu chứng: cuộn xuống ở một trang Cài đặt, chọn trang khác thì trang mới mở ra ở giữa.
- Nguyên nhân: mọi trang dùng chung một `ScrollHandle` trong `SettingsView`, `set_page` không đặt lại offset.
- Sửa: `scroll_top()` khi đổi trang và khi đổi tab (`features/settings/view.rs`, `page_tabs.rs::set_tab`).
- Tránh: view nào thay nội dung trong cùng một vùng cuộn thì phải đặt lại offset, trừ khi cố ý nhớ vị trí.
