# mac-ffi-gaps: lấp chỗ Rust mac đang treo (FFI-GAPS)

Index kế: `mac-core.md`, `host-core-identity.md`, `motion.md`.

- `ffi-swift/src/error.rs`: `OrreryError::Api { code, detail }` (code: denied / notFound / busy / cancelled / invalid / failed / unknown). `CoreHandle::ipc_dispatch` map lỗi qua `host_core::facade::api_failure` (nhận `code`, `code: detail`, JSON `{code, detail}`); không khớp code thì giữ `Unavailable` (gồm `not ported: `); args hỏng = `Api invalid`.
- Huỷ: `CoreHandle::ipc_dispatch_cancel(page, channel, args_json, Option<CancelToken>)` kiểm token trước khi chạy, huỷ thì `Api{cancelled}`; chưa huỷ giữa chừng (host-core đồng bộ).
- Bounds: `CoreHandle::set_look_bounds / look_bounds` ghi vào `HostCore.look` (RAM + file) nên save theme / locale sau đó không đè; `set_appearance_bounds(dataDir)` chỉ dùng trước khi core boot.
- `ffi-swift/src/shell.rs`: thêm `appearance_zoom` / `set_appearance_zoom` (level clamp `[-3, 3]` bước 0,5). `ffi-swift/src/kit_geom.rs`: hình học kit QR / markdown / chart (`mac-kit-widgets.md`). `theme_shape(key)` (`theme.rs`) cho `ThemeShape` (`mac-appearance.md`).
- `ffi-swift/src/motion.rs`: `motion_effective`, `motion_token_ms`, `motion_params`, `motion_stagger_ms`, `motion_ease_points / value`, `motion_spinner_frame`, `motion_bell_angle_deg`, `motion_check_pop`, `sky_layers`, `sky_tile_grid`, `sky_rasterize` (RGBA8, scale 1..4) bọc `core_vm::{motion, sky}`. Test `tests/api_gaps.rs`.

## Nối phía Swift (MAC-FFI-WIRE)

- Lỗi: `IpcReply.error` map `OrreryError.Api(code, detail)` thành `ChannelError.api(AppError)` (`Channels.swift`), `AppError(channel:)` trả nguyên enum; `Unavailable` vẫn qua `ChannelError.from(text:)` (`not ported:`) và `AppError.parse` chuỗi / JSON giữ làm dự phòng. `CoreBootError` (`ErrorMap.swift`) giữ `.Api` thành `.unavailable` vì boot không trả `Api`.
- Huỷ: `Channels` có thêm `call(_, _, cancel: CancelToken?)` (mặc định chuyển về `call` cũ); `FfiChannels` luôn gọi `ipcDispatchCancel`; `ApiDomain` bọc flight trong `CancelScope.run` nên waiter cuối rời thì token bị huỷ, Rust trả `Api{cancelled}` thành `.cancelled`.
- Bounds: `CoreBoundsPort(live:)` (`LiveBoundsApi`, `FfiLiveBounds`): core đang chạy thì `lookBounds()` / `setLookBounds`, chưa boot hoặc đã `requestQuit` thì `appearanceBounds` / `setAppearanceBounds`. `CoreLifecycle.liveHandle` (Mutex, set sau `boot`, xoá trước `shutdown`).
- `GatewayChannels(base:domains:)` (`OrreryBridge`): kênh thuộc domain thì đi `ApiDomain` (coalesce đọc, huỷ), còn lại `base`. `AppController` dùng cho domain `prompts` (`PromptStore` qua `app.channels`); lỗi `notFound` thành `.notPorted`, `failed("offline")` thành `.offline`. Các domain P3 còn lại chưa chuyển.

- Layer-rules fix (16/12): `shell.rs` zoom gọi `facade::appearance_zoom` / `set_appearance_zoom`; `tray.rs` / `shell.rs` dùng `host_core::facade::{tray_state, tray_waiting, autostart, channel}`.
- WP-04.15 mac: `theme_chrome(key, custom_json, random_json)` + `theme_pane(key)` trong `ffi-swift/src/theme.rs` (DTO `ChromeDto` / `PaneDto` export qua `lib.rs`); typealias ở `OrreryBridge/ThemeBridge.swift`.

## MAC-FFI-8 (20/12)

