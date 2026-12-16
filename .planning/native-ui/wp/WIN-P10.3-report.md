# WIN-P10.3: khung Settings, registry, tìm kiếm, flash, khoá trang, Preview forceWeb (nửa Win)

## Làm được
- Phần có sẵn từ trước (không viết lại): cửa sổ Settings riêng, nav 11 trang, alias trang cũ, tìm bỏ dấu 30 mục, nhảy + flash, Esc đóng.
- `registry.rs` (logic thuần): `win_env()`, `visible_pages`, `lock_of` (dùng `core_vm::settings::page_lock` / `page_visible`), `load_page` (alias + `reminders`, trang ẩn thì về General), `hit_visible`, `first_hit`, `FLASH_MS` lấy từ `core_vm::settings::flash`.
- `frame.rs`: nút bật / tắt thông báo toàn app ở header (SET-008); trang bị khoá hiện empty state + nút "Mở Chung" (SET-007); nhớ trang cuối vào pref `ccm.settings.page` (SET-002); card Preview "Dùng bản web cho" 1 switch mỗi route native, chỉ hiện ở build debug (SET-009).
- `search.rs`: hit trên trang bị khoá bị lọc; Enter trong ô tìm nhảy hit đầu (`jump_first`) + flash dùng `FLASH_MS` (1400 ms).
- `vm/route_gate.rs`: `NATIVE_ROUTES`, `renderer(route, force_web, gate)` (bảng chân trị), `set_force_web`, `sanitize_force_web`; pref `ccm.native.forceWeb` (sanitize khi load).
- Alias thêm cho khớp mac: `help` thành `about`, `phone` thành `remote`.
- i18n en + vi (`i18n/p10`): `v117set.lock.*` (lấy nguyên văn bản web), `set.preview.*`.
- `Command::Settings` mở trang cuối thay vì luôn General.

## File
- Mới: `apps/win/src/features/settings/{registry,frame}.rs`, `apps/win/src/vm/route_gate.rs`, `apps/win/tests/settings_frame.rs`
- Sửa: `features/settings/{mod,view,pages,search}.rs`, `vm/{mod,prefs,settings_reg}.rs`, `app/root_ops.rs`, `i18n/p10/{en,vi}.json`
- `.code_index/win-tools.md`, `.code_index/_meta.md` (2 dòng cũ chuyển sang `archive/_meta-2026-12.md`)

## Test
- `cargo test --locked -j 3` trong `apps/win` (chạy được trên Mac): xanh, 669 lib + toàn bộ tests/ (mới: `registry` 5 test, `route_gate` 2 test, `tests/settings_frame.rs` 3 test GPUI: khoá + search bỏ trang khoá, Enter nhảy + flash hết sau `FLASH_MS`, nhớ trang cuối + giá trị lạ về General).
- `cargo clippy --locked -j 3 --all-targets -- -D warnings`: sạch (chỉ cảnh báo deprecated có sẵn ở host-core).
- `node scripts/lint-feedback.mjs`: 0 vi phạm. `node scripts/lint-test-ids.mjs`: 0 lỗi. `node scripts/index-check.mjs`: ok 123 file.

## Lệch / treo
- `settings-pages`, `settings-search`: chưa có file scenario trong `apps/e2e-native/scenarios` (ngoài phạm vi). Id đã lộ ra: `settings-page-<id>`, `settings-search` (ô tìm), `set-hit-<i>`, `settings-notifications`, `settings-locked-open`, `kit.empty.settings-locked`, `settings-force-web-<route>`.
- Danh sách `NATIVE_ROUTES` là tạm (12 route): `apps/web-host/routes.json` chưa tồn tại. Cần đồng bộ khi file đó có.
- `core-vm::router` chưa có, nên `renderer` đặt tạm ở `vm/route_gate.rs`; chưa có chỗ nào trong app thật gọi `renderer` (chưa có WebSlot), switch mới chỉ lưu pref.
- Index tìm của win vẫn là 30 mục `vm/settings_reg.rs`, chưa chuyển sang ~190 mục của `core_vm::settings::entries` (các trang win chưa có đủ hàng để flash). `flash_folds` chưa dùng vì trang win chưa có phần gập.
- Mac `github` thành `accounts`, còn core-vm / spec và win là `integrations`: để nguyên theo spec, mac cần xem lại.
- Chưa có ảnh native để duyệt (C32), chưa chụp màn hình.
- `env` hiện là `win_env()` cố định; nối với khả năng thật của host (remote, adb) để sau.

## SET-001..SET-010
| ID | Trạng thái |
|---|---|
| SET-001 | Có sẵn: cửa sổ riêng 1040 x 760 (Q10.2 chọn cửa sổ riêng), nav trái |
| SET-002 | Xong: 11 trang, alias, nhớ trang cuối `ccm.settings.page` |
| SET-003 | Xong phần logic + khoá / ẩn theo env (test); env cố định |
| SET-004 | Xong: tìm bỏ dấu, Enter nhảy hit đầu, lọc trang khoá |
| SET-005 | Xong: flash `FLASH_MS`, hết đúng hạn (test) |
| SET-006 | Có sẵn: Esc đóng; focus trap / trả focus chưa kiểm |
| SET-007 | Xong: `locked_view` + nút mở trang đích |
| SET-008 | Xong: switch ở header |
| SET-009 | Xong phần UI + pref + bảng chân trị; chưa nối router thật |
| SET-010 | Một phần: id `kit.*` cho các control mới; `settings.field.<pref>` cho toàn bộ trang để WP trang (P10.4+) |
