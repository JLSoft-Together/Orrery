# MAC-N7: agent, điện thoại, Telegram, link mở và đóng pane thật trên mac (2026-12-23)

Luật chung bắt buộc: `.planning/native-ui/mac-kit/rules.md`. Cây làm việc: `/Users/jin/work/web/Orrery` (`master`). Không commit, không sửa `apps/win`. Phần `apps/core` giữ nhỏ nhất có thể, vì máy Windows cũng đang sửa core; ghi rõ mọi file core đã đổi.

## Lỗi đã chứng minh trên app thật (sandbox e2e)

MCP `open_session {agent:"shell"}` trả `{"ok":true,"preset":"shell",...}` nhưng app không mở pane nào, không có `paneId`. Nguyên nhân:

- Bên mở / đóng (`host-core/src/workspace/service/{agent_calls,phone,telegram}.rs`) chỉ đổi `ModelMirror` rồi gọi `UiEffects::workspace_changed`.
- mac: `MacUiHooks.workspaceChanged` và `revealPane` không được gán ở đâu (`AppShell/AppController.swift`, hàm dựng hooks). Windows `WinEffects::workspace_changed` cũng rỗng.
- `Router/WorkspaceMirrorWriter.swift` ghi lại `ccm.workspace.panes` theo layout của mac, nên pane core vừa thêm và `prefill` của nó bị xoá.
- Key lệch nhau: core đặt key riêng cho pane mới, mac dùng `terminals.paneId(tab.id) ?? tab.id` (`AppModel+Core.swift` `corePaneFacts`), `HostIo::pane_link` tra `board.pane(key)` theo id của pty.
- `core-desk/src/mcp/open.rs` chờ `wait_spawn(ticket)`: `TermOpenDto` / `TermOpen` chưa mang ticket nên `paneId` không bao giờ về, và `sessionId` đã hứa với agent (ticket.session_id) không được dùng khi mở claude.

## Cần có sau khi xong

1. Core gom yêu cầu do bên ngoài gây ra (MCP, phone, Telegram, link) thành hàng đợi có max, mac lấy hết mỗi lần `workspaceChanged`. Loại: mở pane term (preset, cwd, resume, ticket, prompt, submit, có reveal hay không), mở file / diff (`open_in_workspace`), đóng pane, đổi tên tab, chuyển pane, hiện pane. Thay đổi do chính mac ghi (`save_panes`) không sinh yêu cầu. Mỗi yêu cầu chỉ được lấy đúng 1 lần.
2. mac thực hiện trên `WorkspaceLayout`: mở tab đúng preset / cwd / resume, truyền ticket để `open_session` trả `paneId`; đóng tab khi `close_session` / phone `ws.close`; hiện pane khi `revealPane`. Nguồn MCP và phone không cướp focus của chủ nhân (giữ như core đang làm: chỉ reveal khi core gọi `reveal`).
3. Pane ở tab nền vẫn phải chạy tiến trình ngay khi agent / điện thoại mở (không chờ chủ nhân bấm vào tab), nếu không `paneId` không về trong `SPAWN_WAIT_MS`.
4. Prompt đi kèm tới đúng pane đó, đúng 1 lần, kể cả khi mirror của mac ghi đè trong lúc chờ pane sẵn sàng.
5. Mirror không làm mất pane core vừa thêm trong khoảng từ lúc core thêm tới lúc mac nhận.

## Tuyệt đối không được phá (docs/core-principle.md)

- Chỉ gửi Enter khi: MCP `open_session` có `submit: true` (ngoại lệ 5), điện thoại (ngoại lệ 7), Telegram theo hành vi core hiện có. Link KHÔNG BAO GIỜ gửi Enter. `session.sendTo` chỉ gõ, không Enter.
- Không thêm đường gõ chữ mới ở Swift: chữ đi qua `Acts::deliver` của core với các điều kiện sẵn có (`ready_to_type`).
- Test có sẵn `only_the_core_principle_exceptions_type_into_a_pane` phải xanh, không nới điều kiện.
- Không ghi prompt vào log, không để prompt trong pref lâu hơn lúc cần gõ.
- `apps/mac/Sources/Router/AppModel.swift` max 300 dòng; file khác max khoảng 400. ffi-swift chỉ dùng `host_core::facade`; hàm facade mới thêm vào `layer-rules/tests/support/rules.rs` và SPEC-00 mục 5.3.

## Test bắt buộc

- Rust (`host-core`): mở / đóng từ từng nguồn sinh đúng yêu cầu; `save_panes` không sinh yêu cầu; lấy 1 lần; hàng đợi có max; prompt sống qua 1 lần `save_panes` rồi gõ đúng 1 lần; link có prompt không Enter.
- Swift: yêu cầu mở / đóng / hiện áp vào layout đúng; tab nền được chạy; ticket được truyền; không cướp focus.
- Live test với core thật: đi hết đường `open_session` tới lúc layout có tab và có pty thật.
- Lệnh: `cargo test --locked -j 4 -p host-core -p ffi-swift -p layer-rules`; `CARGO_BUILD_JOBS=4 node scripts/mac-core.mjs`; trong `apps/mac`: `swift build --build-tests -j 3`, chạy bundle liên quan với `CCM_SHELL_LOG=0`; 4 lint `node scripts/{native-arch-check,lint-ui-strings,lint-feedback,index-check}.mjs`.
- KHÔNG chạy app thật, không đụng `~/Library/Application Support/ccm`. Main sẽ chạy app trong sandbox.

## Báo cáo

`.planning/native-ui/wp/MAC-N7-report.md`: file đã đổi, thiết kế hàng đợi, việc Windows phải nối (hàm facade nào, gọi lúc nào), số test thật, phần chưa kiểm. Cập nhật `.code_index/` (`host-core-workspace.md` hoặc file cạnh nó, `mac-app-wire.md`, max 8 KB / file).

## Nhật ký

- Core: hàng đợi `requests.rs`, giữ pane và prompt qua mirror `mirror_carry.rs`, `TermOpen::Ticket`, facade + FFI `ws_take_requests`; cargo test 3 crate xanh, clippy sạch.
- `mac-core.mjs`: build lại xcframework xong.
- Mac: lấy và làm yêu cầu, tab nền chạy ngay, đánh thức pane parked, mirror có `seq` / `sessionId` / `origin`; bundle liên quan xanh.
- Live test MCP `open_session` / `close_session` với core và pty thật: xanh.
- Tự soát: thêm nhánh cho người ghi pref không qua `save_panes`, chỉ chuyển Running sang Exited; chạy lại test Rust và 5 bundle mac, xanh.
