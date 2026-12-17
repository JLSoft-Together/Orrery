## CORE-CLEAN-1217 — PARTIAL

- Đã đổi:
  - core-transcript `src/chat/claude.rs:190` — gộp `if` vào match guard; `src/chat/mod.rs:225-229` + `:224` — `strip_prefix` thay slice tay; `src/chat/tests.rs:147` — `is_multiple_of(3)`
  - core-vm `src/diff/inline.rs:69` — `std::slice::from_ref` thay `[x.clone()]`
  - term-core `tests/record_hub.rs:7` — bỏ import `AttachMode` thừa
  - core-http `tests/tap.rs:166` — `!is_empty()` thay `len() >= 1`
  - host-core `src/instance.rs:7,190` — `forward` + `HIDDEN_ARG` gắn `#[cfg(unix)]` (chỉ dùng ở `hold_compat` unix)
  - core-desk (lỗi clippy phát hiện thêm trên Windows, toàn dead-code / unused do cfg): `disk/space.rs:1` import chỉ cho macos; `agent_data/moves.rs:205` `#[cfg(any(not(windows), test))]`; `layout/cds.rs:85` `#[allow(clippy::permissions_set_readonly_false)]` (lint sai trên nhánh `not(unix)`: Windows cần `set_readonly(false)`); `handoff.rs:202` `let file` chỉ unix; `run/collect.rs:98`, `deepseek/cli.rs:185` `cfg_attr(not(unix), allow(...))`; dòng 1 của `deepseek/tests.rs`, `run/flutter/{devices,runner}_tests.rs`, `run/android/{env,jdk_pick}_tests.rs`: `#![cfg_attr(not(unix), allow(dead_code, unused_imports))]` (helper chỉ dùng bởi test `#[cfg(unix)]`)
  - `scripts/golden-export.mjs:101` — spawn `npx` lỗi trên Windows (`spawnSync npx` không chạy được, stdout undefined); đổi sang `process.execPath node_modules/vitest/vitest.mjs`, in thêm `r.error`. Script giờ chạy tới vitest thật.
  - `apps/android/tool/tool.test.mjs:65` — `fileURLToPath(import.meta.url)` thay `new URL().pathname` (hết `F:\F:\...`); thêm import `node:url`.
- Test:
  - `cargo clippy --workspace --all-targets --locked -j 8 -- -D warnings` (apps/core) → exit 0 (chỉ còn warning ts-rs "failed to parse serde attribute", không phải clippy).
  - `cargo test --locked -j 8 --no-fail-fast -p core-transcript -p core-vm -p core-http -p term-core -p host-core -p core-desk` → mọi `test result: ok`, 0 failed.
  - `node --test apps/android/tool/tool.test.mjs` → 7 pass, 0 fail.
  - `node scripts/golden-export.mjs` → chạy được; vitest còn 10 snapshot fail trong `apps/web/src/golden/diffReal.test.ts` (digest snapshot "real commits of this repo" lệch; có vẻ phụ thuộc line ending / lịch sử git trên Windows). Chưa sửa, cần chủ nhân/agent web xem.
  - `npm run qa -- --no-e2e` → FAIL do việc ngoài phạm vi: golden vitest ở trên; `cargo test apps/win` (E0599 `focus_handle`, E0004 `LaunchEvent::Templates`, agent win đang sửa); link.exe 1318 khi chạy song song với cargo của agent khác (PDB contention), crate đã chạy riêng ở trên pass.
- Ngoài phạm vi: lỗi apps/win, snapshot `diffReal.test.ts`, link 1318 do cargo song song. Không đụng core-vm ngoài `diff/inline.rs`; không đổi API public.
- Commit message đề xuất:
  `fix(core): clear clippy -D warnings on Windows, fix golden-export spawn and android arb test path`
