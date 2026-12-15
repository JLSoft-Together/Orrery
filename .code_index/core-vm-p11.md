# core-vm: P11 Disk, History, Resources lib (WP-08.P11.1)

Logic thuần port từ `apps/web/src/features/{disk,history,resources}/lib`. Không IO, không đồng hồ thật: `now` và offset múi giờ tiêm vào (`disk::time::Offset = &dyn Fn(utc_ms) -> offset_min`). Storage (`localStorage`) tách thành hàm parse / to_store cho host. Report: `.planning/native-ui/wp/WP-08.P11.1-report.md`.

## history (`apps/core/crates/core-vm/src/history/`)
- `heatmap.rs`: `heat_grid(Option<&UsageHeatmap>)` (hàng Thứ hai trước, `weekday_of` tính theo lịch, không cần tz), `heat_level`.
- `resume.rs`: `resume_state`, `filter_sessions` (token AND, bỏ dấu qua `text::strip_marks`), `SessionRow`.
- `tool_stats.rs`: `unused_items` (skill + MCP không dùng 30 ngày, `mcp_tool_name` thay mỗi UTF-16 unit lạ bằng `_`), `error_rate`, `bar_scale`, `total_calls`. `toolTimeline` / `recap` đã ở `derive/`.

## resources (`apps/core/crates/core-vm/src/resources/`)
- `dev_tools.rs`: base64 (chuẩn + url-safe, bỏ BOM khi decode), `url_encode` / `url_decode`, `decode_jwt`, `pretty_json`, `parse_stamp` (số giây / ms theo độ lớn, chuỗi ISO 8601; không hiểu chuỗi ngày kiểu `Nov 14 2023` của `Date.parse`), `stamp_views` (chỉ seconds / millis / iso; utc / local do host format), `count_text`, `uuid_count`.
- `dev_url.rs`: bộ quét URL loopback / LAN viết tay thay regex (`scan_urls`) + `normalize_dev_url` kiểu WHATWG rút gọn (IPv4 octal, port mặc định bị loại, dot-segment).
- `dev_server.rs`: `strip_ansi`, `DevServerDetector::feed / forget / reset` (marker + reach 2 dòng, bỏ request log, buffer dòng dở max 4096 UTF-16), `dev_url_label`.
- Bảng port / báo cáo tài nguyên vẫn ở `derive/resources.rs`.

## disk (`apps/core/crates/core-vm/src/disk/`)
- `map.rs`: `format_size`, `format_duration`, `format_percent`, `group_of`, `top_slices` (không cắt 2000 mục, cắt max do caller), `parent_path`, `breadcrumbs`, `is_under`, `volume_used_pct`, `only_mounts`, `parse_level / parse_chart / parse_roots`.
- `search.rs`: `DiskFilters`, `build_search_query`, ngày local (`months_ago`, `date_to_ms`, `ms_to_date`, `parse_date_input`, `format_date_input`), `mb_to_bytes`, `short_path`, `fast_scan_drive`, `fast_scan_error`.
- `clean.rs`: `CleanItem`, `preselect`, `one_tap_items`, `lock_reason`, `open_roots`, `under`, `rel_to`, `clamp_days`, `load_days`, `load_folders`.
- `apps.rs`: `filter_apps`, `group_ram`, `ram_share`, `format_pct`. `snap.rs`: `clean_metas`, `clean_compare`, `clean_schedule`, `index_rows`, `find_row`, `sort_by_delta`. `organize.rs`: `rule_valid`, `junk_preselect`. `build_clean.rs`: `unique_dirs`, `known_projects`, `busy_in`.
- Chưa port: `treemap.ts`, `sunburst.ts` (WP-08.P11.7), `diskMove` (`percent`, `errorKey`), store Pinia (dupes model, diskMove, diskRam), format nhãn ngày giờ theo locale (`snapshotLabel`, `whenLabel`).

## Golden
12 target: `history_heatmap`, `resume_action`, `tool_stats`, `dev_tools`, `dev_server` (helper `apps/web/src/golden/devServer.ts` + `devServer.test.ts`, test tên literal vì export script tìm `it('...')`), `disk_map`, `disk_search` (tz thật), `disk_clean`, `disk_apps`, `disk_snap`, `build_clean_lib`, `organize_lib`. Runner `tests/golden_fns/p11_lib.rs`; unit `tests/p11_lib.rs`. Set JS xuất ra theo thứ tự `JSON.stringify().localeCompare`, runner `set_sorted` làm tương tự.
