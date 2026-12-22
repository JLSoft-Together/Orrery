# win-tools: P8-P11 của SPEC-08b trong `apps/win` (Round 9)

Trang công cụ, dialog agent, Settings đầy đủ. Dữ liệu qua kênh `ccm:*` của core in-process. Khung app: `win.md`; kit: `win-kit.md`; core: `win-host.md`.

## Kênh core

| Việc | File |
|---|---|
| Gọi kênh | `vm/channels.rs`: `trait Channels { call(channel, args) }`, `ChannelHub(Arc<dyn Channels>)` global, `request(cx, channel, args, done)` (chạy nền rồi `update`), `Load<T> {Idle, Loading, Ready, Failed(ChannelError)}`, `ChannelError {Offline, NotPorted, Failed}` + `key()` (`chan.*`); `FakeChannels` (`with`, `failing`, `set`, `calls`, `called`), `OfflineChannels` |
| Bản thật | `vm/core_source.rs::CoreChannels` = `host_core::ipc::dispatch(core, CallerPage::Main, …)`, chờ core max 5s; gắn ở `window/core_boot.rs` |
| Sự kiện | `EventBus` global; `host/bridge.rs::route_emit` chuyển các tên trong `channels::FORWARDED` (`run-event`, `dev-event`, `diskmap-progress`, `diskmap-done`, `build-event`, `telegram-event`, `phone-event`, `update-event`, `awake-event`, `prompts-changed`, `remote-changed`…) -> `UiCall::Event` -> `channels::publish` |
| Fixture | `vm/fixture_channels.rs::sample()`: dữ liệu mẫu cho Settings, Disk, Run, Devices, Resources (`--fixture`) |

## Trang và dialog (Root)

