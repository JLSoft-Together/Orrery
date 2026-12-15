# WIN-HC-WIRE: apps/win trên host-core mới

## Kết quả

- `apps/win` build lại được. Nguyên nhân chính là `aws-lc-sys` (cần `windows.h`) do `ureq 3.6.0`: đã `cargo update -p ureq --precise 3.5.1` (`apps/win/Cargo.lock`).
- Code win đã dùng sẵn `TermEvent::Resized` / `Marks`, `monitor_attach` còn tương thích nên không lỗi biên dịch khác.

## Đổi

- `src/vm/core_env.rs`: bỏ `dev_core_bin`, `newest`, `apply_defaults` (và `set_var`); thêm `lookup(key)` (default Win đè env).
- `src/vm/core_source.rs`: `host_config` = `facade::config_from(version, &[], &core_env::lookup)`; `CoreSource::headless()` + `boot_with(&core, options)`.
- `src/main.rs`: bỏ gọi `apply_defaults`.
- `src/term/remote.rs`: `PaneHost::send_keys(owner, bytes)` (mặc định false).
- `src/term/hub.rs`: `owner` dùng `TermHub::owner_of(pid)`, `send_keys` dùng `TermHub::send_keys`.
- `src/term/pane_input.rs`: trả lời / ghi chú gõ qua `send_keys`, bỏ attach view + `VIEW_WAIT`.
- `tests/core_host.rs`: boot bằng `.headless()`.

## Test

- `cargo test -j 2`: 429 pass, 0 fail (trước 430; bỏ test `dev_core_bin`).
- `cargo clippy --all-targets --no-deps -D warnings`: sạch (chỉ 1 cảnh báo deprecated trong host-core `remote/relay.rs`, ngoài phạm vi).
- `node scripts/index-check.mjs`: ok.

## Còn lại

- `menu_choices` / `answer_menu` chưa nối: UI win trả lời bằng ký tự phím (qua `send_keys`, chỉ khi chủ nhân bấm), chưa map sang index item.
- `facade::VmFrame` / `Monitor::pump` chưa dùng: win vẫn nhận frame qua `monitor_attach` + `parse_frame`.
- `isolate()` trong `tests/core_host.rs` vẫn `set_var` cho HOME / CLAUDE_CONFIG_DIR (cần để cô lập nguồn monitor).
- Chưa chạy được cross-check `x86_64-pc-windows-msvc` trên máy này.

## Lượt 2: dùng nốt API mới

### Đổi

- `vm/core_source.rs`: bỏ `monitor_attach` + `parse_frame` ở đường Core; `facade::vm(core).start(sink)`, lệnh qua `VmHandle::send`, giữ `ObserveGuard` Header / Rail / Inbox (Usage observe khi trang Usage gửi query). DevCore WS vẫn dùng `parse_frame`.
- `vm/core_feed.rs` + `vm/feed.rs`: `VmFrame` + `snapshot().state` -> `Event` cũ của win (terminal / agent theo id `changes`, activity mới, limits, resources, snoozes, span, usage bucket). `Memo` hash JSON, chỉ gửi span / bucket / limits đổi. Frame `full` = 1 `Event::Snapshot` + `ToolSpans`.
- `vm/host_view.rs` + `SourceMsg::Host` + `VmModel.host`: `stale`, `terminalOrder`, `header`, `rail.heads` / `rail.delta`, `inbox`, `usage` (`today_volume`). `apply` trả "có đổi" để không notify thừa.
- `app/host_ctx.rs`, `host_ctx_core.rs`, `root_host.rs`: gửi `RailContext` (tabs, panes, activeKey, labels, probeRepos), `InboxContext` (`paneOf`) khi layout / vm đổi; usage query `30d` khi mở trang Usage. Chỉ nhớ payload sau khi host nhận (core chưa boot thì gửi lại).
- "Cần bạn": `HubPaneInput::choose` dùng `TermHub::menu_choices` + `answer_menu(owner, item)`; key số = `TermMenuItem.index`, key chữ = nhãn chứa `(y)`; có menu mà không khớp = `Refused`; chưa thấy menu thì `send_keys` như cũ. Chỉ chạy khi chủ nhân bấm (ngoại lệ 6).
- `term/marks.rs::PaneMarks`: `Ready` / `Resized` ghi cols x rows, `Marks` ghi lệnh xong + đang chạy (`TermFeed::marks()`).
- `tests/core_host.rs`: thêm assert frame VM thật tới `MonitorState` (`rev > 0`).

