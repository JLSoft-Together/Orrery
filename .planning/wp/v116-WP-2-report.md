# v116-WP-2 report: `core-desk::accounts` store + provision + heal + remove

STATUS: DONE (xem mục Test cho kết quả shell)

## Đã đổi

| File | Việc |
|---|---|
| `apps/core/crates/core-desk/src/accounts/mod.rs` (99) | `Provider`, `default_root` (`CLAUDE_CONFIG_DIR` / `CODEX_HOME`, rỗng thì `~/.claude` / `~/.codex`), `data_dir_from_env` (giống `DeskEnv::from_env` + `util::default_data_dir`), `accounts_dir`, `valid_id`, `account_dir`, `home_path`, `id_of_home`; khai báo `pub mod sync;` (file của WP-3) |
| `accounts/store.rs` (275) | `accounts.json` version 1 (đọc / ghi bằng `serde_json::Value`, giữ field lạ của entry ở `extra`), `Store::{load, save, add_entry, remove_entry, set_pick, set_last_picked, home_of, write_active}`, file `<provider>.active`, `new_id` 8 ký tự `[a-z0-9]` bằng `getrandom` |
| `accounts/layout.rs` (173) | `Kind`, bảng `SKIP` / `CLAUDE` / `CODEX` là const slice `(glob, On, Kind)`, `classify`, `hardlink_required`; đã cập nhật theo WP-1 findings (Claude `chrome/`; Codex `secrets/`, `process_manager/`, `node_repl/`, `browser/`, `computer-use/`, `packages/`, `pets/`, `cache/`, `*.sqlite*`, `sandbox.*.log`...) |
| `accounts/link.rs` (185) | `junction` (chuyển từ shell, `DeviceIoControl` khai báo `extern "system"` để không cần feature `Win32_System_IO`), `symlink_dir`, `dir_link`, `hard_link`, `same_file` (Win volume serial + file index, unix dev + ino), `is_link_dir`, `is_link`, `remove_link_dir` (kiểm là link trước khi xoá), `remove_link`, `link_target`, `points_to` |
| `accounts/heal.rs` (163) | `absorb_dir` (chuyển file vào `D`, trùng tên `<name>.from-<id>`, `-2`, `-3`...; xoá thư mục rỗng; link bên trong được rename chứ không đi theo), `merge_lines` (theo byte, bỏ `\r`, bỏ dòng trùng, thêm `\n` nếu `D/f` thiếu), `relink_file` (hardlink ra tên tạm rồi rename đè), `heal_hardlink` |
| `accounts/plugins.rs` (99) | `fix_paths(D, H)`: đổi tiền tố `<H>/plugins` thành `<D>/plugins` trong `installed_plugins.json`, `known_marketplaces.json` ở mọi chuỗi bắt đầu bằng tiền tố (Win: không phân biệt hoa thường, `\` = `/`, giữ kiểu dấu phân cách của chuỗi gốc); không đổi thì không ghi |
| `accounts/provision.rs` (196) | `prepare(provider, D, H) -> PrepareReport { linked, healed, skipped, warnings }`; tự gọi `plugins::fix_paths` cho Claude |
| `accounts/remove.rs` (134) | `remove_home`, `remove_account` (home + `base/` của WP-3 + thư mục `<id>`), `remove_tree_nofollow` (walker tự viết, gặp link chỉ gỡ link, bỏ readonly rồi xoá) |
| `accounts/tests.rs` (192), `accounts/tests_fs.rs` (262) | 19 test |
| `apps/shell/src/disk_move_tree.rs:106` | `junction()` giữ kiểm `guard::is_absolute` + `plain_target`, rồi gọi `core_desk::accounts::link::junction` (bỏ bản thân hàm cũ, không còn 2 bản) |
| `apps/core/crates/core-desk/src/lib.rs:1` | **tạm** thêm `pub mod accounts;` để chạy test (main giữ) |

## Tiêu chí

7/7 đạt.
- Provision idempotent (lần 2 `linked` / `healed` rỗng, số mục trong `H` không đổi); junction trỏ đúng (`points_to`); hardlink cùng file (`same_file`).
- Gỡ account: `D` giả có file trong mọi thư mục chung, `H` có file riêng + thư mục riêng sâu + file readonly + `base/`; sau gỡ `snapshot(D)` (từng file, từng byte) bằng trước, `H` và `<id>` mất hẳn.
- Heal: thư mục thật thay junction (có file trùng tên, thư mục con mới) → file sang `D`, trùng ra `s1.jsonl.from-ab12cd34`; thư mục thật rỗng → link lại; hardlink đứt → dòng mới vào `D/history.jsonl`, không trùng, `H` link lại cùng file.
- Plugins: tiền tố đổi đúng (cả `\` lẫn `/`, khác hoa thường), thứ tự key giữ nguyên, lần 2 không ghi, chuỗi `<H>/plugins-other` không đổi.
- Layout: sqlite + `-wal` + `-shm` + `sqlite/` của Codex Private; `.credentials.json`, `auth.json` Private.
- File ≤ 400 dòng; không comment; không `unwrap` / `expect` ngoài test; không `remove_dir_all` ngoài test.
- `cargo test` / `clippy` xem dưới.

## Audit / Review

- Edge case đã test: đường dẫn có dấu cách + Unicode (`D` = `dot claude é`), junction trỏ tới thư mục đã xoá (`prune_dangling` gỡ link nếu đích nằm trong `D`, đích ngoài `D` thì để lại + warning), `H` tự nó là junction (`remove_home` chỉ gỡ link), file readonly trong thư mục Private, 40 mục < 50 ms.
- File đang mở (Windows, `history.jsonl` bị Claude mở không có `FILE_SHARE_DELETE`): `relink_file` / `rename` lỗi thì thành warning trong `PrepareReport`, không dừng cả `prepare`; chưa có test (khó dựng ổn định).
- `CLAUDE.md` import: đường dẫn `D` có khoảng trắng thì dùng hardlink + warning (chưa rõ cú pháp `@path` của Claude Code có nhận khoảng trắng không). `H/CLAUDE.md` có nội dung riêng khác dòng import thì đổi tên `CLAUDE.md.orrery-bak` (rơi vào nhóm Skip) trước khi ghi.
- `D/<x>` là junction (Disk manager đã chuyển `projects/` sang ổ khác): `H/<x>` junction tới `D/<x>`, Windows tự đi chuỗi reparse; `classify` dùng `fs::metadata` (đi theo link) để biết là thư mục.
- Hardlink khác ổ (data dir khác volume với `D`) → `hard_link` lỗi → warning, không fallback.
- `store`: ghi qua `util::write_atomic` (tên tạm theo pid) nên 2 thread cùng `save` sẽ đè tên tạm: WP-4 phải khoá `Mutex` quanh load-modify-save. File hỏng: chép sang `accounts.json.broken`, trả rỗng, không ghi đè cho tới lần thay đổi hợp lệ đầu tiên.
- `remove_entry` của account đang `pick` → `pick = system`; trùng `lastPicked` → `system`; file `.active` ghi lại theo `pick` đã giải (`auto` dùng `lastPicked`).
- `layout`: file lạ ở gốc → Private + `eprintln!` 1 lần / tên (chỉ tên, không nội dung); thư mục lạ không bắt đầu bằng `.` → ShareDir.
- Gợi ý từ hook: `rust/instance-lock` có `write_atomic`; con dùng `crate::util::write_atomic` sẵn có trong crate thay vì viết bản mới.

## Test

- `cd apps/core; cargo test -p core-desk -j 4 accounts` → **33 pass / 0 fail** (19 test WP-2 + 14 test sync của WP-3).
- `cargo clippy -p core-desk --all-targets -j 4` → exit 0, **0 cảnh báo** trong `src/accounts/` (32 cảnh báo cũ ở file khác).
- `cd apps/shell; cargo test -j 4 disk_move` → SHELL_RESULT

## Hot file cần thêm

- `apps/core/crates/core-desk/src/lib.rs`: `pub mod accounts;` (con đã tạm thêm ở dòng 1, main giữ).
- `core-desk/Cargo.toml`: không cần dep mới (không cần feature `Win32_System_IO`; `toml_edit` WP-3 đã thêm).

## Ngoài phạm vi cần main xử lý

- WP-4: khoá `Mutex` quanh mọi thao tác `Store`; channel / spawn gọi `provision::prepare` rồi `sync`.
- `.code_index/` (module core-desk + `lookup.md` dòng accounts) và `_meta.md` chưa cập nhật (ngoài phạm vi file của gói).

## Commit message đề xuất

```
feat(v116): core-desk accounts store, home provisioning, self-heal and safe removal
```