- NTF-003 gom 8 s: `ffi-swift/src/notify_group_ffi.rs` (`notify_group_join(state, at_ms, member) -> NotifyGroupDto` gồm state, merged, done / waiting, names_shown / more, tag `ccm-group|<mốc>`, lead_id; `notify_group_window_ms`, `notify_group_names_shown`) bọc `core_vm::notify::grouping`. Swift `OrreryBridge/NotifyGroupCore.swift` (`NotifyGroup.join`). `FeatureNotify/Notifier.swift::grouped`: event done / waiting join group trước; merged thì 1 thông báo id = tag, thread `group`, title "N xong, M chờ", body tên (max 4 + "+k"), click mở lead (waiting trước), `replaces` = id `session:` của member để poster gỡ bản lẻ. Không merged thì đi `NotifyPolicy` như cũ (giống win: max 3 / project / 60 s + "+N"). Security và error không gom. Win chưa dùng grouping, không đổi.
- PHD-007 / 008: `ffi-swift/src/head_actions_ffi.rs` (`head_actions_plan(ctx, width) -> HeadActionsDto { pinned, hidden, menu }`) bọc `core_vm::workspace::head_actions`. Swift `OrreryBridge/HeadActionsCore.swift`. `PaneHeadPlan.make(..., width:)` lấy `.mode` pin từ core (`chat`), `more` = phím menu mac có (`chat` -> đổi mode, `prompts` -> hàng đợi); `PaneHeader` đo bề rộng bằng `onGeometryChange`, `PaneHeadMenu.entries(..., more:)` đặt mục "Thao tác khác" lên đầu + vạch ngăn. attach / turn / tools / worktree / phone chưa có trên mac nên bỏ qua.
- Provider record lịch sử: `core_store::extra::SessionRecord.provider: Option<String>` (record cũ None, không ghi khi None), `core-monitor publish.rs::record_of` lấy provider agent main (kể cả codex), `persist/history.rs::parse_record` đọc lại; TS `SessionRecord.provider?: Provider`. Mac `FeedRecord.provider` -> `HistoryRow.provider`, `ResumeProvider.resolve(live:recorded:model:)`: live, rồi record, rồi suy từ model. Feed đi JSON nên không cần sửa `history_ffi.rs`.

## MAC-FIX-B8 (21/12)

- `Notifier.observe`: `policy.decide` chạy trước; chỉ `.deliver` mới vào `grouped`, `.hold` không đếm vào nhóm (limit perProject 3 / 60 s áp cho cả event gom). Hết cửa sổ 8 s thì `group` / `groupRefs` xoá ở đầu `observe` (`expireGroup`).
- Reply (ngoại lệ 10): event waiting local khi nhóm đã merge vẫn post thông báo lẻ `session:<ref>` có `reply`, thông báo nhóm chỉ `replaces` member done hoặc remote (không gỡ lẻ của waiting local). Nhóm không có nút reply.
- Post tuần tự: `Notifier.enqueue` nối chuỗi `tail` Task, mỗi Task post theo thứ tự `out` qua `BoundedPost.run` (timeout 5 s mỗi post, post treo không chặn thông báo sau), nên `removeDeliveredNotifications` của nhóm không chạy trước bản lẻ. `flush()` cho test.
- Merge + waiting local: bản lẻ giữ `coalesced: n` của policy (không còn 0). `record_of`: provider lấy từ agent Main có `started_at` sớm nhất, so theo epoch đã parse bằng `core_transcript::time::parse_iso` (offset `+07:00` đúng thứ tự; None / không parse được xếp cuối), hoà thì id nhỏ nhất (`main_provider`); terminal giữ cả Main claude và Main codex không còn phụ thuộc thứ tự chèn.
- Bỏ export ffi `notify_group_names_shown`. Chuỗi `notify.group.waiting.one` ("%d needs you") cho N = 1.
- Treo: `PaneHeadPlan` map `Prompts` thành `more.queue` trùng slot queue trên thanh (file `PaneHead*.swift`, gói MAC-MCP-HEAD đang sửa); `head_actions_plan` tab shell không tính agent và `phone` luôn nil (chưa có dữ liệu), giữ vậy; win còn gọi `host_core::preview::ipc::install` trực tiếp (`apps/win/src/vm/core_source.rs:217`), chưa đổi vì máy mac không compile được win.
