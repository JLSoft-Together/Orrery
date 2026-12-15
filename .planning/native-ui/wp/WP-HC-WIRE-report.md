## WP-HC-WIRE: nối view-model Rust vào host-core + façade FFI, phục vụ yêu cầu API của app native

Ngày 2026-12-15, máy mac, model opus. Index: `.code_index/host-core-vm.md` (mới), `host-core-native.md`, `core-vm.md`.
Phạm vi: `apps/core/crates/{host-core,ffi-swift,layer-rules}` + thêm nhỏ ở `core-vm` (`entities/usage.rs`, `state.rs`, test `usage_state.rs`; agent WP-02.11 đã gộp 3 file này vào commit `10e61d0c` của họ). Không đụng `apps/mac`, `apps/win`, `apps/shell`, `core-vm/src/workspace`, `apps/web/src/golden`.

### Từng mục

| # | Việc | Trạng thái | Đóng WP |
|---|---|---|---|
| 1 | Pump gọi `HeaderSlice::derive(&state, wall_ms, &zone)` khi TERMINALS / EXTRAS / SNAPSHOT + tick 1 phút, chỉ gửi khi khác; zone = offset local của OS (`HostZone::local`: mac `localtime_r`, Windows `SystemTimeToTzSpecificLocalTime`) | xong | phần header của WP-02.16 |
| 2 | `MonitorState.usage` (`UsageStore`: buckets thứ tự chèn, thay tại chỗ theo key, roots, scan) + `.history` (sessions, timeline, heatmap, toolStats); `UsageView::compute` khi observe `DerivedView::Usage`, `today` theo zone, tính lại khi đổi ngày | xong | phần usage của WP-02.16; mục "usage / history vào state" còn treo ở WP-02.7 / 02.8 |
| 3 | Rail: `RailContext` (layout + nhãn app gửi lên dạng JSON) -> `build_rail` -> `diff_items`; frame mang `RailFrame { heads, delta }` (heads = cụm / checkout + key item) khi observe `DerivedView::Rail`; `session_of` từ monitor, `probe_facts` đọc `.git` (tuỳ chọn `probeRepos`) | xong | phần rail của WP-02.9 (host) / WP-02.16 |
| 4 | Inbox: `InboxContext` (JSON) + menu thấy trên màn PTY (`TermBoard`) + snooze; `answer_menu(TermMenu) -> AnswerMenu`; `VmHandle::answer_plan(item_id)`; façade `TermHub::menu_choices(owner)`, `answer_menu(owner, item)` chỉ khi app gọi theo cú bấm (ngoại lệ 6) | xong | phần host của WP-02.8 (gom `InboxInput`); `LocalQuestions` mac (WP-06.0 còn thiếu) có nguồn |
| 5 | TermHub: mỗi pane `Track` (`TermModel` + `ShellMarks` + `TermBookmarks` + `MenuState`), `TermEvent::Marks(MarksDelta)` (lệnh xong, id bị bỏ, lệnh đang chạy, bookmark lỗi, `CmdEntry` lịch sử), reattach gọi `reset`; `TermEvent::Ready` có `cols` / `rows` (view chờ `resized` của hub), thêm `TermEvent::Resized` | xong | "Wiring needed" của WP-03.5 |
| 6 | Yêu cầu của win (Round 7 / 8): `facade::config_from(version, args, get)` (không đọc / ghi env), `TermHub::owner_of(pid)` (bảng local trước, rồi hỏi hub), `VmHandle::terminal_of_pid(pid)`, `TermHub::send_keys(owner, bytes)`, `facade::boot_with(core, BootOptions::headless())` tắt Desk + MCP, `pick_core_bin` bản debug lấy `orrery-core` mới nhất của repo | xong | Round 7 #1-#4, Round 8 #2-#5 |
| 6b | Tách TLS để cross-check `x86_64-pc-windows-msvc` không cần `windows.h` | không làm, ghi lý do dưới | - |
| 7 | FFI: `FrameDto` thật (rev, base_rev, full, stale, urgent, slices, id terminal / agent / link đổi, order, `HeaderDto`, `RailFrameDto`, `InboxItemDto`, `UsageViewDto`), `VmHandleFfi` (observe, send, context, answer plan), `TermEventDto` mới, `TermHubFfi` / `TermPaneFfi` mới, `core_prepare_env`, `CoreHandle::boot_with` | xong phần dữ liệu; còn đo S6 | WP-02.16 (trừ đo Instruments) |
| 8 | Thêm theo main (mac): `facade::ipc_dispatch` + `CoreHandle::ipcDispatch(page, channel, argsJson) -> String` (sync, gọi ngoài main thread); `facade::notice_reply` + `CoreHandle::noticeReply(paneKey, itemId, stamp, text)` (item inbox còn đúng stamp, plan `Text`, gõ text + Enter qua `send_keys`, ngoại lệ 10); kênh mới `ccm:files-search [root, query, limit]` (`ipc/search.rs`, max 50); `facade::term_hub` giữ 1 hub / core. Event `run-event`, `dev-event`, `diskmap-*`, `diskclean-progress`, `diskmove-progress`, `release-event` đã đi qua `HostUi::emit` (`HostUiCallback.emit` của mac), không cần observer mới. `prompts-import` / `prompts-export` đã có (`core-desk/src/restore.rs`). `notice_action` chưa làm: action toast là deep link, cần `handle_link` | phần lớn xong | SPEC-00 5.3 `ipc_dispatch`, `notice_reply` |

