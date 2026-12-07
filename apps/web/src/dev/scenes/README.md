# UI scenes

Chạy: `node scripts/ui-shots.mjs [--scene a,b] [--tag v116] [--update-baseline]` (cờ đầy đủ: `scripts/ui-shots/README.md`). Trang vào: `apps/web/scene.html?scene=<id>&theme=orrery-dark` (chỉ Vite dev, không có trong bản build).

Mỗi scene là 1 file `<id>.scene.ts` trong thư mục này, `export default defineScene({...})`:

- `id`, `title`, `covers`: tiền tố đường dẫn dưới `apps/web/src/`; `--changed` chỉ chụp scene có covers khớp file đổi.
- `desktop`: dữ liệu cho `window.ccmDesktop` giả (tên hàm: giá trị trả về, hoặc hàm). Cài trước khi nạp component.
- `setup({ pinia })`: seed store rồi trả về component cần vẽ. Import component, store bằng `await import(...)` bên trong `setup` (import tĩnh sẽ đọc `ccmDesktop` trước khi giả được cài). Chỉ import qua `index.ts` công khai của feature.
- `play(root)`: bấm / chờ để mở menu, popover (`clickSel`, `waitFor`).
- Helper chung trong `helpers.ts`: `fakeDesktop`, `setTheme`, `seedTerminals`, `framed`, `SAMPLE_EMAILS`.

Thời gian bị đóng băng ở 2026-12-07T10:00:00Z. Email mẫu chỉ dùng `a.dev@gmail.com`, `b.work@company.vn`, `c.old@gmail.com`.

## Scene v116 (WP-7a, 7b, 11)

- `launch-picker`, `launch-picker-single`: mount thẳng `LaunchPicker.vue` thật, `workspace.preset = 'claude'`; 3 account thì hàng chọn account hiện (có "Tự chọn"), 1 account thì ẩn.
- `pane-menu-continue`, `pane-menu-busy`, `limit-popover`, `limit-popover-none`: không mount `TermPane` (quá nặng). `paneSeed.ts` seed 1 pane claude vào `workspace.panes` + 1 terminal vào `terminals` store (idle hoặc working, có hoặc không `limitHit`) + limit theo account.
- Menu "…": mount `PaneMore` thật với `entries` từ `usePaneAccount`, nên chỉ có nhóm "Tiếp tục bằng" (không có mục khác của TermPane).
- Popover hết quota: mount `LimitResumeChip` thật; `limit-popover-none` cho cả 2 account 100% để không còn account nào.
- `quota-bar` (WP-11) đã có sẵn, popover có dòng theo account.

## Scene v117 (WP-4)

- `launch-picker-recent`: `LaunchPicker.vue` thật với 3 thư mục recent: dòng Last used có chip Enter, nút "..." luôn thấy (menu Open / Forget mở ở dòng 2), ô Name (chỉ Claude). Tự nạp `launcher-v117.ts` bằng `mergeLocaleMessage`.

## Scene v118 (WP-0)

- `workspace-12` (next), `workspace-12-classic`, `workspace-12-menu` (classic, menu + mở), `workspace-empty`: mount `WorkspaceView` thật, 12 pane parked (không mở PTY) từ `workspaceSeed.ts`. Đo mount: `node scripts/perf/workspace-mount.mjs [--scene=workspace-12-classic] [--runs=5]`. Ảnh light của bản classic hay lệch vài pixel góc pane (khử răng cưa), code gốc cũng vậy.

## Scene v118 (WP-3, hướng B)

- `ws-stage-empty` (bấm "+ Thêm project"), `ws-stage-multi` (3 project, "Cần bạn" ghim đầu, chip shell / web), `ws-stage-split` (2 pane cạnh nhau), `ws-stage-grid-toggle` (bấm "Lưới"), `ws-stage-12` (12 pane parked ở chế độ stage, so RAM với `workspace-12-classic`). Seed `stageSeed.ts`: `ptyEndpoint` không bao giờ trả về để pane `running` không mở PTY. Scene `workspace-12*`, `workspace-empty` ép `ccm.ws.layoutMode = grid`.
