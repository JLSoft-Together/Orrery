# ui-api (native UI, P1)

Khung API có type thay kênh `ccm:*` (SPEC-02 mục A). WP-02.1 dựng khung + 2 kênh mẫu cmdhist; WP-02.4 thêm 9 kênh P4 (agent_status, bridge, claude_hooks), `typed` = 11, `legacy` = 395 (406 kênh sau WP-02.2). WP-02.2: ts-rs sinh type TS vào `packages/shared/src/gen/`. Domain khác ở WP-02.3 trở đi.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/ui-api/src/error.rs` | `UiError { code, detail }` (alias `ApiError`), `ErrorCode` (camelCase, `#[serde(other)] Unknown`), `scrub` |
| `apps/core/crates/ui-api/src/args.rs` | `FromArgs` (tham số vị trí `&[Value]`), `nth`, `parse`, `text`, `count` |
| `apps/core/crates/ui-api/src/legacy.rs` | `Legacy::on(channel, LegacyShape, f)` đăng ký handler typed vào `core_desk::Desk`; `adapt` |
| `apps/core/crates/ui-api/src/registry.rs` | `Registry::standard()` đọc `apps/core/crates/ui-api/src/channels.tsv` (406 kênh invoke của shim, `typed` / `legacy`) |
| `apps/core/crates/ui-api/src/cmdhist.rs` | domain mẫu: `CmdHistService`, `register_legacy`, `register`, `CHANNELS` |
| `apps/core/crates/ui-api/src/agent_status.rs` | P4: `ccm:agent-status-watch` (`AgentStatusWatchReq`), `ccm:cli-versions` (`CliVersions`); bọc `core_desk::agent_status` |
| `apps/core/crates/ui-api/src/bridge.rs` | P4: `ccm:statusline-state/enable`, `ccm:hooks-state/set`; enum `LineState`, `HooksState`, `WriteResult`; `BridgeService` |
| `apps/core/crates/ui-api/src/claude_hooks.rs` | P4: `ccm:hooks-list/toggle/test`; `HookRow`, `HooksListResp`, `HookToggleResp`, `HookTestResp` (untagged, lỗi `HookFailure{ok:false,error}`), `ScopeDir` |
| `apps/core/crates/ui-api/src/hostmap.rs` | `from_desk(DeskError) -> UiError`, `typed::<T>(Value)` chuyển kết quả service cũ sang response typed |
| `apps/core/crates/ui-api/tests/contract_p4.rs`, `tests/common/mod.rs` | contract 9 kênh P4: fixture roundtrip, so handler cũ / typed (ca sai tham số, host từ chối, secret mask, event `ccm:agent-status`) |
| `apps/core/crates/core-store/src/resources.rs` | `ResourceReport` + `SessionRes`, `ServerRes`, `ResPort`, `ResourceTotals`, `OutsidePort`, `PortConflict`, `DaemonInfo`; parity với `packages/shared/src/resources.ts` ở `core-store/tests/shared_ts.rs` |
| `apps/core/crates/ui-api/tests/inventory.rs` | danh sách kênh đã khoá trong `inventory.lock` = registry (448 sau merge v120: 42 kênh v120 vào `legacy`, lock 164), ratchet `inventory.lock`, kênh `ccm:` của `Desk::standard` đều có, typed khớp module |
| `apps/core/crates/ui-api/tests/contract.rs` | fixture `tests/contract/*.json` `{args, output}`, `same()`, so handler typed với handler cũ |
| `scripts/ts-gen.mjs` | `node scripts/ts-gen.mjs` chạy `cargo test -p ui-api --lib export_bindings` với `TS_RS_EXPORT_DIR=packages/shared/src/gen` + sinh `index.ts`; `--check` so với bản commit (qa-fast chạy khi đổi `ui-api/src/*.rs` hoặc `gen/`) |
| `packages/shared/src/gen/` | type TS sinh (commit, Q7); `index.ts` export dưới namespace `gen` (`import { gen } from '@ccm/shared'`) để không đụng tên type tay |

| `apps/core/crates/ui-api/src/wire.rs` | WP-02.17a: `ToArgs`, `obj_req!` (Req object từ arg0, field `s`/`f`/`v`, field vắng thì không gửi), `StrArg`, `PreviewFailure`, `PreviewOutcome<T>` (untagged Failed trước Done), `Inner` (giữ `core_desk::Caller` của handler cũ), `bind::<Req, Resp>` |
| `apps/core/crates/ui-api/src/files/`, `apps/core/crates/ui-api/src/tools/` | WP-02.17a: 13 kênh files desk (`ipc_files`) + 15 kênh tools desk (`ipc_tools`) typed; `register` dựng Desk riêng chứa handler cũ rồi `bind` từng kênh; type Resp ở `resp.rs` (`Files*`, `Tools*`) |
| `apps/core/crates/ui-api/tests/{contract_files,contract_tools}.rs`, `tests/pv/mod.rs` | so handler cũ / typed trên cây file thật + host giả `preview.*`, fixture `tests/contract/ccm_<kênh>.json` (ghi lại bằng `CONTRACT_WRITE=1`, đường dẫn thành `<ROOT>` / `<BASE>`) |

