# DROP-TAURI-WEB report (18/12/2026)

Brief: `DROP-TAURI-WEB.md`. Đã xoá `apps/shell` (248 file track) và `apps/web` (4694 file track) bằng `git rm -r`, rồi xoá phần build còn trên đĩa (target, gen, dist, node_modules, .vitest; 9765 file, không có junction: kiểm bằng `Get-ChildItem -Attributes ReparsePoint` = 0). Chưa commit.

## Đã dời

| Thứ | Từ | Sang |
|---|---|---|
| Nguồn version | `apps/shell/package.json` `version` | trường `source` của `apps/core/version.json` (`scripts/version.mjs` `SOURCE_FILE`, `readSource`); `version --write` ghi lại đúng `source` cũ nên vòng ghi / đọc ổn định |
| Code APK phone (version code, pubspec, version.properties, apksigner, stageApk, daemonKit, jobs) | `scripts/dist-tauri.mjs` (+ test) | `scripts/phone-apk.mjs` + `scripts/phone-apk.test.mjs` (`git mv`, bỏ phần Tauri: TARGETS, sidecar, bundle, codesign Tauri, main) |
| Thư mục stage APK | `apps/shell/resources/apk/` | `resources/apk/` ở gốc (`.gitkeep` `git mv`; `.gitignore` `resources/apk/*.apk`, `resources/apk/version.txt`; file stage cục bộ đã chuyển theo) |
| License font | `apps/web/public/fonts-LICENSES.txt` | dùng luôn `assets/fonts/LICENSES.txt` (đã có, giống hệt từng byte); `gen-fonts-native.mjs` bỏ bước chép |
| Bless golden | `scripts/golden-export.mjs --check / --accept` | `scripts/golden-check.mjs` (mặc định kiểm `golden.lock`; `--accept <module> --reason "..."` khoá lại module sửa tay, ghi `CHANGES.tsv`) |

Người dùng nguồn version đã đổi theo: `apps/android/tool/sync-version.mjs`, `scripts/remote-apk.mjs`, `scripts/dist-native.mjs`, `.github/workflows/desktop.yml` (lấy `require('./apps/core/version.json').source`).

## Đã xoá

- `apps/shell`, `apps/web`, `.gitattributes` gốc (chỉ có 1 dòng cho fixture web).
- Script chỉ phục vụ Tauri / web: `dist.mjs`, `gen-desk-shim.mjs`, `web-move.mjs` + test, `ui-shots.mjs` + `scripts/ui-shots/`, `measure.mjs`, `gen-tray-icons.py`, `scripts/perf/` (đo Vite web), `e2e-baseline.mjs` + test + `lib/e2e-baseline-win.mjs` (chạy script `apps/shell/e2e`, không còn gì để chạy; CSV baseline 4.1 giữ trong `docs/qa/native`).
- Generator đọc web làm nguồn: `golden-export.mjs`, `i18n-export.mjs`, `tokens-export.mjs` + test, `tokens-verify.mjs`, `prefs-keys.mjs`, `gen-file-icons.mjs`, `gen-fonts.mjs`, cùng lib chỉ chúng dùng (`cdp-probe`, `css-color`, `css-engine`, `token-chrome`, `token-keys`, `token-schema`). Output của chúng đã commit và giờ là nguồn cố định: golden JSON `core-vm/tests/golden` + `golden.lock`, i18n `ui-base/i18n`, `packages/mist-tokens/dist/themes.json` (đầu vào của `gen-theme-native.mjs`), fixture `core-prefs`.
- `make-icon.mjs`: giữ, chỉ bỏ phần ghi icon PWA vào `apps/web/public` (native không gọi script này; nó ghi `scripts/assets`).
- Rust: `core-vm/tests/fonts_web_parity.rs` (chỉ so với `fonts.ts` web); generator golden `term-core/tests/golden/{export,export_marks,export_menu}.mts`, `term-core/tests/fixtures/links/gen-golden.mts` (import TS web; JSON golden giữ).
- `.code_index`: 25 file (`web-*.md` 16, `shell*.md` 6, `lookup-web.md`, `tokens-export.md`).

## Đã sửa

