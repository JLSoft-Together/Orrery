# UI scenes

Chạy: `node scripts/ui-shots.mjs [--scene a,b] [--tag v116] [--update-baseline]` (cờ đầy đủ: `scripts/ui-shots/README.md`). Trang vào: `apps/web/scene.html?scene=<id>&theme=orrery-dark` (chỉ Vite dev, không có trong bản build).

Mỗi scene là 1 file `<id>.scene.ts` trong thư mục này, `export default defineScene({...})`:

- `id`, `title`, `covers`: tiền tố đường dẫn dưới `apps/web/src/`; `--changed` chỉ chụp scene có covers khớp file đổi.
- `desktop`: dữ liệu cho `window.ccmDesktop` giả (tên hàm: giá trị trả về, hoặc hàm). Cài trước khi nạp component.
- `setup({ pinia })`: seed store rồi trả về component cần vẽ. Import component, store bằng `await import(...)` bên trong `setup` (import tĩnh sẽ đọc `ccmDesktop` trước khi giả được cài). Chỉ import qua `index.ts` công khai của feature.
- `play(root)`: bấm / chờ để mở menu, popover (`clickSel`, `waitFor`).
- Helper chung trong `helpers.ts`: `fakeDesktop`, `setTheme`, `seedTerminals`, `framed`, `SAMPLE_EMAILS`.

Thời gian bị đóng băng ở 2026-12-07T10:00:00Z. Email mẫu chỉ dùng `a.dev@gmail.com`, `b.work@company.vn`, `c.old@gmail.com`.

## TODO cho các gói khác (chỉ thêm scene, không sửa component của gói khác)

- WP-7a: `launch-picker` (LaunchPicker có hàng chọn account).
- WP-7b: `pane-account-menu` (menu pane đổi account), `limit-resume-chip`.
- WP-11: `quota-exhausted-popover` (popover hết quota, đếm ngược reset).
