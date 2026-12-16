# MAC-P4.12-13 report (rail danh sách + rail phụ / footer / status, mac)

Trạng thái: code xong, chưa commit. Spec ghi file đích `FeatureRail/{RailView,RailRow,RailMenus,RailSelect,RailDrag}` và `AppShell/{RailModes,...}` là bản cũ: `FeatureRail` đã có cây O1 (P4.19), peek, chọn nhiều, kéo ghim, `RailWidth` 3 chế độ theo bề rộng kéo. Mở rộng tại chỗ, không viết bản thứ hai. Footer / status mac nằm ở `Router/` (không phải `AppShell/`), nên phần mới ở `Router/Shell/`.

## Đã làm

P4.12 (FeatureRail)
- RAIL-004 / 005 ô lọc: `Model/RailFilter.swift` (fold bỏ dấu + đ, mọi token phải khớp, giữ tổ tiên, debounce 80 ms), `Model/RailModel+Shell.swift:13-45`, ô `KitTextField` id `rail.filter` ở `Views/RailView.swift` (`filterField`), Esc xoá, ↓ / Return vào danh sách, không khớp thì hiện chữ + nút mở palette. Đang lọc thì bỏ fold.
- RAIL-014 chọn nhiều bàn phím: `Model/RailSelect.swift` (`cursor`, `move`, Shift mở rộng từ anchor), `Views/RailKeys.swift` (mũi tên, Shift+mũi tên, Home / End, Return mở, F2 đổi tên, `i` peek, ⌘F focus lọc, Esc xoá lọc rồi bỏ chọn).
- RAIL-019 đổi thứ tự project: `RailProjectOrder` (pref `ccm.mac.rail.projects.v1`, max 200), kéo đầu project (`Views/RailRowInteractions.swift` `RailProjectInteractions`, vạch accent), menu project thêm Lên / Xuống (`Router/AppModel+Shell.swift` `railProjectMenu`).
- RAIL-024 search pop ở rail icon: `Views/RailSearchPop.swift` (`.popover`, lọc, ↑ ↓ Return Esc, không khớp thì link palette).
- RAIL-022 peek: có sẵn; thêm phím `i` và mask share mode trên thẻ peek.

P4.13 (Router/Shell + FeatureRail)
- RAIL-003 gập rail: `RailModel.toggleRail` (về icon 56, nhớ bề rộng cũ), lệnh `.toggleRail` ⌥⌘B + `.filterRail` ⌥⌘F trong menu View.
- SHR-001..006 share mode: FFI `ffi-swift/src/rail_shell.rs` (`share_on / share_set / share_toggle` qua `host_core::Services`, nên che notification phía Rust cùng trạng thái; `share_mask_text`), `OrreryBridge/ShareBridge.swift`, `Router/Shell/ShellChrome.swift` (`ShareState`), chip Chia sẻ ở footer, `ShareBar` (banner nổi + nút Tắt), lệnh `wsShareMode` (⌃⌥H, mục menu do registry core cấp, ánh xạ ở `AppShell/Menu/CommandRouter.swift`), toast bật / tắt, mask thẻ peek.
- FTR-002 / 003 quota: `Router/Shell/QuotaPopover.swift` (chip 2 meter 5h / 7d + % + icon dự báo, mờ + chữ khi stale > 30 phút, popover reset sau + giờ reset + dự báo đầy + nút mở Usage).
- FTR-005 palette hint, SYS-001 / 002 chip CPU (poll 3 s khi cửa sổ hiện, >= 85 icon cảnh báo + chữ đậm, pref `ccm.footerSys`), `Router/Shell/FooterChips.swift`.
- FTR-007 / HDR-011 chip tài khoản: `AccountChip` + popover chọn 1 chạm, dòng "Tự chọn", lỗi hiện chữ; dữ liệu qua `ccm:accounts-list` / `ccm:accounts-pick` + FFI `accounts_chip_menus_json` (`core_vm::accounts::chip::chip_menus`, không truyền limit).
- HDR-008 status popover: nút kết nối ở footer mở `StatusPopover` (nguồn, stale bằng chữ, limit Claude + Codex, lần cập nhật cuối).
- i18n en + vi: 26 khoá mới (`rail.filter.*`, `rail.project.move*`, `cmd.{toggleRail,filterRail,shareMode}`, `share.*`, `status.{cpu,window,resetsIn,openUsage,updatedAt,stale.*}`), chèn cuối `Localizable.xcstrings`.

## Test

- Mới: `Tests/FeatureRailTests/RailShellTests.swift` (22: filter, select move, project order, model), `Tests/AppShellTests/ShellChromeTests.swift` (12: ShareState, SysSample, QuotaLevel, lệnh + menu), `Tests/OrreryBridgeTests/ShareBridgeTests.swift` (4, gọi FFI thật).
- `swift test --filter FeatureRailTests`: 58 test, 0 fail. `--filter "ShareStateTests|SysSampleTests|QuotaLevelTests|ShellCommandTests|ShareBridgeTests"`: 16 test, 0 fail. `cargo check -p ffi-swift` xanh, `node scripts/mac-core.mjs` đã sinh lại binding.
- Chạy đủ bộ `swift test`: lượt giữa chừng 114 test cuối 0 fail; lượt cuối bị build của agent khác đang sửa dở (FeatureWorkspace, FeatureGit, FeatureTerminal) làm hỏng, không phải code của gói này. Xem dòng cuối report.
- Không chụp screenshot, không có snapshot test mới cần duyệt.

## Lệch spec / treo

- Phím gập rail: spec ghi Cmd+Shift+B, mac đã dùng ⌘⇧B cho Plan board nên chọn ⌥⌘B.
- `ShellChrome.shared` là singleton: `AppModel.swift` đã đúng 300 dòng và `@Observable` không cho khai báo nhiều biến một dòng, nên không thêm được property; `AppModel.shell` là computed trong `AppModel+Shell.swift`.
- RAIL-001 tự đổi chế độ theo bề rộng cửa sổ, RAIL-002 clamp 224-360: mac giữ cơ chế kéo mép + 3 chế độ theo bề rộng rail (56 / 120 / 200), không đổi.
- RAIL-006 (nhóm theo status) bỏ bởi O1 (cây). RAIL-012 (nhóm Tools), RAIL-018, RAIL-020 (thả pane lên tab) và RAIL-021 (thả ra canvas) chưa làm: cần model workspace P5. RAIL-023 flyout không làm vì rail icon đã bung session ngay dưới project.
- RAIL-025 snooze phía rail: menu snooze / undo đã có từ trước, không đụng.
- RAIL-026 phone chip, FTR-004 CLI version chip, thanh cost hôm nay trong popover quota, danh sách tài khoản trong popover quota (cần `accountQuota`): chưa làm (cần kênh remote status / cliVersions / usage chưa nối Swift, hoặc thuộc Settings P10). Rail foot (update, Telegram, usage, history) giữ tối giản theo O3 (chỉ Settings + Help).
- SYS click mở Resources: mac chưa có trang Resources nên chip không bấm được. Chưa có toggle pref `ccm.footerSys` trong Settings (Settings thuộc agent khác).
- HDR-009 nút status mờ tới khi hover: không làm (trạng thái offline phải đọc được bằng chữ).
- `index-check`: `lookup-native.md` vượt 8 KB (8340 byte; HEAD đã 8120, các agent khác cùng thêm dòng), `mac-git-diff.md` trỏ report MAC-P7.5 chưa có: cả hai không do gói này.
