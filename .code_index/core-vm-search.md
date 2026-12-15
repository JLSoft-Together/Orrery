# core-vm: Search (WP-02.12)

Port `core/lib/fuzzy.ts`, `features/palette/lib/paletteSearch.ts`, `features/next/lib/palette.ts`. Thuần, không IO. Gập dấu dùng lại `text::fold` (WP-02.15), không viết bản thứ 2. Settings search riêng ở `settings/search.rs` (`search_settings`, `settings_fold`). Report: `.planning/native-ui/wp/WP-02.12-report.md`.

## apps/core/crates/core-vm/src/search/
- `fuzzy.rs`: `fuzzy_score` (DP giống bản TS, làm việc trên UTF-16 unit để `positions` khớp `highlightRuns` và chỉ số JS; target lowercase + `\` thành `/`, bonus ranh giới lấy từ target gốc), `fuzzy_filter` (query rỗng: recent có thật lên đầu rồi dedupe, max 200; có query: bonus recent `6 - min(rank, 5)`, sort score giảm, ngắn trước, `locale_compare`), `parse_quick_open` (`file:42`, `file:42:7`, không bắt qua xuống dòng, tiền tố rỗng thì giữ nguyên), `highlight_runs`.
- `palette.rs`: `parse_prefix` (`> @ # :`), `prefix_of`, `searchable`, `match_text` (chữ có dấu khớp đúng trước, rồi gập dấu; điểm đầu từ / trong từ / chỗ khác, sort ổn định), `cap`, `join_path`, `match_files` (min, limit 50), `list_settings` (callback `t` do host đưa vào).
- `next.rs`: palette Next: `parse_next_prefix` (thêm `;` prompts), `bucket_of`, `compare_sessions` (`since` qua `entities::parse_ms`), `in_next_scope`, `group_of_session`, `cycle_next_scope` (`prompts` ngoài vòng, quay về `all`), `repo_name`, `session_terms`, `NEXT_GROUP_ORDER`.

## Golden
3 target: `fuzzy` (36 case, test mới `apps/web/src/core/lib/fuzzy.test.ts`, inline snapshot), `palette_search` (36 case: `paletteSearch.test.ts` 21 + `paletteVi.test.ts` 21 case tiếng Việt, gồm NFD), `next_palette` (9 case, `next/lib/palette.test.ts`). Runner `tests/golden_fns/p_search.rs`; unit `tests/search_unit.rs`. Export script tìm `it('tên literal')` nên test không dùng tên động.
