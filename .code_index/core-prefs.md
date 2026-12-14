# core-prefs: prefs store `ccm.*` (WP-02.5, P1)

Một nguồn thật cho prefs web: `<data dir>/prefs.json`. localStorage của webview Tauri chỉ là bản sao do init script đặt. Spec: SPEC-02 mục C1 đến C7, SPEC-09 mục 7.2.

## File

| File | Nội dung |
|---|---|
| `apps/core/crates/core-prefs/src/doc.rs` | `Doc` (format, version, rev, updatedAt, imported, values, revs, tombstones, `extra` giữ field lạ), giới hạn `MAX_KEYS` 5000 / `MAX_TOTAL` 32 MB / `MAX_VALUE` 4 MB, `check_key` (chỉ `ccm.`, bỏ `PAGE_MARKER`, chặn tên giống secret trừ `ccm.backup.tokenReminder`, `ccm.secretGuard`), `check_set` |
| `apps/core/crates/core-prefs/src/ops.rs` | Hàm thuần trên `Doc`: `apply`, `import` (`First` / `Merge{newer:false}` / `Replace`), `merge_newer` (theo rev từng key), `gc_tombstones` |
| `apps/core/crates/core-prefs/src/file.rs` | `load` (Main / Backup / Missing / Corrupt / Foreign / Unreadable), `write_atomic` (tmp + fsync + rename, bản cũ thành `.bak`), backup import `backups/prefs-import-<ms>.json` giữ 3 bản |
| `apps/core/crates/core-prefs/src/store/mod.rs` | `Prefs`: `open`, `get`, `get_as`, `apply` -> `Applied {rev, revs, rejected}`, `import`, `merge_newer`, `snapshot`, `boot_value`, `subscribe`, `flush`, `flush_on_panic`, `mode` (`serve` / `import`) |
| `apps/core/crates/core-prefs/src/key.rs` | `PrefKey<T>`: `json`, `text`, `flag` (decoder bắt chước `read` của store TS) |
| `apps/core/crates/core-prefs/src/time.rs` | ISO ms không cần chrono |
| `apps/core/crates/core-prefs/src/migrate.rs` | `migrate_with(doc, renames, dropped, to)` thuần; `migrate_v1_to_v2` bảng rỗng tới P12 (C7), đổi tên không đè key đích |
| `apps/core/crates/core-prefs/tests/{ops,store,file,fixture,kill}.rs`, `tests/fixtures/keys.txt` | test hành vi; fixture 195 key lấy từ literal `ccm.*` của web (`node scripts/prefs-keys.mjs --check` / `--write-fixture`) |
| `apps/shell/src/prefs.rs` | vỏ Tauri: kênh `ccm:prefs-apply` / `ccm:prefs-import`, event `ccm:prefs-changed`, thread gom ghi 250 ms, panic hook |
| `apps/shell/shim/prefs.ts` | vá `Storage.prototype.setItem/removeItem/clear` cho key `ccm.`, boot serve / import, `ccm-shell.prefsRevs` |
| `apps/shell/e2e/prefs.cjs` | E2E CDP: setItem tới `prefs.json`, tombstone, xoá localStorage rồi mở lại đủ key, kill -9 ở 50 / 150 / 240 ms |
| `scripts/prefs-keys.mjs` | đếm key web, bảng key có bản Rust (`MIRRORS`), kiểm fixture |

## Bất biến

