# host-core update (WP-10.6 win, WP-10.8 mac): updater native

## Đường vào
`host-core::update::call` (`update.env`, `update.prepare`, `update.restart`, `update.open`, `update.reveal`) nối từ `core-desk/src/update` qua `HostLink`. `update.env` trả thêm `feed` + `channel` khi build là Preview / Stable; `Lazy::core` (`core-desk/src/update/mod.rs`) lấy `feed` đó trừ khi có `CCM_UPDATE_FEED`.

## File chính
| File | Việc |
|---|---|
| `host-core/src/update.rs` | giữ nguyên `Prepared`, `launch`, `restart` (backup `pre-update`, `pending`, `shutdown`); thêm `prepare_channel(data_dir, p, channel, current)` (luôn qua `native_prepare_check`, `prepare_file` của Tauri đã bỏ), `preview_name_ok`, `feed_url`, `env_for`; `mac_script` = `plan::render_sh(mac_apply_plan(..))` |
| `host-core/src/update/verify.rs` | minisign (định dạng khoá / chữ ký của cargo-packager): `parse_pubkey`, `parse_signature`, `verify_bytes`, `verify_file` (`ED` blake2b prehash stream, `Ed` đọc cả file max 512 MiB), global signature trusted comment, `sha256_file`, `normalize_sha`, `verify_and_stage` (sha trước, rồi chữ ký), `stage_sha_only`, `verify_package(key: Option, ..)` (có khoá: chữ ký + sha; không khoá: chỉ sha), `choose_key`, `pubkey_for` |
| `host-core/src/update/feed.rs` | `parse_feed` (`latest.json`: `version`, `minOs` chuỗi hoặc `{windows,macos}`, `pubDate` / `pub_date`, `rollback`, `platforms.<key>`: `signature` tuỳ chọn, `sha256` qua `normalize_sha`), `platform_key`, `expected_name`, `os_version_ok`, `select(feed, Query{signed})` -> `Selection`, `check_downloaded_name` |
| `host-core/src/update/plan.rs` | `Step` (Attach, WaitExit, RemoveAll, ReplaceBundle, StripQuarantine, Detach, Open, RunInstaller), `Runner` trait (`exec`, `find_app`), `run_plan`, `mac_prepare`, `mac_apply_plan`, `win_plan`, `render_sh`, `SysRunner` (chạy thật) |
| `host-core/src/update/error.rs` | `UpdateError` + `code()` (mã lỗi UI: `signature`, `digest`, `no-digest`, `asset-name`, `no-key`, `min-os`, `channel`, `feed`, `download`, `install`) |
| `host-core/src/update/native_tests.rs` | test chữ ký / sha / kênh / minOs / plan bằng `Fake` runner (không hdiutil / ditto / installer thật) |
| `host-core/src/update/sha_only_tests.rs` | test chế độ chỉ sha (không khoá) và có khoá qua `native_prepare_check(.., key)`, feed không chữ ký, `update.env.signed` |
| `core-desk/src/update/native.rs` | `is_native_feed`, `platform_key(assetKind, arch)`, `parse_native`, `fetch_native` (feed `feed-*/latest.json` hoặc local `http://127.0.0.1/.../latest.json` khi `CCM_UPDATE_FEED`), chuyển 1 mục platform thành `FeedRelease` + `FeedAsset{signature, sha256}` (`digest_hex` nhận cả `sha256:`) |

## Bất biến
- Chỉ nhận chữ ký `ED`; trusted comment `file:<tên>` phải khớp tên asset kỳ vọng; version phải mới hơn bản đang chạy; gói được copy sang staging 0600 trong 1 lần đọc (sha256 + blake2) rồi cài từ staging; thay app bằng `.ccm-old` rollback; URL tải native chỉ `github.com/JLSoft-Together/Orrery/releases/download/...` + hop `*.githubusercontent.com` (2 host); max 512 MiB; `CCM_UPDATE_FEED` chỉ ở debug; khoá release chỉ theo kênh.
- Quyết định 23/12: kênh **có** khoá compile vào thì phải **cả** chữ ký **và** sha256 đúng (feed thiếu `signature` vẫn từ chối `signature`, không hạ cấp). Kênh **không** có khoá thì nhận chỉ bằng sha256 (như updater 4.1.1). Thiếu / sai sha256 luôn từ chối (`no-digest`, `digest`). Kiểm ở host (`native_prepare_check`, khoá = `pubkey_for(channel).ok()`) trước khi attach dmg / chạy installer, không tin kiểm của core-desk.
- Sha kỳ vọng chỉ lấy từ request `update.prepare.sha256` = `FeedAsset.sha256` của feed (`latest.json`) hoặc `digest` của GitHub asset; không bao giờ tính từ file đã tải. Hash file chỉ để so (core-desk `download_asset`, rồi host lúc copy staging).
- `update.env` thêm `signed` (bool, có khoá kênh); core-desk `Cfg.signed` (thiếu field = `true`) chỉ báo `signature` lúc check khi `signed`; host vẫn là chốt chặn.
- Khoá: `ORRERY_UPDATER_PUBKEY_PREVIEW` / `_STABLE` (rồi `ORRERY_UPDATER_PUBKEY` của build kênh đó) lúc compile (`option_env!`); debug build đọc thêm env lúc chạy. Preview không bao giờ dùng khoá Stable và ngược lại (key id lệch thì `KeyMismatch`).
- Tên file phải đúng `Orrery[_Preview]_Setup_<v>.exe` / `Orrery[_Preview]_<v>_<arm64|x64>.dmg` của kênh + version + arch máy; dmg phải chứa đúng `Channel::bundle_dir()` (Preview không đè bản chính).
- `update_name_ok` (bộ lọc 4.x) vẫn từ chối tên Preview; Preview chỉ vào qua `preview_name_ok` khi `channel == Preview`.
- Feed không có `size` thì `size = 0` = chưa biết: `download_asset` bỏ kiểm tổng, chặn max 1 GiB, vẫn kiểm sha256.
- Không log khoá / URL; `UpdateError` chỉ mang mã.
- Không thêm crate `cargo-packager-updater` (kéo reqwest + tauri-utils, không có trong `Cargo.lock`): tự kiểm minisign bằng `ring` + `blake2` (chỉ thêm `blake2 = "0.10"`, đã có trong lock).

## Liên kết
`dist-native.md` (tên asset, khoá, mảnh feed), `.planning/native-ui/SPEC-10-release-migration.md` 5.2 / 5.3 / 5.4, báo cáo `.planning/native-ui/wp/WP-10.6-10.8-rust-report.md`.
