# MAC-N7 report

Trạng thái: DONE (code + test tự động). Chưa chạy app thật. Chưa commit.

## Kết quả theo brief

1. Hàng đợi yêu cầu: đạt. Max 64, lấy 1 lần, `save_panes` không sinh yêu cầu.
2. Mac mở / đóng / hiện / đổi tên / chuyển pane thật: đạt. MCP và phone không đổi focus.
3. Tab nền chạy tiến trình ngay: đạt. Live test nhận `paneId` thật từ `open_session`.
4. Prompt đúng pane, đúng 1 lần, sống qua mirror: đạt ở test Rust với `FakeIo`.
5. Mirror không làm mất pane core vừa thêm: đạt.
6. Bổ sung, đánh thức pane parked: đạt cho pane có chữ đang chờ hoặc được core chuyển khỏi Parked.

## Thiết kế

- `service/requests.rs`: so model trước và sau mỗi `pane_action` / `tick`, sinh `Open`, `Close{confirm}`, `Rename`, `Move`, `Show`, `Wake`. Đẩy vào hàng đợi, gọi `changed`, sau đó mới `reveal`.
- `service/mirror_carry.rs`: giữ prefill và pane mới qua mỗi lần nạp lại model. `held` giữ pane tới khi vỏ báo `seq` đã nhận; `closing` chặn pane core đã đóng quay lại từ mirror cũ; `aliases` nối key core với id pty để phone dùng tiếp key cũ.
- `save_panes`: khoá model trước khi ghi pref (trước đây ghi pref trước, tick có thể chen vào).
- `TermOpen::Ticket`: truyền ticket tới pty.
- Mac: `drainPaneRequests` lấy đồng bộ trên main thread, chỉ khoá hàng đợi.

## File đổi

Core (`apps/core/crates`):
- Mới: `host-core/src/workspace/service/{requests,mirror_carry,tests_requests}.rs`, `ffi-swift/src/ws_requests.rs`
- Sửa: `host-core/src/workspace/service/{mod,model,acts,agent_calls,telegram,pane_life,io}.rs`, `host-core/src/{facade,term_hub}.rs`, `host-core/src/term_hub/tests.rs`, `ffi-swift/src/{lib,term}.rs`, `layer-rules/tests/support/rules.rs`

Mac (`apps/mac`):
- Mới: `Sources/OrreryBridge/WorkspaceRequests.swift`, `Sources/Router/{AppModel+WorkspaceRequests,PaneRequestDesk}.swift`, `Sources/FeatureWorkspace/Model/WorkspaceLayout+External.swift`, `Sources/FeatureTerminal/TerminalRegistry+Requests.swift`, `Tests/AppShellTests/{WorkspaceRequestsTests,WorkspaceRequestsLiveTests}.swift`
- Sửa: `Sources/AppShell/AppController.swift` (4 dòng), `Sources/FeatureTerminal/{TerminalRegistry,HubTerminalView}.swift` (3 dòng), `Sources/Router/{AppModel,AppModel+Core,AppModel+Editor,CoreContexts,WorkspaceMirrorWriter}.swift`, `Sources/OrreryBridge/TerminalHub.swift`, `Sources/FeatureWorkspace/Model/WorkspaceLayout.swift`

Tài liệu: SPEC-00 mục 5.3, `.code_index/ws-requests.md`, `lookup-native-mac.md`, `README.md`, Nhật ký trong brief.

## Windows phải nối

1. Khi `UiEffects::workspace_changed` và 1 lần lúc core sẵn sàng: gọi `host_core::facade::ws_take_requests(core)`, làm lần lượt từng `PaneRequest`.
2. `Open` có `ticket`: mở pty bằng `TermOpen::Ticket { preset, cwd, resume, ticket }`, chạy ngay cả khi tab ở nền.
3. Ghi layout bằng `ws_save_panes` với `seq`, `sessionId`, `origin`. Hiện Windows chưa gọi hàm này; ghi thẳng pref thì core coi là không biết hàng đợi và không giữ pane mới.
4. Chưa nối thì hàng đợi chỉ giữ 64 yêu cầu gần nhất, không ảnh hưởng gì khác. `apps/win` chưa được build hay test trong gói này.

## Test đã chạy

- `cargo test --locked -j 4 -p host-core -p ffi-swift -p layer-rules`: xanh. host-core lib 1301 passed, 3 ignored; trong đó `tests_requests.rs` có 15 test. `only_the_core_principle_exceptions_type_into_a_pane` xanh, không sửa.
- Clippy 3 crate, `--all-targets -D warnings`: sạch.
- Tạm tắt `carry` thì 5/15 test mới đỏ, bật lại thì xanh.
- Bundle mac sau lần sửa cuối: AppShell 272, FeatureTerminal 130, FeatureWorkspace 162, OrreryBridge 215, E2EBridge 58 (1 skipped), 0 lỗi.
- FeatureRail 66 và SceneSnapshot 77, 0 lỗi, cũng chạy sau lần sửa cuối.
- Live test: core thật + pty thật, shell gọi MCP bằng curl, `open_session` trả pane id, layout có tab, focus giữ nguyên, `close_session` đóng tab.
- Lint: native-arch-check, lint-ui-strings, lint-feedback, index-check 0 lỗi.

## Khác brief

- Prompt / submit không nằm trong yêu cầu: chữ chỉ đi qua `Acts::deliver`, vỏ không cần biết.
- Test core viết cùng lúc với code, không chạy đỏ trước; thay bằng lần tắt `carry` ở trên.
- `HubPlan.open` giữ `--resume` / `codex resume` (trước đây mất session khi mở lại tab): cần cho pane resume.
- Pane shell có pty đã thoát chuyển sang Exited trong core, để `list_sessions` không báo còn sống.
- Pane kind `run` / `browser`: mac không có, bỏ qua, core tự bỏ pane sau lần mirror kế tiếp.

## Chưa kiểm

- App thật: chưa bấm / nhìn bằng mắt, kể cả hộp hỏi đóng pane bận.
- Prompt tới claude / codex thật; phone, Telegram, link với app thật. Live test chỉ dùng shell, mà MCP bỏ prompt của shell.
- Mở lại đúng tab parked khi resume và đánh thức tab parked: chỉ test với hub giả.

## Rủi ro còn lại

- Nguồn vẫn từ chối pane parked (giữ nguyên theo yêu cầu): phone gửi chữ (`notFound`), MCP `send_to_session` (`target`), Telegram gửi.
- Sau khi mở pane, core biết id pty sau khoảng 400 ms (debounce mirror). `close_session` / `send_to_session` gọi sớm hơn sẽ báo không tìm thấy.
- `active` trong mirror là id nhóm chứ không phải key pane (có từ trước, có test giữ), nên phone / Telegram / link mở vào nhóm đầu, không phải nhóm đang focus.
- Nhiều file agent mở trong cùng thư mục dùng chung 1 tab Files.
- N6 cũng sửa `AppController`, `TerminalRegistry`, `HubTerminalView`: có thể conflict nhỏ.
