# CLEAN-TAURI-REST report (18/12/2026)

Brief: `CLEAN-TAURI-REST.md`. Chưa commit.

## Đã đổi

- `scripts/release-assets-check.mjs` + test: bỏ `BRIDGE_NSIS`, `BRIDGE_DMG`, picker `v4.2.N`, mọi kiểm asset cầu. Luật mới: asset nào khớp regex 4.x là lỗi (cả stable lẫn preview); picker v4.0.0 / v4.1.0 phải không chọn được gì; HEAD phải ra `Orrery_Setup_<v>.exe` / `Orrery_<v>_<arch>.dmg`. Test viết lại 4 ca (stable, thiếu installer, asset kiểu 4.x, preview).
- `.github/workflows/release.yml`: bỏ input `bridge_tag` và bước tải asset cầu; mô tả `make_latest` bỏ nhắc 45 ngày 4.2.x.
- `host-core`: bỏ `Channel::Tauri` (`ALL` còn 2 kênh, `parse("tauri")` = None, `from_build("tauri")` rơi về Stable), bỏ `Channel::is_native`, `feed()` trả `&'static str`, `update::feed_url` trả `String`, `env_for` luôn thêm `feed`, bỏ `update::prepare_file` (đường Tauri), `prepare_channel` luôn qua `native_prepare_check` và `expected_bundle = Some`, `feed::asset_stem` trả `&'static str`, bỏ nhánh `Tauri` ở `verify::choose_key` và `feed::select`. Test cập nhật (channel, update/tests, native_tests). Không đổi API mà `apps/win`, `apps/mac`, `ui-api`, `ffi-swift` dùng (rg không thấy ai gọi các hàm đã đổi); không sửa `apps/win/src`.
- Docs: `.code_index/{dist-native,host-core-update,host-core-native,host-core}.md`, `docs/remote-integration.md`, `docs/orrery-remote.md`.

## rg tauri còn lại và lý do

- `core-instance/src/compat/**`, `host-core/src/instance.rs`, `apps/win/src/boot/{tauri_compat,single*,first_run}.rs`, tests `boot`, `firstrun19`, `data_release`, `os_links`, `window_*`: nhận diện / giữ mutex + socket single-instance của Tauri 4.x đang chạy, nhập dữ liệu lần đầu. Giữ.
- `apps/win/nsis/**`, `scripts/dist-native*.test.mjs`, `docs/qa/native/win-install-checklist.md`, `sandbox/*.ps1`: hooks NSIS nhận bản Tauri để gỡ. Giữ.
- `host-core` `shell-init-tauri` (agent_env shim + tests): tên thư mục trên đĩa của máy đã dùng, đổi sẽ bỏ rơi init cũ. Giữ.
- `layer-rules` (`tauri*`, `tauri::`): luật cấm crate lõi phụ thuộc Tauri. Giữ.
- `core-vm/src/update/changelog_data.rs`, golden, `docs/qa/native/gates*`, `gates.json` (`cargo-tree-tauri` expectFail), `docs/perf/4.0.0-tauri-darwin.json`, e2e baseline CSV, `spikes/**`, `.gitignore` spikes, `bug_pool`, `.code_index/archive`, `_meta.md`: lịch sử / bằng chứng / spec cố định.
- `apps/e2e-native/perf/soak.mjs` (target `tauri` = baseline 4.1), `docs/env.md` `CCM_SHELL_WEBVIEW_DIR` (tên giữ từ Tauri), `docs/mac-signing.md`, `README.md`, `CLAUDE.md`: câu giải thích lịch sử.
- `host-core` tên test (`the_globals_keep_the_tauri_shape`, plist `tauri_plugin_layout`) và `update_name_ok` còn nhận tên asset 4.x: không còn đường dùng nhưng đổi là ngoài lợi ích; native_prepare_check vẫn kiểm tên nghiêm.

Cố ý chưa đụng (ngoài phạm vi brief): `scripts/instance-matrix.mjs` còn build `4.2.N` (ma trận G3 đến G12, cần chủ nhân quyết); `host-core` `Bridge { tag, version }` / `Blocker.asset_url` trong nhập dữ liệu (đường nhập cũ, phải giữ).

## Test số thật

| Lệnh | Kết quả |
|---|---|
| `apps/core`: `cargo test --locked -j 2 -p host-core` | exit 0, 8 suite, 1281 pass, 0 fail |
| `apps/core`: `cargo clippy --locked -j 2 -p host-core --all-targets -- -D warnings` | exit 0, sạch |
| `node --test scripts/release-assets-check.test.mjs scripts/version.test.mjs` | 27 test, 27 pass |
| `node scripts/index-check.mjs` | 1 lỗi có sẵn, không do gói này: `.code_index/win-shell.md` `root_view.rs::PALETTE_TOP` (vùng G5/FIX13) |

ui-api, ffi-swift không chạm nên không chạy lại.

## Commit message đề xuất

```
chore: drop the 4.2.N bridge asset and Channel::Tauri

- release-assets-check and release.yml no longer need bridge assets
  (4.x machines move to native through the in-place installer)
- host-core: remove Channel::Tauri, prepare_file and the Tauri-only
  update branches; feed and asset stem are now total
- docs and code_index follow
```

## File

`scripts/release-assets-check.mjs`, `scripts/release-assets-check.test.mjs`, `.github/workflows/release.yml`, `apps/core/crates/host-core/src/{channel.rs,channel/tests.rs,update.rs,update/tests.rs,update/feed.rs,update/verify.rs,update/native_tests.rs}`, `.code_index/{dist-native,host-core-update,host-core-native,host-core}.md`, `docs/remote-integration.md`, `docs/orrery-remote.md`. Script tạm `.jin/ctr1.cjs`, `ctr2.cjs`, `ctr3.cjs` (xoá được).
