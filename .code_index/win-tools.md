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
| Run (P9 RUN) | `features/run/`: `view.rs` (detect / configs / devices / history qua `ccm:run-*`, start / stop / reload chỉ khi bấm, log max 5000 dòng, crash group, `crash_prompt` max 30 dòng), `render.rs` |
| Devices (P9 DEV) | `features/devices/`: `dev-snapshot` + `avd-list` gộp bằng `vm/devices_merge.rs`, chọn nhiều, AVD chạy / cold / wipe (wipe qua `window.prompt`), thêm qua Wi-Fi (`dev-connect` / `dev-pair` mã 6 số) |
| Disk (P11 DSK) | `features/disk/`: volume, breadcrumb, danh sách + thanh size, bản đồ (`vm/treemap.rs` squarify max 2000 ô), tìm trong chỉ mục, quét + tiến độ (`diskmap-progress` / `-done`), xoá: chọn -> `ccm:diskmap-delete` (core hỏi xác nhận native, mặc định Thùng rác) |
| History | `features/history/`: `model.rs::derive` (session max 60, heatmap 7x24, thống kê tool) |
| Resources, DevTools | `features/resources/` (`sys-sample`, session sống, port trùng), `features/devtools/` (JWT, Base64, URL, giờ, đếm, UUID; `outputs` thuần) |
| Agent (P8) | `features/agent/`: `plan.rs` (PLN: quét `PLAN-*` …, tick ghi file thật qua `plan_board::write_toggle`, gập file), `picker.rs` (PQ: tìm bỏ dấu, lọc scope, biến `{branch}` `{project}` `{cwd}`, nhãn "Chỉ desktop", Enter chèn không gửi), `queue.rs` (QUE: thêm / lên / xuống / xoá / tạm dừng / điền ngay; lưu `prefs.queues` theo session) |
| Secret guard (SEC) | `features/changes/secret.rs`: Commit -> quét diff staged (`vm/secret_guard.rs`) -> có hit thì dialog: bỏ stage từng file, Huỷ (primary) / Vẫn commit (danger); tắt bằng `prefs.secret_guard` |
| Palette (PAL) | `features/palette/scope.rs`: tab All / Sessions / Commands / Projects có số đếm, Tab đổi, tiền tố `>` `@` `:` `;` (mở picker prompt) `#` (chưa có tìm file); khớp bỏ dấu `vm/fold.rs` |
| Host -> view | `vm/host_tree.rs::apply_host` (trong `VmModel::build`): heads + rail_items thay máy local của `RailTree`, session chỉ-quan-sát được giữ, `waiting` = `header.needs`; không heads thì đường `MonitorState` cũ. `features/inbox/host.rs::overlay`: card local cần entry `host.inbox`. `vm/host_usage.rs::merge`: `host.usage` đè token, giữ messages / limits. `term/marks_strip.rs`: dải lệnh đang chạy / lệnh cuối |
| Quota (QTA) | `vm/quota.rs::observe` (mẫu 60s, giữ 2h, cửa sổ 30 phút, cần resetsAt) -> chip "đầy ~HH:MM" ở statusbar |
| Clash (CLSH-003..005) | `vm/clash.rs` (`ignore_key`, max 200, dọn session đã đóng, `fresh`), popover bỏ qua file, menu "Worktree riêng" -> launcher theo repo |

## Settings (P10)

`features/settings/` khung (WP-08.P10.3): `registry.rs` (`win_env`, `visible_pages`, `lock_of` -> `core_vm::settings::page_lock`, `load_page` alias + `reminders`, `hit_visible`, `first_hit`, `FLASH_MS`), `frame.rs` (header bật / tắt thông báo `settings-notifications`, `locked_view` + nút `settings-locked-open`, nhớ trang cuối vào pref `ccm.settings.page`, card Preview "Dùng bản web cho" `settings-force-web-<route>` chỉ khi `route_gate::gate_open()` = debug), `vm/route_gate.rs` (`NATIVE_ROUTES`, `renderer`, `set_force_web`, pref `ccm.native.forceWeb`); Enter trong ô tìm nhảy hit đầu (`jump_first`). Test `tests/settings_frame.rs`. `features/settings/`: 11 trang (`vm/settings_reg.rs::PAGES`, alias trang cũ, tìm bỏ dấu 30 mục + nhảy + nháy 1.4s). `data.rs` (`page_channels`, `fetch`, `act`, `Then {Store, Refetch, Note}`), `page_general.rs` (ngôn ngữ, agent mặc định, login item, awake), `page_workspace.rs` (secret guard, queue tự điền, prompt CRUD qua `prompts-get` / `-set`), `page_notify.rs` (Telegram bước + bật + gửi thử, điện thoại, toast clash), `page_remote.rs` (bật có xác nhận, thu hồi có xác nhận, thiết bị), `page_more.rs` (account chọn, GitHub, DeepSeek, capture, backup), cập nhật ở trang Giới thiệu: `update_model.rs` (`UpdateSnapshot::from_value`, size 0 thì `percent()` = None, `page_only`, `error_key` -> `upd.error.<mã>` (mã lạ `unknown`), `checked_label`), `update_view.rs` (`update_card`, `update_call` 1 lệnh một lúc, nghe `ccm:update-event` qua `EventBus`, cài là 2 bước `request_install` -> Dialog `update-quit` -> `confirm_install`, Esc đóng dialog trước). Chuỗi `upd.*` ở `apps/win/i18n/r10`; test `tests/update_ui.rs`.

## Invariant

- Không tự gửi prompt: crash, prompt, queue chỉ `insert` (dán, không Enter); queue tự điền chỉ khi lượt vừa xong và `queue_auto`.
- Run / AVD / xoá đĩa / remote chỉ chạy khi chủ nhân bấm; wipe AVD, bật remote, thu hồi máy qua hộp xác nhận.
- Kênh chưa port -> `Load::Failed(NotPorted)` hiện notice, không bịa dữ liệu.
- i18n Round 9 ở thư mục `p8`, `p9`, `p10`, `p11` trong `apps/win/i18n` (mỗi thư mục có en + vi); viết `@` bằng literal `{'@'}`.

## Test

`tests/ui_round9.rs` (Disk xoá đúng selection, Devices gộp + AVD cold, Run theo pane + crash dán không Enter, palette tiền tố + `;`, plan tick file thật, Settings tải kênh + lỗi NotPorted). Unit: `features/agent/picker.rs`, `features/run/view.rs`, `features/changes/secret.rs`, `features/palette/{filter,scope}.rs`, `vm/{treemap,quota,clash,settings_reg,channels}.rs` và các `vm/*` thuần của P8-P11.
