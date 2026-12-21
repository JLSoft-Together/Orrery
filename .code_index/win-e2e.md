# win-e2e: bridge E2E adapter GPUI (WP-09.4, `apps/win/src/e2e`, feature `e2e`)

Giao thức + server dùng chung: `apps/core/crates/{e2e-proto,e2e-host}` (SPEC-09 mục 4.2). Adapter Win chỉ cài `Adapter` + thực thi lệnh trên main thread GPUI. Build: `cargo build --profile qa --features e2e`; không có feature thì không có module, không có server, `kit::e2e::mark` là no-op.

## Luồng

`window/main_win.rs` sau khi mở cửa sổ gọi `e2e::attach(handle, cx)` (chỉ khi env `ORRERY_E2E_TOKEN` >= 16 ký tự). `bridge::start_server` chạy thread `e2e-host` (tokio current_thread) gọi `e2e_host::start` (bind `127.0.0.1`, subprotocol `orrery.e2e.<token>`, 1 client, sandbox = data dir trong temp + `.orrery-e2e-sandbox`, `secretMask`), ghi `<dataDir>/e2e.json` `{port,pid}`. `Bridge::handle` đẩy `Job{work: Work::Cmd(cmd), reply}` qua `async_channel` (`Work::SeedWorkspace` cho `seed workspace`); task foreground `cx.spawn` lấy từng job, chạy `exec::run` (tuần tự), trả reply.

## File

| File | Việc |
|---|---|
| `bridge.rs` | `Env` (env `ORRERY_E2E_{TOKEN,PORT,OUT,ALLOW_OS_INPUT,ALLOW_AGENT_INPUT}`), `start_server`, `attach`, `e2e.json` ghi nguyên tử |
| `ops.rs` | `WinOps: e2e_host::Ops` (xem mục Ops), `mcp_targets_agent` (override `Adapter::targets_agent_pane` cho `Cmd::Mcp`) |
| `seed.rs` | `workspace(ctx, seed, app)` chạy trên main thread: mở session waiting đầu tiên của VM + `new_shell` x (panes + addPane), trả `{panes:[...]}` (shell = `tab-<id>`) |
| `exec.rs` | `run_sync(cmd, ctx, app)` mọi lệnh; `run` thêm `waitFor` async; `Ctx{handle: AnyWindowHandle, out_dir, allow_agent_input}` |
| `registry.rs` | global `Registry`: node theo frame (`Root::render` gọi `begin_frame`), `live()` = node vẽ ở frame hiện tại; mẫu thời gian draw cho `frames` (bỏ khoảng nghỉ >= 250 ms) |
| `mark.rs` | `mark(id, role).label().value().enabled().focused()`: canvas absolute `size_full` ghi bounds lúc prepaint; dùng `.children(mark(..))` |
| `query.rs` | thuần: `glob` (`*`), `forest` (lồng theo bounds), `tree`, `flat_matches`, `pick_one` (`not_found` / `ambiguous`) |
| `input.rs`, `keys.rs` | `Window::dispatch_event` (MouseMove/Down/Up, `PlatformInput::Scroll`), `dispatch_keystroke`, parse `Ctrl+K` |
| `slices.rs`, `probe.rs` | `vm` (snapshot, prefs, page, counts), `status-item` (TrayView ghi ở `os_hub::flush`), `answer` (hàng đợi, `host_pump` Confirm / Pick / SaveAs hỏi trước), `notify-log` (bọc `Notifier` ở `main_win`), `prefs.get/set` |
| `metrics.rs`, `sys.rs` | `rssPrivate` (Windows `GetProcessMemoryInfo.PrivateUsage`), `cpu` (`GetProcessTimes` delta), threads (ToolHelp), handles; non-Windows dev: `ps` |
| `capture.rs` | screenshot: `render_to_image` (feature `qa-shot`) hoặc Windows `PrintWindow(PW_RENDERFULLCONTENT)` + `GetDIBits`; tên file chỉ `[A-Za-z0-9._-]` |
| `wait.rs` | `waitFor` node / metric / idle (idle = không có `Root::render` mới trong ms) |

## Gắn vào Kit

Widget gắn `mark` (id `kit.<kind>.<name>[.<part>]`): button (button), TextInput (textfield, unnamed = `kit.input.text-input`), TextArea, Toggle (switch / checkbox), Select (button + menuitem), Segmented item (tab), TabStrip tab (tab), VirtualList row (row; Command dùng list), Menu item (menuitem), Dialog (dialog), Toast (text). Chưa gắn: Slider, Chip, Banner, Accordion, Tree, Popover, Sheet, ColorPicker, và các view feature tự vẽ (rail, orbit, workspace): thêm `mark` khi feature WP cần id `rail.row.*`, `monitor.card.*`.

## Hành vi cần nhớ

