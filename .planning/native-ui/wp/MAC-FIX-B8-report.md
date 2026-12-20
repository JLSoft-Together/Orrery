# MAC-FIX-B8 report: sửa review batch 8

Chưa commit. Chi tiết: `.code_index/mac-ffi-gaps.md` mục MAC-FIX-B8.

## Bảng mục

| Mục | Trạng thái | Chi tiết |
|---|---|---|
| MED 1 policy trước nhóm | Xong | `Notifier.swift` `observe`: `policy.decide` chạy trước, chỉ `.deliver` vào `grouped`, `.hold` không đếm |
| MED 2 reply | Xong | event waiting local khi nhóm merge vẫn post thông báo lẻ có reply; nhóm chỉ `replaces` member done hoặc remote |
| MED 3 thứ tự post | Xong | `enqueue` nối chuỗi Task `tail`, post tuần tự; `flush()` cho test |
| MED 4 `record_of` | Xong | `publish.rs::main_provider`: Main có `started_at` sớm nhất, hoà thì id nhỏ nhất; 3 test Rust |
| LOW 1 | Xong | `expireGroup` đầu `observe` xoá `group` / `groupRefs` sau 8 s |
| LOW 2 | Xong | bỏ `notify_group_names_shown` (ffi + `lib.rs` re-export) |
| LOW 3 Queue trùng | Treo | nằm `PaneHeadPlan.swift`, thuộc vùng gói MAC-MCP-HEAD |
| LOW 4 | Treo | giữ hành vi, ghi `.code_index` |
| LOW 5 | Xong | key `notify.group.waiting.one` ("%d needs you"), vi giữ nguyên |
| LOW 6 win | Treo | không sửa win (máy mac không compile được) |

Review đúng cả 10 mục, không mục nào sai.

## Kiểm

- `cargo test --locked -j 4 -p core-monitor -p ffi-swift -p layer-rules`: xanh; clippy `-D warnings` `core-monitor`, `ffi-swift`: sạch. Golden không đổi.
- `mac-core.mjs`: sinh lại xcframework.
- `swift build --build-tests` xanh; full suite 0 lỗi; `NotifyGroupTests` 5 test pass (mới: held không vào nhóm, 2 waiting giữ reply, thứ tự post, nhóm xoá sau 8 s).
- `mac-arch-check` 25 (không tăng), `index-check` ok, `npm run qa -- --no-native --no-cargo` 6/6 pass.
- Đã xoá scratch build. Không gửi notification thật, không chạy app.

## File

- Rust: `core-monitor/src/monitor/publish.rs`, `ffi-swift/src/notify_group_ffi.rs`, `ffi-swift/src/lib.rs`.
- Swift: `FeatureNotify/Notifier.swift`, `OrreryUI/Resources/Localizable.xcstrings`, `FeatureNotifyTests/NotifyGroupTests.swift`.
