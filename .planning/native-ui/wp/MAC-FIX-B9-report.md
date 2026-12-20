# MAC-FIX-B9: sửa review batch 9

Ngày 21/12/2026. Kiểm từng mục review bằng code trước khi sửa. 15/16 mục đúng, 1 mục sai (15).

## Kết quả từng mục

| # | Mức | Kết luận | Đã làm |
|---|---|---|---|
| 1 | HIGH | Đúng | `McpReloadGate.gate(status:owned:)`: chỉ `idle / done / stale / error` mới bật; menu disabled + tooltip. `AppModel.reloadMcp` luôn hiện confirm (`presentConfirm`, i18n en + vi, nói rõ dừng, khởi động lại, resume, chữ chưa gửi mất); `performReloadMcp` kiểm lại gate lúc bấm xác nhận. `AppModel+Mcp.swift:127-175` |
| 2 | HIGH | Đúng | Bỏ `HubTerminalView.terminate()` (ép `spawned = true`). `TerminalRegistry.isSpawned` + `restart` từ chối pane attach (`TerminalRegistry.swift:103, 192`). Menu disabled + tooltip `ws.mcp.reload.help.attached` (`WorkspaceHooks.ownsPane`, `PaneHead.swift:149`). Thêm `MenuEntry.help` -> `NSMenuItem.toolTip` (`Popover.swift`) |
| 3 | MED | Đúng | `facade.rs:216` trả `None` khi pty không có trong registry. Test đổi thành `unknown_pty_is_not_flagged_and_presets_are_filtered` (`mcp_ffi.rs`) |
| 4 | MED | Đúng | Bỏ timer 5 s. `onPaneReady` -> `mcpPaneReady` (1 Task 31 s mỗi pane, huỷ khi đóng); `pushCoreContexts` -> `mcpAgentsChanged` (signature "tab:status" pane claude / codex, throttle 2 s, 1 Task trailing). Không pane agent thì không chạy gì |
| 5 | MED | Đúng | `McpWatch.begin()` / `commit(_, ticket:)`; `restarted` cũng bump epoch để probe đang bay không hồi sinh nhãn |
| 6 | MED | Đúng | `reopen` nil thì toast lỗi `ws.mcp.reload.unavailable`. Codex: id terminal là `codex:<uuid>`, `McpWiring.resumeId` bỏ tiền tố và bắt UUID (core `agent_command` lọc `is_session_id` rồi lặng lẽ mở agent MỚI nếu sai, nguy hiểm hơn review nêu). Ra `codex resume <uuid>` / `claude --resume <uuid>`. Test claude + codex + id sai |
| 7 | MED | Đúng | `RestoreStore` ghi debounce 1 s (1 Task, `pending`), `flush()`, `finish` huỷ Task và ghi cuối |
| 8 | MED | Đúng | `finish` với layout rỗng thì xoá `lastKey` nếu run này từng thấy pane (`sawPanes`); chưa từng có pane (thoát khi khởi động, bấm Bỏ qua) giữ snapshot cũ |
| 9 | MED | Đúng | `AppModel+Start.swift:60`: `startLayout` luôn chạy, mode off chỉ chặn nhánh "lần trước" |
| 10 | MED | Đúng | `RestorePickerDialog.swift`: `ListRow(selected:)`, row thư mục mất `.disabled` |
| 11 | MED | Đúng | `Notifier.swift`: `coalesced: n`; test |
| 12 | LOW | Đúng | `BoundedPost.run` timeout 5 s mỗi post (`postTimeout` chỉnh được); test post treo |
| 13 | LOW | Đúng | `McpWatch.prune(alive:)` dọn `generations / graces / missing` của tab đã đóng (gọi trong `mcpAgentsChanged`, không cần đụng `AppModel.swift` đang 295 dòng) |
| 14 | LOW | Đúng | Không còn vòng `while`; Task chỉ giữ `weak self`, strong chỉ sau sleep |
| 15 | LOW | SAI | `RestorePicker.runCount` bỏ project gone, `filtered(.run(keys))` với `keys = picked ∩ live` cũng bỏ mọi tab của project gone: số trên nút khớp. Không đổi code, thêm test khoá `runCount == tab runnable giữ lại` |
| 16 | LOW | Đúng | `main_provider` so epoch bằng `core_transcript::time::parse_iso` (không parse được xếp cuối); test offset `+07:00` |

## Kiểm

- `cargo test --locked -j 4 -p ffi-swift -p core-monitor -p layer-rules`: xanh. `-p host-core --lib`: 1260 pass, 3 fail không liên quan (`find::...vietnamese_letters_under_the_forced_c_locale`, `pty::branch::...follows_checkout...`, `remote::viewer_tests::watch_events...`: locale / git / remote, không chạm file đã sửa; chưa đối chiếu với bản trước batch). Clippy `-D warnings` không `--all-targets` (ffi-swift, host-core, core-monitor): sạch. Với `--all-targets` host-core lỗi `unused import open` ở `remote/secret_gate_more_tests.rs:9`, có sẵn từ trước.
- `mac-core.mjs`: build xong. Swift: build xanh; full suite 1457 pass, chỉ lỗi snapshot `restore-picker` (do `selected:` và `.disabled`), đã ghi baseline mới.
- `mac-arch-check` 25 (không tăng), `npm run qa -- --no-native --no-cargo` 6/6, `lint-feedback` 0 vi phạm (thêm 3 allow own-timer cho `BoundedPost.swift`, `AppModel+Mcp.swift`, `RestoreStore.swift`), `index-check` ok. Đã xoá scratch build và log.

## Chờ chủ nhân duyệt

- Baseline snapshot đổi: `apps/mac/Tests/SceneSnapshotTests/baseline/restore-picker--{galaxy,orrery-dark,orrery-light}--{en,vi}--900.png` (6 ảnh: dòng project được tick có nền chọn, dòng thư mục mất bị mờ).
- Kiểm tay: Nạp lại MCP với 1 session Claude và 1 Codex thật xem resume đúng hội thoại; xác nhận dialog hiện bằng chữ en + vi.

## File chính

Rust: `apps/core/crates/host-core/src/facade.rs`, `ffi-swift/src/mcp_ffi.rs`, `core-monitor/src/monitor/publish.rs`.
Swift: `Router/AppModel+Mcp.swift`, `AppModel+Core.swift`, `AppModel+Start.swift`, `RootView.swift`; `FeatureTerminal/TerminalRegistry.swift`, `HubTerminalView.swift`; `FeatureWorkspace/Model/McpReloadGate.swift` (mới), `RestoreStore.swift`, `WorkspaceModel.swift`, `Views/PaneHead.swift`, `RestorePickerDialog.swift`; `FeatureNotify/Notifier.swift`, `BoundedPost.swift` (mới); `OrreryUI/Kit/Popover.swift`, `Localizable.xcstrings` (6 khoá `ws.mcp.reload.*`).
Test mới / sửa: `McpWiringTests`, `ReloadMcpFlowTests` (mới), `ReloadMcpTests`, `PaneHeadTests`, `RestoreTests`, `NotifyGroupTests`.
Index: `.code_index/mac-mcp-head.md`, `mac-orca-workspace.md`, `mac-ffi-gaps.md`, `_meta.md`.