### Test

- `cargo test -j 2`: 447 pass, 0 fail (trước 429; +18 test thuần mới ở feed, host_view, host_ctx, root_host, pane_input, hub, marks).
- `cargo clippy --all-targets --no-deps -D warnings`: sạch (chỉ cảnh báo deprecated rustls trong host-core). `cargo check --no-default-features`: ok.
- `node scripts/index-check.mjs`: ok.

### Còn lại

- Rail / Inbox / Usage của win vẫn dựng từ `MonitorState` riêng; dữ liệu host (`VmModel.host`) mới được lưu + có accessor, chưa thay view. Thay rail bằng `rail_items` và inbox bằng `host.inbox` là việc UI riêng.
- `PaneMarks` chưa có UI hiển thị (chưa có chỗ dùng exit code / lệnh cuối).
- `isolate()` trong `tests/core_host.rs` giữ `set_var`: `HOME` / `CLAUDE_CONFIG_DIR` do core-serve đọc từ env process, `CCM_CODEX` / `CCM_DEEPSEEK` / `CCM_VERIFY_PROCESSES` do boot đọc env, `config_from` không đi qua. Cần host-core nhận lookup cho các khoá này (lỗi phạm vi core, chưa sửa).
- Mỗi frame có slice USAGE gửi lại toàn bộ bucket cho `Memo` lọc (hash từng bucket): ổn với vài nghìn bucket, chưa đo.
- Chưa cross-check `x86_64-pc-windows-msvc`.

## Lượt 3: view đọc từ `VmModel.host`

### Đổi

- Rail: `vm/host_tree.rs::apply_host` (gọi trong `VmModel::build`): `heads` + `rail_items` dựng lại máy local của `RailTree` (project = head, worktree = checkout, session = row có `pane.terminalId`, status theo `RailState`). Session chỉ-quan-sát không có pane vẫn giữ (`adopt`). `tree.waiting` = `header.needs` + peer. Không có heads (DevCore WS) thì đường `MonitorState` cũ. `apply_batch` rebuild khi host đổi.
- Inbox: `features/inbox/host.rs::overlay`: card local Permission / Question / Waiting / Error phải có entry `host.inbox` (đổi kind theo reason, lấy question); card Changes và máy peer giữ nguyên.
- Usage: `vm/host_usage.rs::merge`: `host.usage` (30d) đè token today / week / month / days / models / projects; messages và limits vẫn từ local. `HostView.usage_rev` cho stamp.
- Header: statusbar đếm terminal từ `host.live_terminals()` (needs + running + idle), thêm chip `today_volume()` ("Hôm nay 1.2M").
- `PaneMarks`: `term/marks_strip.rs`, dải góc dưới trái pane terminal: đang chạy (Working) và lệnh cuối (Done / Error + exit + thời gian); `TermFeed::wake` khi Marks đổi. i18n `term.marks.*`, `sbar.todayVolume` (en, vi).
- `HostView`: thêm `header_seen`, `inbox_seen`, `usage_rev`; `RailHeadView` thêm `root`, `checkouts`.

### Test

- `cargo test -j 2`: 459 pass, 0 fail, 1 ignored (trước 447; +12 test thuần ở host_tree, inbox host, host_usage, marks_strip).
- `cargo clippy --all-targets --no-deps -D warnings`: sạch (chỉ cảnh báo deprecated rustls trong host-core).
- `node scripts/index-check.mjs`: ok.

### Còn lại

- Host usage không có messages theo ngày và không có limits: giữ từ local.
- Inbox host-only (clash / stuck / loop / note) chưa có `CardKind` tương ứng nên chưa hiện.
- Rail chưa dùng `rail_order` / group / sub của host (nhóm theo tab); hiện chỉ theo project + checkout.
- Chưa mở app xem bằng mắt (không chụp ảnh).
