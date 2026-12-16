# E2E map + parity ids (WP-09.11)

## Đường vào

`node scripts/e2e-coverage.mjs [--strict] [--treo]`, `node scripts/parity-ids-check.mjs [--verbose]`.

## File chính

| File | Việc |
|---|---|
| `docs/qa/native/e2e-map.md` | mục 1: 130 dòng (mỗi `apps/shell/e2e/*.cjs` 1 dòng: nhóm, quyết định, kịch bản mới, cổng); mục 2: kịch bản gộp phủ nhiều tên `E:`; mục 3: kịch bản khung |
| `scripts/e2e-coverage.mjs` | so `ls apps/shell/e2e/*.cjs` với mục 1; lấy tên `E:<tên>` từ SPEC-08a, 08b, 09, so với `meta.id` trong `apps/e2e-native/scenarios`; gọi `parity-ids-check` |
| `scripts/parity-ids-check.mjs` | id đầu hàng SPEC-08a / 08b: trùng, prefix chung 2 file, QA prefix, dòng không "Bỏ" thiếu mã `G:E:S:U:`, mỗi `D<n>` SPEC-01 mục 13 có dòng SVC |
| `scripts/parity-ids-check.allow` | ngoại lệ có lý do: `<rule> <id> <lý do>` |
| `apps/e2e-native/scenarios/{shell,settings,agent}` | kịch bản khung + `settings-pages`, `settings-search`, `agent-palette` |

## Bất biến

- Tên `E:` chưa có file là treo, không phải lỗi; `--strict` mới fail (dùng ở cổng của nhóm).
- Kịch bản ngoài nhóm `smoke sample shots shell` mà không trùng tên `E:` nào và không có trong mục 2 của map là lỗi `scenario-no-parity`.
- Dòng "Giữ" / "Mới" phải có kịch bản mới ở map, thiếu là lỗi.
- Win `kit::list_row` chưa gắn test id: `settings-pages`, `settings-search` chỉ chạy mac.
- Bridge chưa có `app op:"open-link"` và `app op:"second-instance"`: `shell-deep-link`, `shell-single-instance` skip khi `unsupported` / `bad_args`.

## Liên kết

`.planning/native-ui/SPEC-09-testing-qa.md` mục 4.8, 7.4, 8.4; `lint-test-ids.md`; `.planning/native-ui/wp/WP-09.11-report.md`.