### Tách TLS (6b)

`aws-lc-sys` (cần `windows.h`) chỉ có trong `apps/win/Cargo.lock`: lock đó lấy `ureq 3.6.0`, bản này đổi feature `rustls` sang `_aws-lc-rs`. `apps/core/Cargo.lock` vẫn `ureq 3.5.1` (`rustls` = `_ring`) nên cây host-core ở đây không có aws-lc. Một feature trong host-core không gỡ được vì `core-desk` (ngoài phạm vi WP này) cũng bật `ureq/rustls`, feature cargo chỉ cộng thêm. Cách sửa cho win (không làm ở đây vì không đụng `apps/win`): `cd apps/win && cargo update -p ureq --precise 3.5.1`, hoặc đổi `core-desk` + `host-core` sang `ureq` `rustls-no-provider` + provider `ring` cài tay. Máy này chưa cài target `x86_64-pc-windows-msvc` nên không chạy thử được cross-check.

### API app native phải đổi

- Rust (win): `TermEvent::Ready { id, pid, cwd, replay, cols, rows }`; biến thể mới `TermEvent::Resized { cols, rows }`, `TermEvent::Marks(MarksDelta)` (match phải thêm nhánh). `facade::Frame` giờ là `VmFrame { frame: core_vm Frame, rail, inbox, usage }` (trước là `{ rev, full, terminals }`), `facade::FrameSink = Box<dyn Fn(VmFrame)>`. `Monitor::pump(sink, PumpConfig)` nhận `Arc<dyn VmSink>`. Thay `std::env::set_var` + `ShellConfig::from_env` bằng `facade::config_from(version, args, &get)`; test headless dùng `facade::boot_with(&core, BootOptions::headless())`; bỏ `dev_core_bin` (host-core tự chọn bản debug mới nhất); thay `owners` 3 s bằng `TermHub::owner_of(pid)`; pane input dùng `TermHub::send_keys(owner, bytes)`; nút "Cần bạn" dùng `TermHub::menu_choices(owner)` + `answer_menu(owner, item)`.
- Swift (mac, sau `node scripts/mac-core.mjs`): `FrameDto` nhiều trường hơn (`baseRev`, `stale`, `urgent`, `slices`, `terminals` = id upsert, `terminalsRemoved`, `terminalOrder`, `agents`, `links`, `header`, `rail`, `inbox`, `usage`); `TermEventDto.ready(id:pid:cwd:replay:cols:rows:)`, `.resized`, `.marks(marks: MarksDto)`; `VmHandleFfi.observe(view: VmViewDto) -> ObserveGuardFfi` (giữ object để còn observe), `send(json:)`, `focusSession`, `setRailContext(json:)`, `setInboxContext(json:)`, `setUsageQuery(json:)`, `terminalsJson(ids:)`, `terminalOfPid(pid:)`, `inbox()`, `answerPlan(itemId:)`; `TermHubFfi.ownerOf(pid:)`, `sendKeys(owner:bytes:)`, `menuChoices(owner:)`, `answerMenu(owner:item:)`; `TermPaneFfi.bookmarks()`, `toggleBookmark(line:)`; `corePrepareEnv(cfg:env:inherit:)`; `CoreHandle.bootWith(desk:mcp:)`. `UsageViewDto.todayVolume`, `ProjectRowDto.volume` (test `no_secret` cấm chữ `token` trong tên trường).
- Rail: app gửi `RailContext` JSON (`tabs`, `panes` theo shape workspace, `activeKey`, `labels`, `tabTitles`, `agentLabels`, `facts`, `runs`, `peers`, `history`, `order`, `probeRepos`) mỗi khi layout / nhãn đổi; frame có `rail.heads` khi cụm đổi, `rail.delta` upsert / remove / order theo key.
- Inbox: menu PTY có `paneKey` = id pane của hub (id trong `Ready`); app map id đó về pane của nó hoặc dùng `paneOf` trong `InboxContext`.