- Rust test: `layer-rules` (bỏ luật / manifest / lock `apps/shell`; `shell_depends_on_host_core_by_path` thành `win_depends_on_host_core_by_path`; kiểm instance-file quét `apps/win/src`); `host-core/tests/actions.rs` (bỏ `all_matches_page_handlers` so với `handleOrrery` web, remote / telegram đọc thẳng host-core); `ui-api/tests/inventory.rs` (bỏ so với shim, giữ khoá `Registry::standard().len() == 452`); `core-http/tests/tap.rs` (quét `apps/win/src` thay `apps/shell/src`); `ui-base/tests/i18n_catalog.rs` (bỏ so với snapshot key web, giữ parity 8452 x 2 + placeholder).
- Phục vụ UI web tĩnh: `core-serve` và `http-serve` không còn mặc định `apps/web/dist`; `CCM_WEB_DIST` không đặt = path rỗng, `static_files::serve` trả 404 `Web UI not bundled` ngay, không đụng đĩa (tránh `absolute("")` thành thư mục hiện tại). `host-core::config::pick_web_dist` trả `Option`, chỉ đặt `CCM_WEB_DIST` khi có env hoặc resource `web/index.html`. Lý do giữ đường phục vụ tĩnh thay vì bỏ hẳn: phone dùng relay / remote host, link share `/app/g#...` sinh từ URL relay (`host-core/src/remote/guest_ops.rs`), không ai dùng UI tĩnh của core nữa, nhưng bỏ hẳn kéo theo sửa `core-http::Config` và hàng chục test; trang 404 là thay đổi nhỏ nhất. Test mới: `no_web_dist_answers_404_without_reading_the_disk`, assert mặc định rỗng trong `core-serve` config test.
- Script: `qa-fast.mjs` (bỏ E2E Tauri + map E2E, nhánh shell / vite / ui-shots / i18n-export; workspace typecheck giờ `@ccm/pwa` + `@ccm/shared`), `qa-native-map.{mjs,json}` + test (golden-check thay golden-export, bỏ `apps/web/src/golden`), `instance-matrix.mjs` (bỏ `apps/shell/src`), `e2e-coverage.mjs` (danh sách script cũ lấy từ bảng 1 của `docs/qa/native/e2e-map.md`, vẫn 130 script / 130 dòng, 0 lỗi như trước), `jin-scripts.json` (bỏ `web-move`, `ui-shots`, `i18n-export`), `qa-remote.mjs`, `demo-fixture.mjs`, `apps/android/tool/build.mjs` (thông báo trỏ script còn tồn tại).
- `package.json`: bỏ `dev`, `build`, `shots`, `shell:dev`, `dist`, `dist:win`, `dist:mac` và devDependency `concurrently` (chỉ `dev` dùng). `apps/pwa/package.json`: thêm devDependency `@types/qrcode` `1.5.5` (trước đó hoist nhờ `apps/web`, thiếu thì `vue-tsc` pwa lỗi TS7016). `package-lock.json`: `npm install` bỏ 194 mục, 0 mục đổi version, 0 mục mới ngoài `@types/qrcode` (cùng version cũ); npm để lại 2 mục `extraneous` `apps/web`, `apps/shell` trong lock, đã xoá tay rồi `npm install` lại báo "up to date".
- `.github/workflows/desktop.yml`: bỏ job `build` (ma trận Tauri) và `publish` (chỉ đăng file Tauri), trigger tag còn `preview-v*` (tag `v*` chỉ chạy 2 job đã bỏ), job `native` lấy version APK từ `apps/core/version.json`.
- `docs/qa/native/gates.json`: bỏ `cargo-shell`; `i18n-parity`, `contrast` chạy `cargo test -p ui-base` thay `npm test -w @ccm/web`; `golden-check` dùng script mới.
- Docs: `CLAUDE.md` (Commands, Architecture, Hard rules viết lại cho native; 7.5 KB vẫn đạt index-check), `README.md` (giới thiệu 5.0 native, build từ source, license font), `docs/env.md` (mục host native thay vỏ Tauri, `CCM_WEB_DIST` mới, bỏ env E2E CDP, đường dẫn host-core), `docs/remote-integration.md` (gateway `host-core/src/remote/`, nguồn version APK, `remote_menu_of` của core-vm), `docs/core-principle.md`, `docs/orrery-remote.md`, `docs/codex-integration.md`, `docs/mac-signing.md` (cert tự ký chỉ còn ý nghĩa lịch sử, native đang ký ad-hoc), `docs/claude-code-integration.md` (build mac, code remote), `docs/qa/native/e2e-map.md`.
- `.code_index`: ~45 file sửa câu hiện hành (golden là spec cố định, bỏ đường dẫn shell / web), `README.md`, `lookup.md`, 1 dòng `_meta.md`. `node scripts/index-check.mjs`: `ok 137 file, 0 lỗi`.

## Test (số thật, Windows, 18/12/2026)

