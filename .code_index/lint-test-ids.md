# lint-test-ids (WP-09 ids_coverage tĩnh)

- `scripts/lint-test-ids.mjs`: quét id khai báo + id kịch bản dùng. Win: `e2e_id(kind, name)` / `e2e_part(kind, name, part)` + literal `"kit.…"` trong `apps/win/src/**/*.rs` (bỏ `e2e/`, dòng `assert`). Mac: `.kitID(kind, name[, part:])` trong `apps/mac/Sources/**/*.swift`; `kitID(` kind động (`Tabs.swift`) chỉ đánh dấu file có id. Dạng id chung `kit.<kind>.<name>[.<part>]`, phần runtime thành `*`, phần `*.` đầu của part bị bỏ để so với mac.
- Kịch bản (`apps/e2e-native/scenarios/**/*.e2e.mjs`): id lấy từ `click|text|find|findAll|exists|count|scroll('…')`, `id: '…'`, `within:`, `type(_, id)`, `key(_, id)`. Group `sample` chạy trên stub nên chỉ so với id trong `apps/e2e-native/lib/stub.mjs`; group khác so với tập khai báo của từng nền tảng trong `meta.platforms`.
- Lỗi (exit 1): id kịch bản không khớp id nào của nền tảng đó. Cảnh báo (exit 0, `--strict` thì exit 1): `parity` (shape `kind|part` chỉ có 1 nền tảng), `file-no-id` (file Kit có View / RenderOnce mà không khai báo id). Exit 2: cờ sai. `--json` in `{errors, warnings, coverage, parity, totals}`.
- `scripts/lint-test-ids.allow`: `parity <shape> <lý do>`, `scenario-id <id>`, `file-no-id <path>`.
- Test: `node --test scripts/lint-test-ids.test.mjs` (fixture trong tmpdir). Số đo + lệch spec: `.planning/native-ui/wp/E2E-IDS-report.md`.
