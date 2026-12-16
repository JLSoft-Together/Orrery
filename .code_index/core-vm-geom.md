# core-vm-geom: QR, markdown, chart thuần (WP-04.9: `apps/core/crates/core-vm/src/qr.rs`, `qr_mask.rs`, `qr_seg.rs`, `markdown.rs`, `chart/`)

Hình học dùng chung cho kit win (`apps/win/src/ui/kit/{qr,markdown,chart,chart_small}.rs`) và kit mac sau này. Không phụ thuộc UI. Test: unit trong từng file + `tests/kit_geom.rs`, golden ở `tests/kit_golden/` (`qr.json`, `chart.json`, `markdown.json`); chạy lại golden sau khi chủ nhân duyệt: `KIT_GOLDEN_BLESS=1 cargo test -p core-vm --test kit_geom`.

## qr

- `qr::matrix(text) -> Option<QrMatrix{width, cells}>`, `runs()` (run ngang tối giản số ô vẽ), `rows_hex()`, `version()`, `quiet_size`.
- Khớp `qrcode` npm 1.5.4 (mức M) **từng ô** trên 20 chuỗi (`tests/kit_golden/qr.json`, sinh bằng `gen_qr.mjs` chạy từ gốc repo: `node apps/core/crates/core-vm/tests/kit_golden/gen_qr.mjs`). Crate `qrcode` 0.15 một mình KHÔNG khớp (tách segment kiểu Kanji trên byte UTF-8, penalty mask khác npm), nên: `qr_seg.rs` = port `segments.js` của npm (tách numeric / alnum / byte, Dijkstra tính bit, đoán version trước, gộp segment liền mode) và `qr_mask.rs` = dựng `Bits` + `Canvas` của crate rồi tự chọn mask theo penalty N1 / N2 / N3 / N4 của npm (`mask-pattern.js`).
- Dep mới `qrcode = 0.15` (default-features off) cho `core-vm`: crate đã có trong lock của `apps/win`; chỉ lấy `Bits`, `Canvas`, `ec::construct_codewords`.

## chart

`chart::layout(&ChartSpec) -> ChartGeom` (line / area / bar, stacked, nice ticks Heckbert, nhãn trục X thưa, `x_centers`, đa giác area đóng về baseline), `hit_index(geom, x)`, `alt_rows` (bảng chữ thay thế), `downsample` (min / max theo bucket, giữ 2 đầu), `sparkline`, `gauge` (ok / warn 70 % / crit 90 %), `heatmap` (5 mức, 0 = rỗng). Toạ độ f64 làm tròn 2 số lẻ (golden ổn định).

## markdown

`markdown::layout(src) -> Vec<MdBlock>` bọc `chat::markdown::parse_markdown` (cùng parser web `markdown.ts`, link chỉ http / https / mailto): span phẳng (`bold`, `italic`, `code`, `href`), `heading_scale`, marker danh sách, `weights` cột bảng (tổng 1), `links()`.