| Lệnh | File |
|---|---|
| `Command::Tool(ToolCmd)` | `app/commands.rs` (`run`, `devices`, `disk`, `history`, `devtools`, `resources`, `plan`, `prompts`, `queue`); `--page=<id>` / `--overlay=tool:<id>` |
| Điều phối | `app/root_tools.rs`: `ensure_tool_page` (Run lấy cwd pane đang mở, mở lại thì cập nhật root), `run_tool` (trang bật / tắt, dialog qua `open_dialog`), `fill_active_agent` (dán vào pane đang mở qua `PaneInput::insert`, không Enter), `auto_fill_queues` (lượt working -> idle), `sample_quota`, `check_clashes` (toast clash mới khi cửa sổ không focus) |
| Run (P9 RUN) | `features/run/`: `view.rs` (detect / configs / devices / history qua `ccm:run-*`, start / stop / reload chỉ khi bấm, log max 5000 dòng, crash group, `crash_prompt` max 30 dòng), `render.rs` (hàng nút công cụ phát `RunUiEvent::Tool(RunTool, root, config)` -> `Root::open_run_tool` ở `app/root_sheets.rs`). Sheet W11 G11 (config edit, env, i18n, release, preview): `win-run-preview.md` |
| Devices (P9 DEV) | `features/devices/`: `dev-snapshot` + `avd-list` gộp bằng `vm/devices_merge.rs`, chọn nhiều, AVD chạy / cold / wipe (core hỏi, app không hỏi), thêm qua Wi-Fi (`dev-connect` / `dev-pair` mã 6 số). X1: `connect.rs` / `connect_render.rs` (alias, tự nối, discover, nối máy đã lưu, ngắt, sang Wi-Fi, quên; `dev-hold` bật khi trang hiện, `app/root_ops.rs::show_page` gọi `set_shown`); logic thuần `vm/devices_conn.rs`. W7: `install.rs` (`InstallFlow`: `apk-pick` -> `apk-analyze` (bundle: `dev-bundle-info`) -> thẻ xác nhận tên + serial + package + size + OBB, không đọc được package thì chặn -> `dev-install` tuần tự từng máy, core không hỏi nên win hỏi 1 lần; `error_key` map mã lỗi), `files.rs` (`FilesSheet`: tab bộ nhớ chung / file app, `devfs-*`, tiến độ `ccm:devfs-progress` nằm trong `channels::FORWARDED`, id transfer 16 hex, xoá / ghi đè core hỏi), `appdata*.rs` (X1: `AppDataView`, dialog riêng, không phải SheetModel: list / export / import / xoá dữ liệu, DB bảng + query phân trang 200, prefs sửa + khôi phục; handle DB đóng khi back / đổi app / `on_release` / reply muộn; secret che theo mac; logic `vm/devices_data.rs`; core hỏi mọi thao tác ghi). `tools.rs::release_capture` huỷ / bỏ bản quay khi đóng sheet. Mở ở `app/root_sheets.rs::open_device_tool` |
| Disk (P11 DSK) | `features/disk/`: volume, breadcrumb, danh sách + thanh size, bản đồ (`vm/treemap.rs` squarify max 2000 ô), tìm trong chỉ mục, quét + tiến độ (`diskmap-progress` / `-done`), xoá: chọn -> `ccm:diskmap-delete` (core hỏi xác nhận native, mặc định Thùng rác). X3: `OrganizeView` (`organize{,_ops,_render,_lists}.rs`, `vm/disk_organize.rs`): app hỏi 1 lần khi chạy / hoàn tác / bật auto, `Ticket` kiểm lại lúc OK (hộp native không đóng được từ code); xoá rác để `diskmap-delete` hỏi. `AgentDataView` (`agentdata{,_render}.rs`, `vm/disk_agent.rs`): app không hỏi (core hỏi), nút theo `Place::allows`. Test `tests/disk_x3_*.rs`. `sunburst.rs` + `vm/sunburst.rs` (hình học thuần) + `ui/kit/sunburst.rs` (vẽ + hit-test): mode `DiskMode::Sun`, vòng trong = con của thư mục, vòng ngoài = con của max 6 thư mục lớn nhất (`diskmap-children` limit 24) |
| History | `features/history/`: `model.rs::derive` (session max 60, heatmap 7x24, thống kê tool); W7: ô tìm session (bỏ dấu, `vm/fold.rs`), `recap.rs::RecapSheet` (ngày / tuần, `core_vm::derive::recap::build_recap` + `period_totals`, bucket đổi sang `core_store::extra::UsageBucket`, không hiện chi phí). Usage: `features/usage/view.rs` chọn project (`vm/usage.rs::derive_for`, chỉ local, bỏ qua `host_usage::merge` khi lọc) + bảng project (`ProjectRow`, `sorted_rows`) |
| Resources, DevTools | `features/resources/` (`sys-sample`, session sống, port trùng), `features/devtools/` (JWT, Base64, URL, giờ, đếm, UUID; `outputs` thuần) |
| Agent (P8) | `features/agent/`: `plan.rs` (PLN: quét `PLAN-*` …, tick ghi file thật qua `plan_board::write_toggle`, gập file), `picker.rs` (PQ: tìm bỏ dấu, lọc scope, biến `{branch}` `{project}` `{cwd}`, nhãn "Chỉ desktop", Enter chèn không gửi), `queue.rs` (QUE: thêm / lên / xuống / xoá / tạm dừng / điền ngay; lưu `prefs.queues` theo session) |
| Secret guard (SEC) | `features/changes/secret.rs`: Commit -> quét diff staged (`vm/secret_guard.rs`) -> có hit thì dialog: bỏ stage từng file, Huỷ (primary) / Vẫn commit (danger); tắt bằng `prefs.secret_guard` |
| Palette (PAL) | `features/palette/scope.rs`: tab All / Sessions / Commands / Projects có số đếm, Tab đổi, tiền tố `>` `@` `:` `;` (mở picker prompt) `#` (chưa có tìm file); khớp bỏ dấu `vm/fold.rs` |
| Host -> view | `vm/host_tree.rs::apply_host` (trong `VmModel::build`): heads + rail_items thay máy local của `RailTree`, session chỉ-quan-sát được giữ, `waiting` = `header.needs`; không heads thì đường `MonitorState` cũ. `features/inbox/host.rs::overlay`: card local cần entry `host.inbox`. `vm/host_usage.rs::merge`: `host.usage` đè token, giữ messages / limits. `term/marks_strip.rs`: dải lệnh đang chạy / lệnh cuối |
| Quota (QTA) | `vm/quota.rs::observe` (mẫu 60s, giữ 2h, cửa sổ 30 phút, cần resetsAt) -> chip "đầy ~HH:MM" ở statusbar |
| Clash (CLSH-003..005) | `vm/clash.rs` (`ignore_key`, max 200, dọn session đã đóng, `fresh`), popover bỏ qua file, menu "Worktree riêng" -> launcher theo repo |

## Settings (P10)


## Invariant

- Không tự gửi prompt: crash, prompt, queue chỉ `insert` (dán, không Enter); queue tự điền chỉ khi lượt vừa xong và `queue_auto`.
- Run / AVD / xoá đĩa / remote chỉ chạy khi chủ nhân bấm; wipe AVD, bật remote, thu hồi máy qua hộp xác nhận.
- Kênh chưa port -> `Load::Failed(NotPorted)` hiện notice, không bịa dữ liệu.
- i18n Round 9 ở thư mục `p8`, `p9`, `p10`, `p11` trong `apps/win/i18n` (mỗi thư mục có en + vi); viết `@` bằng literal `{'@'}`.

## Test

`tests/ui_round9.rs` (Disk xoá đúng selection, Devices gộp + AVD cold, Run theo pane + crash dán không Enter, palette tiền tố + `;`, plan tick file thật, Settings tải kênh + lỗi NotPorted). Unit: `features/agent/picker.rs`, `features/run/view.rs`, `features/changes/secret.rs`, `features/palette/{filter,scope}.rs`, `vm/{treemap,quota,clash,settings_reg,channels}.rs` và các `vm/*` thuần của P8-P11.

Settings: xem `win-settings.md`.