| Lệnh | Kết quả |
|---|---|
| `apps/core`: `cargo test --locked -j 4 --workspace` | exit 0, 241 suite, 4308 pass, 0 fail |
| `apps/core`: `cargo clippy --locked -j 4 --workspace --all-targets -- -D warnings` | exit 0 |
| `apps/win`: `cargo test --locked -j 4` | exit 0, 118 suite, 1871 pass, 0 fail (cả bộ, `perf_orbit` không đỏ) |
| `apps/win`: `cargo clippy --locked -j 4 --all-targets -- -D warnings` | exit 0 |
| `npm run typecheck` | exit 0 |
| `npm test` | pwa 55 file / 538 test pass, habblaud 39 file / 388 test pass; `@ccm/e2e-native` 3 / 3 fail `Cannot find module ...\lib` (script `node --test lib perf fixtures` truyền thư mục, Node 24 coi là module; có sẵn trước gói này, không đụng) |
| `node --test scripts/*.test.mjs` | 187 test, 178 pass, 9 fail. Cả 9 đều fail y hệt ở HEAD (chạy so sánh trong worktree tạm `0d4a10fa`: 224 test, 18 fail, 9 fail kia là test tokens-export đã xoá): dấu `\` Windows (external-paths, gate G0, lint-test-ids, native-arch-check, syntax-golden), `Sources/OrreryFFI` sinh lúc build mac, instance-matrix đếm 9 hàng win, parseArgs `noLag` |
| `node scripts/golden-check.mjs` | `golden lock ok: 221 modules` |
| `node scripts/gen-fonts-native.mjs --check` | `fonts ok: 19 families + 1 app, 26 files, 3.90 MB` |
| `node scripts/e2e-coverage.mjs` | 130 script cũ / 130 dòng map, 0 lỗi, 10 cảnh báo (giống trước) |
| `node scripts/index-check.mjs` | 0 lỗi |

## rg còn sót (có lý do)

`rg -n "apps/shell|apps/web|@ccm/web" --glob '!docs/superpowers/**' --glob '!docs/design/**' --glob '!**/archive/**' --glob '!.planning/**'`:

- Golden JSON `apps/core/crates/core-vm/tests/golden/**` (trường nguồn `apps/web/src/...`, diff thật trong case): spec cố định, sửa là đổi hash `golden.lock`.
- Chuỗi mẫu trong test / fixture, không phải đường dẫn thật: `term-core` fixture `link-rel-path`, `cases_b.rs`, `core-desk` (`memlint.rs`, `secrets_tests.rs`, `detect_tests.rs`), `core-transcript/src/chat/edits_tests.rs`, `apps/win/src/vm/secret_guard.rs`, `apps/mac/Sources/OrreryBridge/SampleScale.swift`, `apps/pwa/e2e/peer/src/data.rs`.
- Tài liệu lịch sử / theo mốc: `PLAN.md`, `docs/features-history.md`, `docs/qa/v*/**`, `docs/qa/native/gates/G0.md` (gate đã chạy trên Tauri 4.1), `spikes/**`, các mục có ngày của `docs/claude-code-integration.md` (thời Electron / web, vốn đã trỏ `apps/desktop` đã xoá từ trước).
- Office (chỉ có ở UI web, đi cùng `apps/web`): `docs/office-iso.md`, `docs/office-theme-packs.md`, `assets-src/office-*/**`, `packages/habblaud/UPSTREAM.md`. Giữ để làm lại trên native nếu cần.
- Cố ý: `docs/env.md` (ghi rõ không còn mặc định `apps/web/dist`), `docs/remote-integration.md` C6 (nút tạo token là của UI web 4.x, native chưa có).
- `.bug_feedback/**` (nhật ký bug cũ).

## Còn lại / cần chủ nhân biết

- Kênh `tauri` vẫn còn trong `scripts/version.mjs` `CHANNELS` và `.github/workflows/release.yml` (input `channel: tauri`); brief không yêu cầu, không còn job nào tạo artifact Tauri nên chọn `tauri` ở release sẽ không có file. Nên bỏ ở gói sau.
- `scripts/capture-term-menu.mjs` cần `@xterm/headless` (không có trong `node_modules`, cũng không do `apps/web` mang tới; dùng `XTERM_HEADLESS_DIR`), giữ nguyên.
- `docs/mac-signing.md`: cert tự ký chưa nối vào `dist-native` (mac đang ký ad-hoc), Keychain sẽ hỏi lại sau mỗi bản mac cho tới khi nối.
- File chưa track không phải của gói này: `.planning/native-ui/wp/ORCA-FIX13.md`; `.planning/native-ui/{DECISIONS,PROGRESS}.md` đã sửa từ trước.

## Commit message đề xuất

```
chore: drop the Tauri shell and Vue web UI, native GPUI / SwiftUI only

- git rm apps/shell and apps/web (history keeps them)
- version source moves to apps/core/version.json "source"; phone APK code
  moves from scripts/dist-tauri.mjs to scripts/phone-apk.mjs, staging to
  resources/apk/
- remove Tauri / web scripts and web-sourced generators; golden JSON,
  i18n, theme JSON and prefs fixtures are frozen specs, new
  scripts/golden-check.mjs re-locks a hand-edited golden module
- core: no apps/web/dist default, empty CCM_WEB_DIST answers 404 without
  touching the disk
- Rust tests: layer-rules, host-core actions, ui-api inventory, core-http
  tap, ui-base i18n no longer read apps/shell or apps/web
- qa-fast, qa-native-map, e2e-coverage, instance-matrix, package.json,
  desktop workflow, gates.json, CLAUDE.md, README, docs, .code_index
  follow the native-only layout; pwa gets its own @types/qrcode
```
