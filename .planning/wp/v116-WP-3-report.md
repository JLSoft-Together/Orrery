# v116-WP-3 report: accounts::sync (gộp 3 bên JSON / TOML)

## Kết quả: DONE (test chạy qua crate tạm; chưa chạy được `cargo test -p core-desk` vì crate chưa wire `accounts`)

## File
- `apps/core/crates/core-desk/src/accounts/sync.rs` (349 dòng): API `sync_file(kind, d, h, base, rules) -> io::Result<SyncOutcome>`, `SyncKind {Json, Toml}`, `SyncRules` (`claude_json()`, `codex_toml()`, hằng `CLAUDE_JSON_EXCLUDE_KEYS`, `CLAUDE_JSON_EXCLUDE_PATTERN`, `CLAUDE_JSON_NESTED`, `CODEX_TOML_NESTED`), `SyncOutcome {wrote_d, wrote_h, wrote_base, base_reset, conflicts, skipped_reason}`, trait nội bộ `SyncDoc`, đọc / ghi / kiểm mtime, giữ BOM + CRLF + indent + dòng trống cuối. Khai báo con bằng `#[path]`: `sync_json`, `sync_merge`, `sync_toml`, `sync_tests` (cfg test).
- `sync_merge.rs` (170): engine thuần 3 bên trên snapshot fingerprint: cấp 1 + từng key con của map trong `nested_maps`; `first_sync` (D là nguồn), conflict = mtime mới thắng (bằng nhau thì D), tên conflict `key` hoặc `key.sub`.
- `sync_json.rs` (182): `JsonDoc` (serde_json preserve_order, `shift_remove` giữ thứ tự), tokenizer thô `has_duplicate_keys` (cấp 1 + cấp 2 trong map nested, decode escape).
- `sync_toml.rs` (131): `TomlDoc` (toml_edit `DocumentMut`, so sánh canonical bỏ decor, inline table = table), gộp `[projects."<path>"]`.
- `sync_tests.rs` (354): 14 test.
- `apps/core/crates/core-desk/Cargo.toml`: thêm `toml_edit = "0.25"` (hot file).

## Hành vi chốt (để main / WP-4 biết)
- Key loại trừ chỉ xét ở **cấp 1** (regex không áp vào key con như đường dẫn project chứa "cache").
- Base lưu kết quả gộp đã bỏ key loại trừ (không chứa `oauthAccount`...). Base hỏng → coi như lần đầu, `base_reset = true`.
- File không tồn tại / rỗng 1 bên: có base → coi bên đó = base (không lan việc xoá cả file); không base → bên còn lại là nguồn (D ưu tiên). Cả 2 không có → không làm gì.
- Lần đầu không base: H = D (trừ key loại trừ); key không loại trừ chỉ có ở H bị xoá khỏi H (theo brief "D là nguồn").
- Key trùng y hệt ở D hoặc H → bỏ cả lượt `duplicate_keys` (bảo thủ hơn brief: không ghi cả 2 bên).
- UTF-8 lỗi / parse lỗi → `parse_error:d|h`, không ghi gì. Ghi lỗi / đọc lại không parse được → `write_failed:<side>`, không cập nhật base.
- Ghi qua `crate::claude::write_atomic` (tmp + rename), đọc lại parse; mtime D/H so lại ngay trước khi ghi → `changed_during_sync`.
- Khi ghi, JSON được serialize lại toàn bộ (pretty, indent dò từ file gốc); key không đổi giữ giá trị và thứ tự, không cam kết giữ nguyên byte khoảng trắng nếu file gốc không phải dạng pretty.

## Tiêu chí: 8/8
- [x] lần đầu không base, `oauthAccount` H giữ (`first_sync_copies_all_but_excluded`)
- [x] mcpServers.x H→D, theme D→H, conflict mtime (`changes_flow_both_ways`, `both_changed_newer_wins_with_conflict`)
- [x] xoá projects.a, key loại trừ giữ mỗi bên (`delete_propagates_and_excluded_stay_per_side`)
- [x] không đổi → không ghi, mtime giữ (`no_change_means_no_write`, cuối `toml_merges_project_tables`)
- [x] `F:/x` + `f:/x` còn cả 2; trùng y hệt → `duplicate_keys` (`case_variant_keys_survive_and_exact_duplicates_skip`, `duplicate_tokenizer_scope`)
- [x] JSON hỏng không ghi; TOML gộp `[projects."p"]` (`broken_json_writes_nothing`, `broken_toml_writes_nothing`, `toml_merges_project_tables`)
- [x] không comment, file ≤ 400 dòng, không unwrap/expect ngoài test
- [~] `cargo test -p core-desk -j 4 sync`: chưa chạy được trong crate thật (lib.rs chưa có `pub mod accounts`, WP-2 còn thiếu `remove.rs`, `tests.rs`, `tests_fs.rs` mà mod.rs đã khai báo). Đã chạy cùng mã nguồn qua crate tạm.

## Edge case thêm có test
BOM + CRLF + tab indent + không dòng trống cuối giữ nguyên khi ghi sang H; D không đổi thì byte D y nguyên; xoá H khi có base → không làm gì; chỉ H có → seed D (bỏ `userID`); base hỏng; đổi mtime giữa lúc đọc và ghi.

## Test
- Crate tạm `C:\Users\dauph\AppData\Local\Temp\claude\0f0ce96d9ef846ae\958f7c0c-47da-46e1-903c-6deb05235812\scratchpad\synccheck` (include `sync.rs` bằng `#[path]`, stub `claude::write_atomic` + `util::uuid` y bản thật): `cargo test --offline -j 4` → 14 pass / 0 fail; `cargo clippy --offline --all-targets -j 4 -- -D warnings` → sạch; rustfmt đã chạy cho 5 file.
- Test chỉ dùng `std::env::temp_dir()`, không đụng `~/.claude*`, `~/.codex`.

## Hot file cần thêm
- `apps/core/crates/core-desk/Cargo.toml`: `toml_edit = "0.25"` (đã thêm; bản 0.25.19 có sẵn trong registry cache). `Cargo.lock` sẽ đổi lần build tới.
- `lib.rs`: `pub mod accounts;` (WP-2 / main). `accounts/mod.rs` của WP-2 đã có `pub mod sync;`: giữ `pub` để không dính dead_code trước khi WP-4 gọi.

## Ngoài phạm vi
- Sau khi WP-2 xong: chạy `cargo test -p core-desk -j 4 sync` + clippy trong `apps/core`.
- WP-1 chốt danh sách key loại trừ thật → sửa hằng `CLAUDE_JSON_EXCLUDE_*` trong `sync.rs`.

## Commit message đề xuất
feat(accounts): three-way JSON/TOML config sync with exclusions, duplicate-key guard and atomic writes
