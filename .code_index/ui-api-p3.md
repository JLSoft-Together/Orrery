# ui-api: domain P3 typed (WP-02.3)

Khung chung: `ui-api.md`. 7 kênh desk legacy còn lại + 16 kênh `LOCAL` của `host_core::ipc` (trước ở `apps/shell/src/ccm.rs`) đều có Req / Resp typed; `layouts` (4) và `cmdhist-list|add` (2) đã typed từ WP-02.1 / 02.17c. Contract 29 kênh (28 theo spec + `ccm:orrery-ready`).

| File | Kênh | Nội dung |
|---|---|---|
| `ui-api/src/cmdhist.rs` | `ccm:cmdhist-remove` | `CmdHistRemoveReq {project, cmd, at}`; `CmdHistService::remove` dùng chung lock với list / add (bản `core-desk` có Mutex riêng) |
| `ui-api/src/prompts/{mod,types}.rs` | `ccm:prompts-get\|set\|export\|import` | `PromptsOp` (tag `op`: upsert / delete / reorder / import) bọc `Lenient`; `PromptDraft` field `Nullable` (null khác vắng); `PromptsReply` = `PromptsFail` hoặc `PromptsOk`; `PromptsExportReply`, `PromptsImportReply`; bọc handler `core-desk::prompts` / `restore` bằng `bind` |
| `ui-api/src/restore.rs` | `ccm:run-state`, `ccm:dirs-exist` | `RunState {first, unclean}`, `DirsExistReq` (arg thô), resp `Option<Vec<bool>>` |
| `ui-api/src/local/{mod,types}.rs` | 16 kênh `LOCAL` | `local::dispatch(core, CallerPage, channel, args) -> Result<Value, UiError>`: `Req::from_args` -> `to_args` -> `host_core::ipc::dispatch` -> `Resp` typed -> `Value`; `PtyEndpoint`; mọi kênh ghi / reply trả `()` (null) |
| `ui-api/tests/contract_p3.rs` | 7 desk | so old / typed 60+ bước (cmdhist, prompts, restore), `prompts-import` 5 file khác nhau, fixture `ccm_<kênh>[.fail].json` ghi bằng `UI_API_RECORD=1` từ handler cũ |
| `ui-api/tests/contract_local.rs` | 16 shell | 2 `HostCore` (FakeUi) chạy cùng chuỗi: output, reply của `AskTable`, hiệu ứng UI (badge, url, nền, picker, clipboard, locale, tray) phải giống nhau; trang `main` / `compact` |

## Bất biến

- `ui-api` giờ phụ thuộc `host-core` (cạnh có trong `layer-rules` `RULES`); `host-core` KHÔNG phụ thuộc `ui-api`, logic 16 kênh vẫn ở `host-core/src/ipc/mod.rs::local`.
- `registry` chỉ chứa kênh `invoke` của shim: 10 kênh `LOCAL` (`appearance`, `badge`, `clipboard-image*`, `locale`, `login-item`, `open-external`, `pick-folder`, `pty-endpoint`, `tray-waiting`) chuyển `typed` + 7 desk = `legacy` 165 -> 148. 6 kênh `send` (`editor-dirty`, `editor-save-reply`, `orrery-reply`, `orrery-ready`, `focus-reply`, `menu-toast-sync`) không có trong registry nhưng có Req typed trong `local::CHANNELS`.
- Chưa nối vào đường chạy thật: `apps/shell` không được phụ thuộc `ui-api` (`layer-rules`), vỏ vẫn gọi `host_core::ipc::dispatch`; glue gọi `ui_api::local::dispatch` + `register` thuộc vỏ native (win / ffi-swift).
- `prompts-set` request: nếu JSON không parse được vào `PromptsOp` thì `Lenient` giữ JSON gốc cho handler cũ quyết (kết quả giống cũ).
- Test: `rd::Host` thêm `restore.saveDialog|openDialog|previous`; `mask` thêm `updatedAt` số.