- `type` / `key` đi qua `Window::dispatch_keystroke` (có key_char, qua IME giả của GPUI), không phải commit IME thật. `id` đưa chuột vào node (click) rồi mới gõ.
- Không `id` mà tab đang mở là Session (agent pane) và không có `ORRERY_E2E_ALLOW_AGENT_INPUT` thì `forbidden`.
- `key os:true`, `menu`, `seed` (trừ `workspace`), `terminal.*`, `latency.key`, `ime.replay`, `toast-reply`, `app restart|lag|evict|clock`, `crash where=ffi`, scroll `to: <rowId>` trả `unsupported`. `scroll` trả `offset` = lượng đã gửi (không đọc được offset thật), `dy > 0` cuộn xuống.
- Node ngoài cửa sổ: `click` trả `offscreen` (chưa cuộn vào vùng nhìn).
- `NO_SINGLE`: `boot/single.rs::isolated()` = gate host cũ HOẶC sandbox marker (chỉ build `e2e`); vẫn cần `ORRERY_E2E_NO_SINGLE=1`.
- Test `render_to_image` trên test platform GPUI không có `HeadlessRenderer`: chụp ảnh chỉ kiểm được trên Windows thật.

## Ops dùng chung (WIN-E2E-OPS)

- `app open-link`: `boot::single::deliver_link` = đường link OS tới instance đang chạy (`host_core::links::handle(core, url)` + `OsEvent` qua `event_for_link`); URL không phải link của app thì `bad_args`.
- `app second-instance`: `boot::single::forward_second(args)` dựng `Peer` tới ctl của chính data dir, chạy `core_instance::second_instance` y như tiến trình thứ 2 (`Second::Done` = code 0). Chưa publish ctl (`NO_SINGLE`) thì giả lập: link thành `deliver`, không args thành `ShowMain`. Luôn trả `{exited:true, code}`.
- `mcp`: `HostCore::e2e_mcp` (host-core, feature `e2e`, `mcp/e2e.rs`) đăng ký pane giả `e2e-mcp` (shell) trong `Registry`, đi qua `handle_mcp` `tools/call`, trả `structuredContent`. Core lấy từ `window::visibility::live_core()`. `mcp_targets_agent`: `open_session submit:true` với agent khác shell, và `send_to_session` tới session có `agent != shell` (tra bằng `list_sessions`), bị gate `forbidden` khi chưa `--agent-input`.
- `seed workspace`: xem `seed.rs`; `menu` trả `unsupported`, không có session waiting thì `unsupported`.
- `seed telegram` / `seed phone`: `unsupported` (API base Telegram là const trong `core-desk/src/telegram/api.rs`; phone cần relay + pairing loopback).

Parity Orca (bounds, `DEVIATIONS`) + cảnh ảnh Orca: `win-e2e-orca.md`. Test: `tests/e2e_bridge.rs` (8, qua `run_sync` trên cửa sổ harness + Root fixture, gồm `ids_coverage`), `tests/e2e_socket.rs` (WS thật: token sai, client thứ 2, hello, vm, menu, os key), unit `e2e::*`. Spike + kết luận: `.planning/native-ui/wp/WP-09.4-report.md`.

## Snapshot L4 (WP-09.7, dùng chung win + mac)

| File | Việc |
|---|---|
| `apps/e2e-native/scenarios/shots/scenes.json` | scene (seed, steps, longText, widths), theme (core / legacySample / swatchOnly), set `sample` (3 theme x `shell-empty` x vi x 1280) / `core` / `legacy` / `full`, ngưỡng |
| `lib/shots.mjs` | `expandMatrix`, tên `<scene>--<theme>--<locale>--<width>`, `pixelDiff` (4/255 mỗi kênh), `compareAll` (sha giống thì PASS 100 không gọi python; còn lại `ui-compare.py --json`), `judge`, `recordBaseline`, report |
| `lib/shots-capture.mjs` | `captureEntry`: `prefs.set theme/locale`, `window resize`, `seed`, steps (key / click / type), `waitFor idle`, `screenshot` |
| `shots.mjs` | CLI `list` / `record` / `check` (`--stub`, `--exe`, `--set`, `--scene`, `--theme`, `--locale`, `--width`, `--baseline`, `--out`); report `out/shots/report.json` cạnh shots.mjs |
| `lib/shots-win.mjs`, `shots.mjs --harness` | `captureWin` chạy test `scene_shots` (feature `qa-shot`), không cần exe / seed |
| `apps/win/tests/scene_shots.rs`, `tests/scene_support/` | harness 24 scene tên trùng mac + `win-*`: cửa sổ GPUI x=-30000 (không hiện), dựng `Root` / `ChangesView` / `SettingsView` từ fixture, hook `after` sau frame đầu; ma trận từ `scenes.json` |
| `scenarios/shots/shots-sample.e2e.mjs` | nhóm `shots` cho `run.mjs`; skip khi chưa có baseline |

Luật: PASS khi pixel khác <= 0,3% VÀ điểm `ui-compare` >= 97 (script thu về 180x320, điểm = 50% SSIM khối + 30% cạnh + 20% histogram màu, nên chỉ bắt lệch bố cục lớn). Khác kích thước = FAIL. `record` từ chối `--stub`. Baseline win: apps/win/tests/shots/baseline.

Test trên mac (W1, 21/12): `win-e2e-orca.md` mục cuối.