## Bất biến

- 28 kênh files + tools (desk) typed theo kiểu bọc: Req typed, handler cũ vẫn là chủ logic, kết quả `Value` ép sang Resp. 19 kênh shell của domain files (`files_ipc` 8, `preview_ipc` 10) và `ccm:chat` (1) còn `legacy`: cần Tauri `AppHandle`, chờ chuyển vào `host-core`.
- `obj_req!`: field vắng không gửi xuống handler cũ (http `body: null` khác vắng); giá trị sai kiểu thành vắng, handler cũ trả `denied` / `Null` như cũ.

- ts-rs là dev-dependency, derive qua `#[cfg_attr(test, derive(ts_rs::TS), ts(export))]`: không tốn gì ở runtime. Type mới đi qua ranh giới UI thêm dòng này; `u64` / `i64` / `serde_json::Number` phải `ts(type = "number")` (ts-rs mặc định `bigint`); field `skip_serializing_if` thêm `ts(optional)`. Không sửa tay file trong `gen/`.
- `cargo test -p ui-api` không có `TS_RS_EXPORT_DIR` ghi vào `ui-api/bindings/` (đã `.gitignore`), bỏ qua.

- `detail` của `UiError` đi qua `scrub`: path tuyệt đối thành `<path>`, `KEY=value` thành `KEY=<redacted>`, max 200 ký tự. Dùng `with_detail` / `invalid` / `failed`, không gán field tay.
- `LegacyShape::Plain`: lỗi thành `DeskError::Failed(<code>)`; `OkError`: `{"ok": false, "error": <code>}` (hình dạng cũ ở `preview/ipc_git.rs`).
- Chuyển 1 kênh: sửa dòng kênh trong `channels.tsv` sang `typed`, thêm vào `CHANNELS` của module, giảm `tests/inventory.lock` cho khớp (test bắt cả 2 chiều).
- `ui-api` phụ thuộc `core-desk`, nên `core_desk::Desk::standard` KHÔNG tự gọi `ui_api::*::register`. Bên nào dựng Desk (apps/win, `ffi-swift`, hoặc glue ở WP-02.3) gọi `ui_api::cmdhist::register` SAU `Desk::standard`; `Desk::on` ghi đè handler, danh sách kênh theo module không trùng.
- `ccm:cmdhist-remove` còn ở `core-desk/src/cmdhist.rs` với Mutex riêng; khi cả 2 bên cùng đăng ký thì add / remove không chung lock. WP-02.3 đã chuyển `ccm:cmdhist-remove` vào `CmdHistService` (cùng lock).
- Request không `deny_unknown_fields`; `FromArgs` lenient giống handler cũ (tham số sai kiểu thành chuỗi rỗng / `None`, handler trả `[]` hoặc `false`).

- 9 kênh P4: request typed qua `FromArgs`, response typed; logic vẫn ở `core-desk` (service trả `Value`, `hostmap::typed` ép sang struct). `core_desk::bridge::{statusline_enable, hooks_set}` được mở `pub` cho việc này.
- `DeskError::Host` (host từ chối / không có) thành `UiError{failed}` rồi `DeskError::Failed("failed")`: nội dung lỗi khác handler cũ (`no host for x`), vẫn là `Err`.
- Contract P4 đặt `CLAUDE_CONFIG_DIR` 1 lần cho cả binary test + `serial()` mutex; không thêm test dùng env khác vào `contract_p4.rs` mà không qua mutex.

## Git + worktree (WP-02.17b)

Xem `ui-api-git.md`.

## Run + devices + preview (WP-02.17c)

Xem `ui-api-run.md`.

## Telegram + accounts + update (WP-02.17d)

Xem `ui-api-tele.md`.

## Disk + agent data (WP-02.17e)

Xem `ui-api-disk.md`.

## Ext, deepseek, backup, release, build, libs, awake (WP-02.17f)

Xem `ui-api-misc.md`.

## Domain P3 (WP-02.3)

Xem `ui-api-p3.md`.

## Workspace client (WP-08.P5.5)

Xem `ui-api-workspace.md`.

## Kênh host-core typed (WP-02.17a / d / e)

Xem `ui-api-host.md` (101 kênh shell: files_ipc, preview_ipc, chat, remote, disk map / move / clean / organize / apps / ram).

## Liên kết

- Spec: `.planning/native-ui/SPEC-02-ui-api-core-vm.md` mục A4, A5, A7; `SPEC-00-architecture.md` mục 3.1, 6.
- `host-core.md` (layer-rules, `RULES` đã có cạnh `ui-api`).
