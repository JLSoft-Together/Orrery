# CLEAN-TAURI-REST: dọn nốt dấu vết Tauri sau DROP-TAURI-WEB và G2

Chủ nhân 18/12: bỏ hẳn Tauri, không maintain 4.x; "em tự quyết định". Quyết định main: máy 4.1.x lên native bằng bộ cài native (G2 cài đè tại chỗ), KHÔNG cần asset cầu 4.2.N.

1. `scripts/release-assets-check.mjs` (+ test) và `.github/workflows/release.yml`: bỏ yêu cầu asset cầu 4.2.N (`BRIDGE_NSIS`, `BRIDGE_DMG`, `bridge_tag`) cho kênh stable; giữ các kiểm khác.
2. `apps/core/crates/host-core`: bỏ `Channel::Tauri` và nhánh chỉ phục vụ Tauri (feed / updater Tauri, shim, kênh) nếu không còn ai dùng; kiểm `apps/win`, `apps/mac` (Swift gọi qua ffi) không dùng. Giữ đọc dữ liệu / prefs cũ của 4.x (nhập lần đầu, FIRSTRUN19) nguyên vẹn.
3. `rg -n -i "tauri"` toàn repo (trừ `docs/superpowers`, `docs/design`, `features-history.md`, `.planning/**` lịch sử, `docs/qa/v*`): mỗi chỗ còn lại hoặc dọn, hoặc ghi lý do giữ (vd hooks NSIS nhận bản Tauri để gỡ, nhập dữ liệu cũ).
- Kiểm: `apps/core` `cargo test --locked -j 2 --workspace` cho crate đã sửa (ít nhất host-core, ui-api, ffi-swift nếu chạm), clippy sạch; `node --test scripts/release-assets-check*.test.mjs scripts/version.test.mjs`.
- Phạm vi: `scripts/release-assets-check*`, `.github/workflows/release.yml`, `apps/core/crates/{host-core,ui-api,ffi-swift}/**` phần Tauri, docs hiện hành nhắc kênh Tauri. Cấm `apps/win/src/**`, `apps/win/nsis/**` (G2 xong, giữ), `features/settings`.
- Luật: không comment, không commit, `rg`, tool nặng ≤ 80%. Model: sonnet. Report `wp/CLEAN-TAURI-REST-report.md`.
