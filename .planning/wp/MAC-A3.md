## MAC-A3: Danh tính bản phát hành, bridge hook, nhập cài đặt 4.1
- Mục tiêu: bản mac Release (Stable và Preview) lên thay 4.1.1 tại chỗ như Windows; bản Debug / QA / e2e / test không bao giờ chạm dữ liệu thật.
- Hiện trạng (main đã đọc code): `apps/mac/Sources/OrreryBridge/CoreHost.swift` `CoreEnv` luôn dùng cổng 4427 và thư mục `ccm-native-dev`, mọi cấu hình build. `HostCore::migrate_bridges` không ai gọi. Prefs của bản Tauri 4.1 nằm trong localStorage của WKWebView (`~/Library/WebKit/dev.ccm.monitor/...`); `prefs_boot::plan` với `Platform::Mac` trả `Blocked(StoreUnreadable)`.
- Mẫu Windows: `apps/win/src/vm/core_env.rs` (Identity Dev / Real), `src/boot/first_run.rs` + `first_backup` (sao lưu data dir trước lần đầu, lỗi thì dừng), `src/boot/tauri_compat.rs` (4.1 đang chạy), `src/vm/legacy_seed.rs`, `src/vm/core_source.rs:225-250`. Commit `54cce906`, `591e5311`, `3134c084`.
- Tiêu chí:
  1. Danh tính Real chỉ khi build Release thật và không e2e: thư mục `ccm`, cổng 4317, keyring `Orrery` (kiểm keyring hiện mac đang dùng gì). Mọi cấu hình khác giữ Dev. Biến môi trường `CCM_DATA_DIR` / `CCM_PORT` / keyring vẫn thắng. Mọi nơi dùng `CoreEnv.processDefaults()` nhất quán (InstanceGate, zoom, E2EAttach, AppController).
  2. Lần đầu chạy Real: sao lưu data dir trước khi core mở, 1 lần, như Windows; hết đĩa / lỗi thì báo và không khởi động core.
  3. 4.1 đang chạy hoặc cổng 4317 bị giữ: báo rõ cho user, không ghi đè, không treo.
  4. `migrate_bridges` gọi sau boot thành công, chỉ ở Real, qua FFI mới (qua `host_core::facade`, khai trong layer-rules).
  5. Locale, theme, tour đã xem, bản đã xem của 4.1 vào UI SwiftUI đúng 1 lần, không đè giá trị user đã đặt ở bản native. Nguồn: đọc localStorage sqlite của WebKit (bản sao tạm, chỉ đọc) hoặc `prefs.json` / `webstorage-export.json` nếu có. Không đọc được thì bỏ qua, app vẫn chạy.
  6. Test dùng thư mục tạm và sqlite tự tạo, không chạm dữ liệu thật.
- Được xem TÊN file và schema sqlite ở `~/Library/WebKit/dev.ccm.monitor` để biết định dạng (mở chế độ chỉ đọc, immutable), KHÔNG in giá trị, KHÔNG ghi. Không mở app Release.
- Phạm vi: `apps/mac/Sources/{OrreryBridge,AppShell}`, test, `apps/core/crates/ffi-swift`, `host-core/src/facade.rs` + `prefs_boot*.rs` + `webstorage.rs` (nhỏ, chỉ thêm), layer-rules. Cấm: `apps/win`, `Feature*`.
- Báo cáo: `.planning/wp/MAC-A3-report.md`
