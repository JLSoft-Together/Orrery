# MAC-A6: keychain cho bản mac và lỗi review dữ liệu thật

Model: opus (token, dữ liệu user). Cây: `/Users/jin/work/web/Orrery`, `master`. Báo cáo: `MAC-A6-report.md`.

## Việc

1. **H1, keychain.** Bản mac chưa gọi `core.set_bridge`, core dùng `NullBridge`, mọi `keychain.*` trả "no keychain": Telegram, GitHub, push, remote không lưu / đọc được token. Mẫu: `apps/win/src/host/keychain.rs`, `apps/win/src/vm/core_source.rs:131` và `:229`.
   - Gắn bridge ngay sau `prepare`, trước `attach` / `boot`. Ưu tiên làm trong Rust, không thêm crate, giữ layer-rules (`host_core::facade`).
   - Phần thuần của `WinBridge` dùng chung được thì đưa vào `host-core`, không chép bản thứ hai. Không sửa `apps/win`.
   - Dev / QA / e2e / test: gọi `isolate_keyring` trước khi có lời gọi keyring nào, để core build release không đọc profile Electron thật hay service `Orrery`. Test không chạm keychain hệ thống: dùng vault giả.
   - Real: đọc được token 4.1 (service `Orrery`), giải mã theo đường `legacy::source()` trên mac. Keychain bị user từ chối / khoá: báo lỗi đọc được, không xoá file mã hoá, không treo main thread.
2. **H2, chọn nguồn cài đặt cũ.** `prefs_boot_import.rs::legacy_values` ưu tiên `webstorage-export.json` (thời Electron) hơn store WebKit của 4.1. Đúng ra: có `webstorage-imported` thì dùng store WebKit; export chỉ dùng khi chưa có dấu đó. Store không đọc được mà chỉ còn export cũ đã nhập rồi: coi là chưa đọc được, lần sau thử lại, không đánh dấu xong. `read_windows` ở `prefs_boot.rs` cùng lỗi: KHÔNG sửa, ghi vào mục báo Windows.
3. **M1.** `offerMove`: chuyển vào Applications xong thì thoát app đang chạy đúng đường tắt sạch (core shutdown, pane), bản mới mở sau khi pid cũ chết (mẫu `Relaunch.script`). Chuyển lỗi thì app chạy tiếp.
4. **M2.** `scripts/mac-core.mjs` `cacheKey` thêm kênh, pubkey updater, `apps/core/version.json`. Có test.
5. **M3.** Bấm link khi chỉ có bản kia đang chạy: link không được mất. Nhận URL trước khi hỏi thoát, hoặc chuyển link cho bản đang chạy.
6. **L1.** `migrate_bridges`: `settings.json` là symlink thì ghi vào đích, giữ symlink. Chỉ đổi khi sửa nhỏ và an toàn cho Windows.
7. **L2.** `dist-native.mjs`: bỏ `ORRERY_E2E` khỏi env build phát hành, hoặc từ chối chạy. Có test.
8. **L3.** Sửa câu sai trong `.code_index/mac-first-run.md` (bridge ghi `ccm/bin/orrery-bridge`), thêm mục keychain.

## Luật

- KHÔNG git commit / push / stash / reset / checkout. Không sửa `apps/win`. Không đụng worktree khác.
- KHÔNG chạy app, KHÔNG đọc / ghi `~/Library/Application Support/ccm`, `~/.claude`, keychain thật, token.
- KHÔNG viết comment trong code. File max 400 dòng. Chuỗi UI en + vi trong `Localizable.xcstrings`, không em dash, không dấu chấm giữa, "max" thay "trần".
- Được: `cargo test --locked -j 4 -p ...`, clippy, `CARGO_BUILD_JOBS=4 node scripts/mac-core.mjs`, `swift build --build-tests -j 4`, `swift test --filter`. Max 1 build một lúc. Không chờ bằng `pgrep -f`, không vòng `sleep`.
- Lỗi nào logic test được thì test đỏ trước, xanh sau.
- Tìm code: `node ~/.claude/jin/scripts/kb.mjs explore "<từ khoá>"`, rg. Không `grep -r`.

## Tiêu chí

- [ ] Có test chứng minh: bản mac gắn bridge, lưu rồi đọc lại token qua vault giả; Dev / QA không bao giờ ra service `Orrery`.
- [ ] H2: test 4 tổ hợp (có / không dấu, store đọc được / hỏng).
- [ ] M1, M3 có test logic. M2, L2 có test node.
- [ ] `layer-rules`, `host-core`, `ffi-swift`, `OrreryBridgeTests`, `AppShellTests` xanh; clippy, `lint-ui-strings`, `lint-feedback`, `native-arch-check` sạch.
- [ ] Báo cáo: đã đổi (file:line), tiêu chí, test số thật, CHƯA KIỂM, mục báo Windows, commit message đề xuất (tiếng Anh, không trailer).

## Nhật ký

- H1 phần Rust xong: `host-core/src/keychain.rs` (`VaultBridge`, `KeychainScope`, `claim`), `facade::prepare_secured`, FFI `KeychainDto`; test host-core + ffi-swift xanh. Còn nối Swift.
- H2 phần Rust xong: `LegacyPick` / `LegacyValuesDto`, đỏ trước xanh sau. Còn nối Swift.
- L1 xong: `core-desk/src/bridge/install.rs` ghi vào đích của symlink, đỏ trước xanh sau.
- H1, H2 phần Swift xong: `CoreEnv.keychain`, `CoreHost.prepare(keychain:)` mặc định `.memory`, `FirstRun.legacy` phân biệt đọc được / không; test Swift xanh.
- M1 xong: `AppController+Move.swift`, chép vào bản tạm rồi đổi tên, thoát qua QuitFlow, mở bản mới sau khi pid cũ chết.
- M3 xong: xin instance ở `applicationDidFinishLaunching`, kèm link đang chờ vào `args`.
- M2, L2 xong: `cacheKey` thêm channel, pubkey, `version.json`; bước archive mang cùng channel / pubkey; `toolEnv` bỏ `ORRERY_E2E`. Test node đỏ trước xanh sau.
- L3 xong: sửa `mac-first-run.md`, thêm mục Keychain; cập nhật `mac-api.md`, `mac-windows.md`, `lookup.md`.
- Xong gói: báo cáo ở `MAC-A6-report.md`.
