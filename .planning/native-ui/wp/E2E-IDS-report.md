# E2E-IDS report: ids_coverage tĩnh (WP-09.4 / 09.5 / 09.14)

## Làm được
- `scripts/lint-test-ids.mjs`: quét id khai báo ở win (Rust) và mac (Swift) theo đúng cách 2 bên gắn id (`e2e_id` / `e2e_part` / literal `kit.*` bên win, `.kitID(kind, name, part:)` bên mac), quét id kịch bản E2E dùng, báo lỗi / cảnh báo, tỉ lệ phủ theo feature, tỉ lệ kind có ở cả 2 nền tảng.
- Cờ: `--json`, `--strict`. Exit: 0 sạch (hoặc chỉ cảnh báo), 1 có lỗi (hoặc cảnh báo khi `--strict`), 2 cờ sai.
- Lỗi: id kịch bản không có trong app của nền tảng nó khai báo ở `meta.platforms`. Group `sample` chỉ so với `apps/e2e-native/lib/stub.mjs`.
- Cảnh báo: `parity` (shape `kind|part` chỉ 1 nền tảng), `file-no-id` (file Kit dựng View / RenderOnce mà không khai báo id nào).
- `scripts/lint-test-ids.allow`: 1 dòng (`parity markdown.*.*.*|`: win dựng id qua closure format, không đối chiếu được với mac).
- `scripts/lint-test-ids.test.mjs`: 11 test node:test, fixture tmpdir, 11/11 pass.

## Số thật (chạy trên repo 2026-12-16)
- Khai báo: win 88, mac 39 (mỗi lần gọi là 1 khai báo).
- Kịch bản: 9 file, 0 lỗi. Id kịch bản dùng: 5, toàn bộ ở group `sample` (stub: `rail.filter.input`, `rail.row.*`, `toolbar.disabled`), không có id kịch bản nào trỏ vào app thật, nên phủ theo feature là `n/a` (used=0 stub=4 / 1). Chưa đo phủ thật cho tới khi có kịch bản trên app.
- Parity kind: 16/51 kind có ở cả 2 nền tảng (31%). 60 cảnh báo parity: 47 chỉ win, 13 chỉ mac.
- `file-no-id`: win 8 file (`code_editor`, `drag`, `form`, `minimap`, `sheet_render`, `tab`, `timeline`, `tip`), mac 35 file (gồm `Button`, `Chip`, `TextField`, `TextArea`, `Dialog`, `Toast`, `Tree`, `Tooltip`).
- Tổng: 0 lỗi, 103 cảnh báo, exit 0; `--strict` exit 1.

## Lệch spec / ghi chú
- SPEC-09 mục 4.3 gọi allowlist là `e2e/ids.allow` (cho test runtime duyệt `tree`); file này là allowlist của lint tĩnh, đặt `scripts/lint-test-ids.allow` theo mẫu `lint-ui-strings.allow`. Test runtime `ids_coverage` (duyệt `tree`) vẫn chỉ có bản Rust ở win (WP-09.4), mac chưa có.
- Spec không nêu cảnh báo hay lỗi cho parity, nên để cảnh báo, `--strict` đổi thành lỗi.
- Vế "mọi widget tương tác có `id`" tĩnh chỉ là heuristic cấp file (file Kit có View / RenderOnce mà 0 id), không kiểm từng widget.
- `kitID(` có kind là biến (`Tabs.swift`) chỉ đánh dấu file có id, không vào tập id.
- Không thêm vào `package.json` và `qa-fast.mjs` (spec không đòi bước này trong phạm vi WP này); chạy tay `node scripts/lint-test-ids.mjs`.
- Mac thiếu nhiều id so với win (Button, Chip, TextField, Dialog, Toast chưa có `kitID`): đây là việc của agent mac, lint đã báo.