### Test

- `cargo test --locked -j 2 -p host-core -p ffi-swift -p core-vm -p term-core -p layer-rules --no-fail-fast`: 1203 pass, 0 fail (gồm `layer-rules` `facade_exports_only_listed_functions`: thêm `boot_with`, `config_from` vào `FACADE`, `headless` dời sang `config.rs::BootOptions`).
- Test mới: `monitor/vm_tests.rs`, unit `monitor/{rail_feed,inbox_feed,zone}`, `term_hub` + `term_hub/{track,board}`, `config` (lookup, core bin), `ipc/search.rs`, `core-vm/tests/usage_state.rs`, `host-core/tests/native_boot.rs` (boot headless + frame thật, `config_from`), `ffi-swift/tests/native_core.rs` (frame VM, `owner_of`, `send_keys`, bookmark, `ipc_dispatch`, `notice_reply`, `core_prepare_env`).
- clippy `--all-targets --no-deps -D warnings` host-core, ffi-swift, layer-rules: sạch; core-vm chỉ còn 2 cảnh báo ở `js_re.rs` (WIP agent khác).
- `apps/shell` `cargo test --locked -j 2`: 52 pass. Swift smoke (bindings sinh vào `smoke/`): 2/2.
- `npm run qa -- --no-e2e`: cargo + vitest pass; typecheck web đỏ ở `apps/web/src/golden/git.test.ts`, `gitLog.ts` (WIP agent khác).

### Còn thiếu

- Đo S6 (200 event/s, CPU < 5%, Instruments) của WP-02.16: chưa đo. Frame vẫn kèm `Changes` + id; dữ liệu entity lấy qua `terminals_json(ids)` (chưa có DTO entity có kiểu).
- Groups / board (`DerivedView::Groups`) chưa tính ở host.
- `TermEvent::Marks` chưa mang text output lệnh / `agent_prompt`; history chỉ phát ra, host chưa lưu (`cmdHistAdd` vẫn việc của app).
- `InboxPane` (pane failed / asked), loops / stuck / clash vẫn do app gửi qua `InboxContext`.
- `config_from` không ghi env, nhưng `boot` vẫn đọc `CCM_KEYRING_SERVICE`, `CCM_E2E_*`, `CCM_LAYOUT_*` từ env process như trước; `ShellConfig::from_env` vẫn đặt `CCM_LAYOUT_*` khi thiếu.