- `core-prefs` chỉ dep `serde`, `serde_json`; không tạo thread (timer gom ghi do vỏ cấp), `layer-rules` kiểm.
- Đọc lỗi không bao giờ ghi đè: file không đọc được (quyền, là thư mục) hoặc format lạ / version lớn hơn thì `read_only`, ghi chỉ trong RAM; file lạ được chép `prefs.json.foreign-<ms>`.
- Parse lỗi: đổi tên `prefs.json.corrupt-<ms>`, mở bản mới hơn giữa `prefs.json.tmp` và `.bak`; không có thì rỗng + `mode = import`. Đổi tên thất bại thì `read_only`.
- Crash giữa 2 lần rename (`prefs.json` đã thành `.bak`, tmp chưa thành `prefs.json`): lúc mở chọn bản rev cao hơn giữa tmp và `.bak`.
- `rev` của file tăng 1 mỗi lô `apply` / `import` có đổi; `revs[key]` = rev lúc key đổi (cả tombstone). Ghi trùng giá trị không tăng rev.
- `merge_newer` chỉ nhận key khi rev page > `revs[key]` của file (`newer_merge_does_not_override_newer_native_key`).
- `Merge{newer:false}` không làm sống lại tombstone; `First` chạy 1 lần (sau đó coi như `Merge`), ghi backup trước lần ghi đầu, flush ngay.
- Tombstone chỉ dọn khi cũ hơn 180 ngày, `imported.at` cũ hơn 180 ngày và vỏ báo 4.2.x không còn trong feed (`legacy_feed_live = false`); dọn thì xoá cả `revs[key]`.
- `flush` lấy bytes dưới khoá state rồi ghi dưới khoá `written` riêng; bản rev thấp hơn bản đã ghi bị bỏ. `flush_on_panic` dùng `try_lock` max 200 ms, không lấy được thì trả `Busy`, không chờ vô hạn; khoá poisoned vẫn ghi.
- Subscriber được gọi sau khi nhả khoá.
- Không log giá trị, chỉ tên key bị từ chối.

## Khôi phục backup và key bị từ chối (WP-02.5 phần cuối)

- Khôi phục: `core-desk/src/backup/mod.rs::restore_local` gọi host `backup.restoreLocal {sets, removes}`; vỏ `apps/shell/src/prefs.rs::restore` ghi `Prefs::apply` (Set + Remove) rồi `flush` đồng bộ, phát `ccm:prefs-changed`. `removes` = `format::stale_local`: key đang có, thuộc section đã chọn, không có trong backup, giá trị <= 2 MB (backup không chở được key lớn hơn nên không xoá). Không dùng `ImportMode::Replace` toàn store vì sẽ tombstone mọi key của section không chọn.
- Host trả `{ok:false}` (prefs chỉ đọc, flush lỗi, dev không có vỏ) thì kết quả giữ `local` cũ và page ghi localStorage như 4.1; có lưu thì kết quả `{local:{}, stored:true}` và `BackupSettings.vue` bỏ `writeLocal`.
- Key bị từ chối vì `TooBig` / `TooMany` / `TotalTooBig`: vỏ giữ `HELD` (xoá khi key được ghi lại thành công) và `NOTICED` (toast 1 lần mỗi tiến trình); reply `ccm:prefs-apply` / `ccm:prefs-import` thêm `held`, `notice`. Shim đặt `window.__ccmPrefsHeld` + event `ccm-prefs-held`; web `features/resources/lib/prefsHeld.ts::watchPrefsHeld`, toast ở `app/composables/useAppToasts.ts`, dòng Chẩn đoán `prefs` ở `useDiagnosticsReport.ts`.
- `backup.readLocal` (`prefs::local_snapshot`) ghép giá trị của key trong `HELD` đọc từ localStorage của page; `format.rs` vẫn bỏ giá trị > 2 MB (`MAX_LOCAL_CHARS`, có từ v74).
- Mã hoá ngược: `core-prefs/tests/roundtrip.rs` ghi golden `tests/fixtures/roundtrip/{prefs.json,expected.json}` (`CORE_PREFS_GOLDEN=write` để sinh lại); vitest `apps/web/src/app/prefsRoundTrip.test.ts` đọc bằng `startTheme`, `legacyRows` / `readLegacy`, `readReminder`, `readMru`. `PrefKey` thật trong code sản phẩm chưa có (P2 thêm thì thêm vào test này).

## Chưa làm

- E2E CDP "khôi phục backup rồi relaunch đủ key" (cần build app debug).
- `file::upgrade` chưa gọi `migrate_v1_to_v2` (chưa có schema 2, P12); version lớn hơn thì chỉ đọc.
