# DROP-TAURI-WEB: xoá `apps/shell` (Tauri) và `apps/web` (Vue)

Chủ nhân 18/12: "xoá luôn, git vẫn giữ lịch sử, build hoàn toàn bằng native gpui, không maintain bản cũ". Bản đồ phụ thuộc đã dò (bên dưới). Mục tiêu: xoá 2 thư mục, mọi thứ còn lại build / test xanh, docs đúng kiến trúc mới.

## Phải dời trước khi xoá

1. Nguồn version: `apps/shell/package.json` `version` (4.1.1) -> file version chung đã có (xem `version.json` mà `scripts/version.mjs` đọc; trường `source`). Sửa `scripts/version.mjs:7`, `version.test.mjs`, `scripts/dist-native.mjs` (`readSource`), `apps/android/tool/sync-version.mjs:10`, `.github/workflows/desktop.yml` (kiểm version / tag / cache).
2. APK staging `apps/shell/resources/apk/{orrery-remote.apk,version.txt}` -> `resources/apk/` ở gốc repo (giữ kiểu ignore như cũ cho `.apk`); sửa `scripts/dist-native.mjs:16, :206, :313-316` và nơi ghi vào đó (tìm bằng rg).
3. `scripts/gen-fonts-native.mjs:263` chép `apps/web/public/fonts-LICENSES.txt`: chuyển file license sang chỗ native đang dùng (hoặc `assets/fonts-LICENSES.txt`), sửa script.

## Xoá / sửa

- `git rm -r apps/shell apps/web`. Giữ `packages/{shared,mist-tokens,habblaud}` (pwa dùng shared, shared dùng habblaud).
- Script chỉ phục vụ Tauri / web: xoá `scripts/{dist-tauri*,gen-desk-shim*,web-move*,ui-shots*,measure*,gen-tray-icons.py}`, `scripts/ui-shots/`. Generator đọc web làm nguồn (`golden-export`, `i18n-export`, `tokens-export`, `prefs-keys`, `gen-file-icons`, `make-icon`): native đã có nguồn riêng (i18n `apps/win/i18n/*.json`, token Rust) nên xoá script, trừ khi native còn gọi (`make-icon` sinh icon app native thì đổi đích, bỏ phần ghi vào web). Ghi rõ trong report.
- Sửa: `scripts/qa-fast.mjs` (bỏ nhánh web / shell / vite), `scripts/instance-matrix.mjs:102`, `scripts/e2e-baseline.mjs`, `scripts/e2e-coverage.mjs` (bỏ `apps/shell/e2e`), `scripts/qa-native-map.json` + test, `.gitattributes`, `.gitignore` (bỏ dòng shell / web).
- `package.json`: bỏ script `dev`, `build`, `shell:dev`, `dist:win`, `dist:mac`, `dist`, `shots` và script khác trỏ web / shell; giữ `test`, `typecheck`, `qa`, `dist:native`... Chạy `npm install` để sinh lại `package-lock.json` (không đổi version package khác; nếu npm đổi lung tung thì báo).
- `.github/workflows/desktop.yml`: bỏ ma trận Tauri, giữ job native.
- Rust core (đỏ nếu không sửa): `layer-rules` (`tests/edges.rs`, `tests/support/check.rs`, `rules.rs:77`: bỏ luật / cạnh `apps/shell`), `host-core/tests/actions.rs` (bỏ phần so với shell / web, giữ phần còn nghĩa), `ui-api/tests/inventory.rs:12` (shim), `core-http/tests/tap.rs:182`, `core-vm/tests/fonts_web_parity.rs` (xoá nếu chỉ so với web). `core-serve/src/config.rs:98` + `core-http/src/bin/http-serve.rs:18`: bỏ mặc định `apps/web/dist` (không có dist thì không phục vụ UI web; giữ trang "not built" hoặc bỏ hẳn phục vụ tĩnh nếu không ai dùng: tra phone / share link trước, ghi lý do).
- Docs: `CLAUDE.md` (Commands, Architecture, Hard rules nói về vue-i18n / Tailwind / theme web: viết lại cho native: `apps/win` GPUI, `apps/mac` SwiftUI, i18n `apps/win/i18n`, token `ui/tokens`), `README.md`, `docs/env.md`, `docs/remote-integration.md:40` (nguồn version APK), các doc khác có nhắc thì sửa câu hiện hành, không sửa tài liệu lịch sử (`docs/superpowers/plans`, `docs/design`, `features-history.md`).
- `.code_index`: xoá file `web-*.md`, `shell*.md` không còn code; sửa `lookup.md`, `README.md`, `_meta.md` (1 dòng); `scripts/jin-scripts.json` bỏ mục `web-move`, `ui-shots`. Chạy `node scripts/index-check.mjs` 0 lỗi.

## Kiểm (số thật trong report)

- `apps/core`: `cargo test --locked -j 4 --workspace` (PowerShell hoặc `bash .jin/logs/wc.sh`), clippy `--workspace --all-targets -- -D warnings`.
- `apps/win`: `cargo test --locked -j 4` (cả bộ; `perf_orbit` đỏ do tải thì chạy riêng), clippy.
- `npm test`, `npm run typecheck` ở gốc (pwa, packages, scripts). `node --test scripts/*.test.mjs` nếu có.
- `rg -n "apps/shell|apps/web|@ccm/web" --glob '!docs/superpowers/**' --glob '!docs/design/**' --glob '!**/archive/**' --glob '!.planning/**'` chỉ còn chỗ lịch sử có lý do.

Luật: không comment trong code; không git commit / push (main làm); `rg` không `grep -r`; tool nặng ≤ 80% CPU / RAM; không chạm app Orrery đang chạy, `%LOCALAPPDATA%\ccm`. Model: opus. Report: `wp/DROP-TAURI-WEB-report.md` (đã đổi, đã dời, test số thật, còn lại, commit message đề xuất).
