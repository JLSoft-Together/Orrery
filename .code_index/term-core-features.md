# term-core: links, copy, problems, search (WP-03.6, WP-03.7)

Model gốc, bất biến chung: `term-core.md`.

## links + copy (WP-03.6)

| File | Vai trò |
|---|---|
| `apps/core/crates/term-core/src/links/scan.rs` | máy quét tay thay `LINK_RE` (regex crate không có lookbehind): 3 nhánh url, file url, path, suffix `:l:c` hoặc `(l,c)` |
| `apps/core/crates/term-core/src/links/target.rs` | `LinkTarget`, `file_target` + `KNOWN_EXT`, `file_url_to_path`, `join_path`, `resolve_target`, `is_loopback_url`, `osc_link_uri` |
| `apps/core/crates/term-core/src/links/wrap.rs` | `RowInfo`, `Rows`, `breaks_inside_url` (slack 8 cột, max 64 hàng, bỏ viền box) |
| `apps/core/crates/term-core/src/links/grid.rs::GridView` | đọc hàng `Term` theo dòng tuyệt đối: `wrapped` (cờ `WRAPLINE` hàng trên), `info` (cache theo lượt gọi), `logical_span` |
| `apps/core/crates/term-core/src/links/logical.rs` | `logical_line` (text + cell của từng ký tự, bỏ viền / indent ở chỗ ngắt cứng) |
| `apps/core/crates/term-core/src/links/osc.rs::OscLog` | 50 URI OSC 8 gần nhất, trùng thì dời lên cuối |
| `apps/core/crates/term-core/src/links/mod.rs` | `find_links`, `links_on_row(model, abs)`, `link_at(model, abs, col)`; OSC 8 lấy từ `cell.hyperlink()` (chỉ http / https), link text trùng cột bị bỏ |
| `apps/core/crates/term-core/src/copy.rs` | `join_wrapped_links(text, join)` thuần (mac dùng trên chuỗi SwiftTerm), `in_links` / `is_link_piece`, `selection_text(model, SelRange, &OscLog)`; nối 2 dòng theo URI OSC 8 chỉ khi dòng trên chạm mép phải (`ends_at_edge`, slack 8) và phần ghép là đoạn của URI: có đuôi dòng trên là đầu URI và ghép dài từ 8 ký tự, hoặc dòng trên dài từ 16 ký tự và `before+after` nằm trong URI (bản core-vm `file_links/wrap.rs` cùng quy tắc, thêm `in_links_at_edge`); `trim_url_end` chỉ bỏ `)` cuối khi `)` nhiều hơn `(` |

- Offset của `FoundLink` là chỉ số `char` (TS là UTF-16): trùng với golden vì case chỉ có ký tự BMP; ký tự ngoài BMP sẽ lệch so với TS nhưng đúng theo cell.
- `file_url_to_path` tự cài phần WHATWG cần dùng (host, ổ đĩa, dấu chấm, `%` decode); không thêm crate `url`.
- Golden: `apps/core/crates/term-core/tests/fixtures/links/golden.json` sinh từ `fileLinks.ts` thật bằng `npx tsx apps/core/crates/term-core/tests/fixtures/links/gen-golden.mts <out.json>` (80 chuỗi findLinks, joinWrappedLinks, breaksInsideUrl, joinPath, resolve, file url, loopback, OSC uri); test `apps/core/crates/term-core/tests/links_golden.rs`, `apps/core/crates/term-core/tests/links_model.rs` (Term thật: soft wrap, URL cắt trong box, OSC 8, cuộn, ký tự rộng, selection).
- Bench hover: `cargo test --release -p term-core --test bench_links -- --ignored --nocapture` (mean 7 us, worst 25 us mỗi hàng, 120 cột; limit 200 us).

## problems + search (WP-03.7)

Dep `regex` 1 (đã khai báo ở `layer-rules/tests/support/rules.rs`). Pure, không thread: caller (analysis worker 03.2) gọi `step(budget, &CancelToken)` lặp tới `Step::Done`.

| File | Vai trò |
|---|---|
| `apps/core/crates/term-core/src/rows.rs` | `tail_rows(model, max_rows) -> Vec<RawRow>` (text, `wrapped`, abs; hàng có `WRAPLINE` không trim đuôi), `logical_lines` |
| `apps/core/crates/term-core/src/slice.rs` | `CancelToken` (AtomicBool), `Step<T>` (Done / Yielded / Cancelled), `Budget`, `SLICE_BUDGET` 2 ms |
| `apps/core/crates/term-core/src/problems/{mod,rules,path}.rs` | port `terminalProblems.ts`: `ProblemScanner::step` (chia lát), `parse_terminal_problems`, `scan_model(model, cwd)`, `resolve_problem_path`, `join_path`; 5000 dòng, max 1000 |
| `apps/core/crates/term-core/src/search/{mod,query,job,multi}.rs` | port `search.ts`: `compile_query`, `join_rows`, `search_lines`, `search_dump`, `dump_model`; `SearchJob` (1 pane, chia lát), `MultiSearch` (mọi pane: ưu tiên Focus > Visible > Hidden, max 500 hit tổng, 5000 hàng/pane, kết quả theo thứ tự nguồn) |

- Mỗi `step` xử lý ít nhất 1 dòng rồi mới xét hết giờ; huỷ kiểm trước mỗi dòng / mỗi pane. `MultiSearch` đọc dump của pane (closure `read`) ngay trước khi tìm pane đó, chưa tới lượt thì không đọc.
- Offset `Hit` / `Range` là chỉ số char (TS: UTF-16; khớp mọi case BMP). `row` = dòng tuyệt đối (`abs_of`). Find 1 pane với max 1000 highlight dùng `search_lines(.., limit = MAX_HIGHLIGHTS)`.
- Khác TS: Rust `regex` không có lookaround / backreference, query regex dùng chúng báo `Err` (ok:false). `\d` trong rule problems viết `[0-9]`. `path_key` lower-case khi mac hoặc có ổ đĩa.
- Golden: `apps/core/crates/term-core/tests/fixtures/golden/{problems,search}.json` là spec cố định (không còn TS để sinh lại); test `golden_problems`, `golden_search`. Test chia lát / huỷ: `search_slice`; model thật: `search_model`.
- Bench: `cargo test --release -p term-core --test bench_search -- --ignored --nocapture` (6 pane x 3000 dòng, tìm mọi pane ~4,8 ms; limit 150 ms).

