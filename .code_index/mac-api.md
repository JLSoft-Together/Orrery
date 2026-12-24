# mac-api: ApiGateway + Drop + chuyển vào Applications (WP-06.4, WP-06.10)

Report: `.planning/native-ui/wp/WP-06.4-06.10-report.md`. Index kế: `mac-core.md`.

## ApiGateway (`apps/mac/Sources/OrreryBridge/`)

| File | Vai trò |
|---|---|
| `ApiError.swift` | `AppError` (`denied`, `notFound`, `busy`, `cancelled`, `invalid`, `failed(String?)`, `unknown`); `init(channel: ChannelError)`: `.offline` -> `failed("offline")`, `.notPorted` -> `notFound`, text -> `parse` (JSON `{code, detail}` hoặc dạng `UiError` Display `code` / `code: detail`, token lạ -> `failed(text)`); `wrap` (`CancellationError` -> `cancelled`) |
| `ApiChannels.swift` | `ApiChannel(name, coalesce)`; `ApiCatalog`: P3 = shell 15 (local trừ `pty-endpoint`) + layouts 4 + cmdhist 3 + prompts 4 + restore 2 = 28; P4 = agentStatus 2 + bridge 4 + claudeHooks 3 = 9 |
| `ApiGateway.swift` | `ApiDomain` (actor, 1 domain): `call(channel, args) async throws(AppError)`, channel ngoài domain -> `.invalid`; chỉ kênh `coalesce` (đọc) gom theo `channel + argsJSON`, ghi không bao giờ gom; mỗi waiter 1 continuation, waiter huỷ thì trả `.cancelled` ngay, hết waiter thì huỷ `Task` của flight. `ApiGateway` (struct) giữ 8 domain, `call` tự chọn domain, không có thì `.notFound` |

Bất biến: transport là `Channels` (`FfiChannels` thật, `FakeChannels` / `SlowChannels` trong test). Lỗi Rust `OrreryError::Api{code, detail}` thành `ChannelError.api(AppError)`; `AppError.parse` chuỗi chỉ là dự phòng cho `Unavailable`. Huỷ: `ApiDomain` truyền `CancelToken` xuống `ipcDispatchCancel` (xem `mac-ffi-gaps.md`).

## Drop + move (`apps/mac/Sources/AppShell/`)

- `OrreryBridge/DropPaths.swift` (dùng chung với paste terminal): `extract([URL])` (chỉ file URL, `standardizedFileURL`, bỏ trùng, max 200), `quote` / `text` (shell quote, không Enter).
- `Drop/FileDrop.swift`: `DropSink`, `PaneDropSink(input: PaneInput)`, modifier `.fileDrop(into:sink:targeted:)` (`.dropDestination(for: URL.self)`). Chưa gắn vào view terminal (chờ WP-06.14 router / pane view).
- `Lifecycle/MoveToApplications.swift`: bản Swift của logic "move to Applications" của vỏ Tauri cũ (`shouldOffer`, `target`, `removableOriginal`, `trashPath`, `offer(env:texts:now:)`), `MoveEnv` để test. `Lifecycle/SystemMoveEnv.swift`: FS thật, `ditto`, NSAlert, `remove`. `offer` chép vào `.Tên <stamp>.app` cạnh đích rồi đổi tên, lỗi thì trả bản cũ về, trả URL đích. `AppController+Move.offerMove` chờ core sẵn sàng (+1 s), xong thì `armMove` + thoát qua QuitFlow, bản mới mở sau khi pid cũ chết, bản gốc vào Trash khi thoát được duyệt, chỉ khi `SystemMoveEnv.packaged` (Release, không `CCM_E2E_ISOLATED`).
- Clipboard (text + ảnh PNG) đã có từ WP-06.2 trong `MacUi.swift`, không đổi.
- Power / sleep (5.9): không code Swift, không đăng ký `willSleep` / `didWake` (C7); keep-awake ở host-core.

## Terminal: clipboard, agent trong shell (parity 5.0.1)

- `FeatureTerminal/HubTerminalView+Clip.swift`: Cmd+V = tệp (path đã quote) -> chữ -> chỉ ảnh + pane agent (0x16); chuột phải lên link = copy + `TermNotice.linkCopied`. OSC 52 chỉ ghi clipboard khi pane đang focus.
- `Router/PaneAgent.swift`: agent gõ tay trong shell nhận ra bằng cách đi từ `processId` của session lên pid của shell; chỉ tính lúc Shift / Ctrl+Enter và Cmd+V.
