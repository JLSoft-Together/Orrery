# ui-api: kênh do host-core xử lý typed (WP-02.17a / d / e, phần shell)

Khung chung: `ui-api.md`. Khác các domain desk (`bind` bọc handler `core-desk`): 101 kênh này chạy trong `host_core::ipc::dispatch(core, page, channel, args)` (handler Rust thật ở `host-core`). Mỗi module có `CHANNELS`, `channels()`, `dispatch(core, page, channel, args)`; `dispatch` đi qua `hostcall::call::<Req, Resp>`: `Req::from_args` lenient -> `to_args` -> host-core -> ép kết quả sang `Resp` để kiểm hình dạng -> trả JSON gốc của host (không rớt field).

| File | Nội dung |
|---|---|
| `apps/core/crates/ui-api/src/hostcall.rs` | `call::<Req, Resp>`, `host_error` (`not ported` / `unknown channel` -> `notFound`, lỗi khác -> `failed`) |
| `apps/core/crates/ui-api/src/shell_files/{mod,types}.rs` | 8 kênh `files_ipc` (`preview-url`, `open-path`, `reveal`, `pick-file`, `pick-files`, `logs`, `bug-report-preview`, `bug-report-save`) + 10 kênh `preview_ipc` (`grant-folder`, `request-access`, `forget-grants`, `full-access`, `list-files`, `watch`, `unwatch`, `changes-watch`, `changes-unwatch`, `project-root`) |
| `apps/core/crates/ui-api/src/chat/{mod,types}.rs` | `ccm:chat`: `ChatReq` (op page / poll / unwatch / export / seek / commits), `ChatReply` chỉ gom field chung (`ok`, `code`, `saved`, `sent`, `path`, `text`, `name`, `label`, `project`, `cut`, `commits`); payload page / poll (turns, items) để thô vì thuộc `core-transcript` đang đổi |
| `apps/core/crates/ui-api/src/remote/{mod,types}.rs` | 31 kênh `ccm:remote-*`: `RemoteStatus` (+ `RemoteDevice`, `RemotePairing`), `RemotePairStart`, `RemoteCheck`, `RemoteRelayStatus`, `RemoteRelayOutcome`, `RemotePushStatus`, `RemoteOutcome`, `RemoteGuardOutcome` (+ `RemoteGuardState`), `RemoteGuestOutcome`, `RemoteInstall`; 3 kênh ngoài danh sách cũ 28: `remote-device-role`, `remote-guest`, `remote-push-clash` |
| `apps/core/crates/ui-api/src/disk_host/{mod,map_types,move_types,clean_types,organize_types,misc_types}.rs` | 51 kênh: `diskmap-*` 19, `diskmove-*` 10, `diskclean-*` 6, `organize-*` 8, `diskapps-*` 5, `diskram-*` 2, `sys-sample` |
| `apps/core/crates/ui-api/tests/contract_host.rs` | bảng `row!` 101 kênh + 150 mẫu `inline()` (Req -> `to_args` khớp, Resp round-trip); so typed với `host_core::ipc::dispatch` trên host thật cho files / preview / chat / disk (`temp` data dir, `FakeUi`); remote không có service nên chỉ kiểm cả hai cùng lỗi |

## Bất biến

- 2026-12-21 WP-02.17g: 40 kênh desk cuối typed bằng `bind` (`qa/`, `release_build/`, `build_check/`, `dev_actions.rs`, `handoff_kit.rs`, test `tests/contract_qa.rs`); legacy 0 (`inventory.lock` = `legacy=0`); Value còn lại: `release-send`, `qa-case-send`, `QaScnSummary.flows`, `QaCase.jank`.
- (cũ) 101 kênh typed, `channels.tsv` legacy 148 -> 47. Lúc đó còn legacy: qa-* 22, release-* 6, build-* 5, dev-* 3, handoff / jin / error-seen / real-paths, capture-guest / capture-rect, prefs / window / zoom (xem `.planning/native-ui/wp/WP-02.17-status.md`).
- Req dùng `obj_req!` / `pos_req!`; số / list / object để kiểu `v` (giữ nguyên `Value`) vì handler host dùng `as_u64` (`f64` sẽ thành `5.0` và `as_u64` trả `None`).
- Resp không ép lại bằng struct khi trả: `call` trả JSON gốc của host sau khi parse thử thành `Resp`; field host có mà struct thiếu thì không rớt, nhưng round-trip test sẽ báo.
- `RemoteStatus.install_fetched` / `guard_rev` / `guest_rev` chỉ có khi service đang chạy (`ctx`); `RemoteRelayOutcome` / `RemoteOutcome` / `RemoteInstall` / `DiskMoveOutcome` gom nhiều hình dạng thành 1 struct với field optional (tập key mở theo nhánh handler).
- Cần `host_core::disk::start(core)` mới có `diskmap-*` (không thì `notFound`); `remote-*` cần `host_core::remote::host::install` (crate-private, chạy qua `services::auto`).
