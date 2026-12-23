# MAC-B1: cầu e2e mac đủ seed, prefs

Model: sonnet. Cây: `/Users/jin/work/web/Orrery` (`master`). Báo cáo: `MAC-B1-report.md`.

## Mục tiêu
`node run.mjs --platform mac` trên app QA hết kịch bản "unsupported": hiện 14 đạt, 3 lỗi, 10 bỏ qua.

## Việc
1. `prefs.get` / `prefs.set` ở `apps/mac/Sources/E2EBridge/E2ERouter.swift` + hook trong `AppShell/E2E/E2EAttach.swift`. Đi qua đường prefs thật của app (theme, locale đổi UI ngay), chỉ trong sandbox. Contract: `.planning/native-ui/SPEC-09-testing-qa.md:256`.
2. `seed` cho `workspace` (`addPane`, `menu`, và các args kịch bản đang dùng), `telegram`, `phone`. Shape: `apps/core/crates/e2e-proto/src/ext.rs:130-160`, dispatch: `e2e-host/src/dispatch.rs:40-48`, mẫu: `apps/win/src/e2e*`. Tìm vì sao hiện báo `unsupported: seed` dù `E2ESeed.workspace` đã có. Phần đã có trong Rust `e2e-host` thì nối, không viết lại bằng Swift.
3. Kịch bản: `sample-disabled-click`, `sample-menu` viết cho app giả: sửa để đúng trên app thật mà vẫn chạy với `--stub` (hoặc giới hạn chạy stub nếu mục đích chỉ là thử runner; nói rõ lý do). `shots-sample` chạy được, chưa có baseline thì skip như thiết kế.
4. Mục nào vẫn phải bỏ qua thì lý do trong `meta` phải nói đúng, không đổi assert cho dễ đạt. Lỗi thật của app lộ ra khi chạy: sửa nếu nhỏ và nằm trong `apps/mac`, còn lại ghi báo cáo.

## Phạm vi
Được: `apps/mac/Sources/{E2EBridge,AppShell/E2E}`, `apps/mac/Tests/E2EBridgeTests`, `apps/e2e-native`, `apps/core/crates/{e2e-host,e2e-proto,ffi-swift/src/e2e*}`.
Cấm: `apps/win`, `Router/`, `FeatureTerminal/`, `FeatureFiles/`, `Links/`, `host-core/src/workspace` (gói B2 đang sửa ở worktree khác). Cần thì ghi báo cáo.
Mọi thứ mới phải nằm sau `#if ORRERY_E2E` / feature `e2e`, bản phát hành không có.

## Kiểm
- Test unit cho phần mới, `npm test -w @ccm/e2e-native`, cargo test crate đã đổi, `swift test --filter E2EBridgeTests`, `AppShellTests`.
- Build QA + chạy e2e đủ bộ: lệnh ở `.planning/HANDOFF-2026-12-23-1550-mac.md` mục 7 (`--flaky-file` trỏ thư mục log của bạn, `--exe` là file thực thi). App QA chỉ chạy qua runner e2e.

## Nhật ký
- [1] prefs.get / prefs.set (theme, locale) đã nối qua ThemeStore và SettingsModel, có test.
- [2] seed monitor (fixture trong sandbox), terminal.text, seed telegram (override loopback + ghép qua lệnh ccm:telegram-*) đã nối; waiting, menu, phone trả unsupported kèm lý do thật. Nguyên nhân "unsupported: seed": runner chỉ in tên lệnh, thật ra là fixture monitor chưa có.
- [3] sample-* chuyển stubOnly, kịch bản còn thiếu điều kiện ghi meta.blocked.mac.
- [3b] shots-sample trên mac: chụp đủ rồi skip vì baseline mac là render offscreen 1x. Chạy e2e lần 1: 15 đạt, 2 lỗi, 10 bỏ qua; sửa tiếp seed monitor (pid phải còn sống) và chờ core khi seed telegram.
- [4] Chạy e2e cuối: 16 đạt, 1 lỗi (a11y-keyboard-only: Tab trong dialog không có node focused), 10 bỏ qua. Index mac-e2e đã cập nhật.
