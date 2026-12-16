# mac-rail-shell: rail lọc / phím / kéo project + footer, share mode, popover (WP-08.P4.12, P4.13)

Index kế: `mac.md` (FeatureRail round 6), `mac-views.md` (overlay core), `mac-ffi-gaps.md`, `core-vm-rail.md`.

## FeatureRail

- `Model/RailFilter.swift`: `RailFilter` (`fold` bỏ dấu + đ, `tokens`, `matches` mọi token phải khớp, `apply(tree, query:)` giữ tổ tiên, khớp tên project giữ cả project, khớp branch giữ cả worktree, debounce 80 ms), `RailProjectOrder` (`id`, `apply`, `moved`, `shifted`, max 200 khoá, pref `ccm.mac.rail.projects.v1`).
- `Model/RailModel+Shell.swift`: `filter` / `filterDraft` / `filterFocus`, `setFilterDraft` (Task debounce), `commitFilter`, `clearFilter`, `reflatten` (đang lọc thì bỏ fold: `collapsed: []`; `tree` luôn là bản chưa lọc cho palette / project switcher), `moveProject`, `shiftProject`, `projectId(of:)`, `toggleRail` (gập về icon 56, nhớ bề rộng trước ở `ccm.mac.rail.restore.v1`), `moveSelection`, `peekKeyboard`.
- `Model/RailSelect.swift`: thêm `cursor`, `Step` (`by`, `first`, `last`), `move(_:extend:in:from:)` (mũi tên / Home / End, Shift mở rộng từ anchor).
- `Views/RailKeys.swift`: một `onKeyPress` cho rail (mũi tên, Shift+mũi tên, Home / End, Return mở, F2 đổi tên, `i` peek, Esc xoá lọc rồi bỏ chọn, ⌘F focus ô lọc). Rail giờ luôn `focusable`.
- `Views/RailView.swift`: ô lọc (`KitTextField` id `rail.filter`, ↓ / Return vào danh sách, Esc xoá), trạng thái không khớp + nút mở palette, `mask:` (share mode) truyền vào `RailPeekCard`, nút Search ở rail icon mở `RailSearchPop` (`.popover`, lọc + chọn bằng phím).
- `Views/RailRowInteractions.swift`: `RailProjectInteractions` (kéo đầu project = `draggable("project:<row.id>")`, thả lên project khác = đổi thứ tự, vạch accent).

## Router (footer, share, status)

- `Router/Shell/ShellChrome.swift`: `ShellChrome.shared` (singleton vì `AppModel.swift` đã đủ 300 dòng và `@Observable` không cho khai báo nhiều biến một dòng; `AppModel.shell` là computed), `ShareState` (`attach(ShareBackend)`, `toggle`, `shown`, `shownName`), `SysSample` (`percent` từ `CpuTicks`, `warn` >= 85, `cpuTicks()` qua `host_statistics`), nạp / chọn tài khoản qua `ccm:accounts-list` / `ccm:accounts-pick`.
- `Router/Shell/FooterChips.swift`: `PaletteHintChip`, `ShareChip` (`aria` giá trị bật / tắt, tooltip có ⌃⌥H), `SysChip` (CPU %, icon cảnh báo + chữ đậm khi >= 85, ẩn khi chưa có mẫu hoặc pref `ccm.footerSys` = false), `AccountChip` (FTR-007: popover chọn 1 chạm, dòng "Tự chọn", lỗi hiện chữ).
- `Router/Shell/QuotaPopover.swift`: `QuotaChip` (2 meter 5h / 7d, % + icon dự báo, mờ 60% + chữ khi stale > 30 phút), popover từng cửa sổ (reset sau, giờ reset, dự báo đầy, nút mở Usage).
- `Router/Shell/StatusPopover.swift`: nút kết nối ở footer mở popover (nguồn, stale, limit Claude + Codex, lần cập nhật cuối).
- `Router/Shell/ShareBar.swift`: banner nổi dưới "Đang chia sẻ màn hình" + nút Tắt, overlay ở `RootView`.
- `Router/AppModel+Shell.swift`: `performShell` (`toggleRail`, `filterRail`, `shareMode`), `toggleShare` (toast + tên), `railProjectMenu` (thêm Lên / Xuống). `StatusBarView` dựng từ các chip trên, poll CPU 3 giây chỉ khi cửa sổ hiện.
- Lệnh mới `CommandId.toggleRail` (⌥⌘B), `.filterRail` (⌥⌘F), `.shareMode` (⌃⌥H, id core `wsShareMode` đã ánh xạ trong `RegistryCommands`, mục menu do registry core cấp). ⌘⇧B của web đã là Plan board trên mac nên rail toggle dùng ⌥⌘B.

## FFI / Bridge

- `ffi-swift/src/rail_shell.rs`: `CoreHandle::share_on / share_set / share_toggle` (`host_core::Services`, đồng bộ với che notification phía Rust), `share_mask_text` (`core_vm::text::mask_text`), `accounts_chip_menus_json` (`core_vm::accounts::chip::chip_menus`, không truyền limit).
- `OrreryBridge/ShareBridge.swift`: `ShareBackend` + `FfiShareBackend`, `CoreHost.shareBackend` (AppController gọi `app.shell.share.attach` sau boot), `ShareMask.text`, `AccountChips.menus(list:)`.

## Test

`Tests/FeatureRailTests/RailShellTests.swift`, `Tests/AppShellTests/ShellChromeTests.swift`, `Tests/OrreryBridgeTests/ShareBridgeTests.swift`.
