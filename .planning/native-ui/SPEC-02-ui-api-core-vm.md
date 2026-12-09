# SPEC-02: `ui-api`, `core-vm`, prefs store, golden vector

Bản 2 (sau R1), 09/12/2026. Phase: P1 (ui-api khung, prefs), P2 (core-vm, golden, pump), P4.0 đến P7 (module bổ sung, mục B1b). Bảng phụ thuộc chuẩn: SPEC-00 mục 3.1. Chốt R1: `reviews/RESOLUTIONS-R1.md`. Nguồn: `PLAN-native-ui.md` mục 2, 4, 6, 7; `DECISIONS.md`; `research/R0-digest.md`. Mọi số đếm chạy bằng `rg` trên nhánh `feat/new_engine_ui` ngày 09/12/2026. Đường dẫn tương đối từ gốc repo.

## 0. Tóm tắt quyết định

| # | Quyết định | Lý do |
|---|---|---|
| D1 | Rust là nguồn type của `ui-api`: struct serde theo domain, sinh TS bằng **ts-rs** vào `packages/shared/src/gen/` | Handler đã là Rust; Swift lấy type qua UniFFI từ cùng struct; tránh 3 bản type tay |
| D2 | Mỗi kênh có **1 handler typed**; kênh JSON cũ `ccm:*` là adapter mỏng gọi cùng handler | Webview fallback và native không lệch hành vi |
| D3 | Type hoá **theo phase dùng tới**: P1 chỉ làm khung + domain của P3, P4, P5; domain còn lại type hoá trong WP ngay trước phase port của nó | Lệch PLAN (PLAN ghi "domain lớn" ở P1), xem mục 9 |
| D4 | Monitor stream: **pump nằm trong `host-core::monitor`** (thread / runtime `host-rt`) nhận `ServerMessage` có type từ `StoreTap`; reducer port từ `patch.ts` + store web nằm ở `core-vm` dạng hàm thuần; đẩy thay đổi theo **revision + delta theo key**, coalesce theo khung hình, event khẩn flush ngay; UI đọc `Arc<VmSnapshot>` bất biến (X2, R1A-15) | Giữ đúng hành vi `connection.ts`, tránh đẩy cả snapshot sang SwiftUI; `core-vm` không có thread để golden chạy thuần |
| D5 | Prefs nằm ở crate mới **`core-prefs`** (không nằm trong `core-vm`) | Bản Tauri cần prefs ở P1, trước khi có `core-vm` (P2) |
| D6 | Prefs v1 giữ **nguyên tên key và nguyên chuỗi giá trị** như localStorage; web giữ API `localStorage`, init script nạp sẵn + shim mirror `setItem` / `removeItem` về Rust. Prefs store Rust là **bên ghi duy nhất**; chỉ 1 instance Vue fallback (X5) | Không phải sửa 87 file; không nháy lúc khởi động; đổi tên để sau (schema 2) |
| D7 | Golden vector: ghi bằng **spy trên chính test vitest gốc** (`ORRERY_GOLDEN=write`), không chép input tay; mỗi case có `env` cố định (TZ, now, locale); 2 tầng `asserted` / `observed` (X14). Module không có test gốc: case viết tay theo hành vi web, `source: handwritten`, review như code (Y13, mục D2). Xuất `apps/core/crates/core-vm/tests/golden/<module>/*.json` | Golden không trôi khỏi test gốc, không ép Rust chép hành vi test gốc không kiểm, không phụ thuộc múi giờ máy xuất |
| D8 | i18n runtime và theme runtime nằm ở crate lá **`ui-base`** (không ở `core-vm`), cùng `secret_mask`, `fold` (X2) và hằng `URGENT_EVENTS` (bảng event Rust -> UI flush ngay, SPEC-00 T7; `ui-api` chỉ re-export, Y7) | `host-core` cần chuỗi tray / menu, `term-core` cần `secretMask` và token, mà 2 crate này không được phụ thuộc `core-vm` |

## A. `ui-api`: API có type

### A1. Hiện trạng (đã kiểm)

| Điểm | Chứng cứ |
|---|---|
| Shim web gọi `ipcRenderer.invoke('ccm:...')`, bundle thành `invoke('ccm', {channel, args})` | `apps/shell/shim/preload.ts` (566 dòng): 404 kênh `invoke` khác nhau, 35 kênh `subscribe`; `scripts/gen-desk-shim.mjs:12-17` |
| `sendSync` đọc map tĩnh `__ccmShell.sync` | `scripts/gen-desk-shim.mjs:21`; map tạo ở `apps/shell/src/window.rs:23-28` (`ccm:core-serve`, `ccm:deepseek-enabled`) |
| Dispatch Tauri: kênh shell trước, rơi xuống Desk | `apps/shell/src/ccm.rs:123` (`dispatch`), nhánh `files_ipc` / `remote` / `disk_*` / `chat_ipc` / `sys_sample` / `preview_ipc` ở `ccm.rs:273-321`, cuối cùng `desk::dispatch` (`ccm.rs:322`); kiểm origin `ccm.rs:326-332` |
| Desk: handler `Fn(&Ctx, &[Value]) -> Result<Value, DeskError>`, tham số theo vị trí | `apps/core/crates/core-desk/src/lib.rs:102` (type `Handler`), `:177-185` (`Caller::call`, `Null` thành `[]`, giá trị lẻ thành `[v]`), `:241` (`Desk::on`), `:291` (`dispatch`), `:283` (`channels`) |
| Đăng ký module | `core-desk/src/lib.rs:202-239` (`Desk::standard`, 34 lời gọi `register`) |
| Handler trả JSON tay, lỗi dạng `{"ok": false, "error": ...}` | ví dụ `core-desk/src/preview/ipc_git.rs:23-25`, `:51-56` |
| Test shim có đủ kênh Desk | `apps/shell/src/desk.rs:180-187` |
| Monitor stream đã có mirror serde + test parity | `core-store/src/event.rs:86-87` (`MonitorEvent`, `deny_unknown_fields`), `:177-183` (`ServerMessage`); macro `record!` sinh `FIELDS` + `deny_unknown_fields` (`core-store/src/macros.rs:10-21`); test `core-store/tests/shared_ts.rs` (210 dòng) so field TS với `FIELDS` (`:103-...`) |

### A2. Bảng domain (đếm thật 404 kênh invoke của shim)

Cách đếm: lấy 404 kênh từ `preload.ts`, tìm literal trong `core-desk/src` (bỏ file test), không thấy thì tìm trong `apps/shell/src`. Desk: 291 kênh; shell: 113 kênh. Desk đăng ký 309 literal `ccm:*`; 18 kênh còn lại không qua shim (MCP / nội bộ, chưa kiểm từng kênh).

| Domain | Module handler | Kênh | Phase dùng | Thứ tự type |
|---|---|---|---|---|
| Prefs (mới) | `core-prefs` | 3 mới | P1 | 1 |
| Cửa sổ, OS, appearance, pty endpoint | shell `ccm.rs` (`ccm:window`, `ccm:zoom`, `ccm:appearance`, `ccm:locale`, `ccm:pty-endpoint`, `ccm:tray-waiting`, `ccm:badge`, `ccm:pick-folder`, `ccm:clipboard-*`, `ccm:capture-*`, `ccm:login-item`, `ccm:open-external`, `ccm:window-bg`) | 15 | P3 | 2 |
| Layouts, cmdhist, prompts, restore | desk `layouts` 4, `cmdhist` 3, `prompts` 2, `restore` 4 | 13 | P5, P8 | 3 |
| Agent status, hooks, statusline | desk `agent_status` 2, `bridge` 4, `claude_hooks` 3 | 9 | P4, P10 | 3 |
| Files (đọc, ghi, watch, explorer) | desk `preview/ipc_files.rs` 13, shell `files_ipc` 8, shell `preview_ipc` 10 | 31 | P6 | 4 (JIT) |
| Tools (search, format, http, check, scripts, i18n scan) | desk `preview/ipc_tools.rs` | 15 | P6, P8, P9 | 4 |
| Git + GitHub | desk `preview/ipc_git.rs` 29, `github` 7 | 36 | P7 | 5 |
| Worktree | desk `preview/ipc_wt.rs` | 20 | P7 | 5 |
| Chat | shell `chat_ipc` | 1 | P8 | 6 |
| Run + build | desk `run` 27, `build_clean` 3, `libs` 2, `release_check` 4, `apk` 3 | 39 | P9 | 7 |
| Devices + capture | desk `devices` 54 (`ipc.rs` 23, `ipc_ext.rs` 25, `install.rs` 4, khác 2), `capture` 5 | 59 | P9 | 7 |
| Layout / Drawable / Flutter preview (port native theo R3 C3, kênh type) | desk `layout` 10, `flutter_preview` 5 | 15 | P9 | 7 |
| Telegram | desk `telegram` | 15 | P10 | 8 |
| Remote + phone | shell `remote/mod.rs` 28, desk `phone` 3 | 31 | P10 | 8 |
| Accounts, DeepSeek (gated), extensions | desk `accounts` 6, `deepseek` 9, `extensions` 9 | 24 | P10 | 8 |
| Update, backup, power | desk `update` 9, `backup` 4, `power` 2 | 15 | P10 | 8 |
| Agent data, resources, sys sample | desk `agent_data` 9, `resources` 1, shell `sys_sample` 1 | 11 | P11 | 9 |
| Disk | shell `disk_map` 19, `disk_move` 10, `disk_organize` 8, `disk_clean` 6, `disk_apps` 5, `disk_ram` 2; desk `disk` 5 | 55 | P11 | 9 |
| **Tổng** | | **404** (+3 prefs) | | |

Push event: 35 kênh `subscribe` trong shim, phát qua `desk::emit_app` (`apps/shell/src/desk.rs:56`). Mỗi domain type hoá luôn event của nó (enum `<Domain>Event`).

### A3. Chọn cách sinh type

| Cách | Ưu | Nhược | Chọn |
|---|---|---|---|
| **ts-rs** (derive `TS`, xuất `.ts` mỗi type) | Đơn giản, chỉ derive; hỗ trợ `serde(rename_all, tag, content, default)`; không phụ thuộc Tauri | Generic / `Value` phải khai báo tay (`#[ts(type = "unknown")]`) | **Có** |
| specta (+ tauri-specta) | Sinh cả hàm gọi | Gắn hệ Tauri, sẽ bị gỡ ở P12; API v2 còn RC (chưa kiểm bản mới nhất) | Không |
| typeshare | Sinh TS + Swift + Kotlin | Swift đã có UniFFI; hạn chế enum có dữ liệu | Không |
| Giữ TS làm nguồn + test parity | Không đổi gì phía web | Mọi struct mới viết 2 lần; Swift viết lần 3 | Chỉ giữ cho monitor (`shared_ts.rs` đã chạy tốt) |

Quy tắc: type monitor (`packages/shared/src/types.ts`) giữ TS tay + `shared_ts.rs`; type `ui-api` mới sinh từ Rust vào `packages/shared/src/gen/<domain>.ts` (commit vào repo), `packages/shared/src/index.ts` re-export. Type TS tay đang có trùng domain (ví dụ `run.ts` 293 dòng, `telegram.ts` 734 dòng, `devices.ts` 130 dòng) được thay dần bằng re-export từ `gen/` trong WP type hoá domain đó.

### A4. Hình dạng crate `ui-api`

```
apps/core/crates/ui-api/
  src/lib.rs          ApiError, Registry, Legacy adapter, UI_API_VERSION
  src/args.rs         FromArgs cho &[Value] theo vị trí
  src/<domain>/mod.rs Req/Resp/Event struct + trait <Domain>Api + register_legacy
  tests/inventory.rs  liệt kê kênh, ratchet
  tests/contract.rs   fixture JSON cũ <-> struct
  bindings/           đầu ra ts-rs (copy sang packages/shared/src/gen bằng script)
```

```rust
pub const UI_API_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    pub code: ApiErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ApiErrorCode {
    Denied,
    NotFound,
    Busy,
    Cancelled,
    Invalid,
    Failed,
    #[serde(other)]
    Unknown,
}

pub trait FromArgs: Sized {
    fn from_args(args: &[Value]) -> Result<Self, ApiError>;
}

pub enum LegacyShape {
    Plain,
    OkError,
}

pub struct Legacy<'a> {
    desk: &'a mut core_desk::Desk,
    module: &'static str,
}

impl<'a> Legacy<'a> {
    pub fn on<Req, Resp, F>(&mut self, channel: &'static str, shape: LegacyShape, f: F)
    where
        Req: FromArgs + 'static,
        Resp: Serialize + 'static,
        F: Fn(&core_desk::Ctx, Req) -> Result<Resp, ApiError> + Send + Sync + 'static;
}
```

Ví dụ domain git:

```rust
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChangesDiffReq {
    pub root: String,
    pub path: String,
    #[serde(default)]
    pub opts: Option<DiffOpts>,
}

pub trait GitApi: Send + Sync {
    fn changes_status(&self, ctx: &Ctx, root: &str) -> Result<ChangesStatus, ApiError>;
    fn changes_diff(&self, ctx: &Ctx, req: ChangesDiffReq) -> Result<DiffText, ApiError>;
}

pub fn register_legacy(l: &mut Legacy, api: Arc<dyn GitApi>) {
    let a = api.clone();
    l.on("ccm:changes-diff", LegacyShape::OkError, move |ctx, req: ChangesDiffReq| a.changes_diff(ctx, req));
}
```

### A5. Một handler, 2 lối vào

| Lối vào | Đường đi | Ghi chú |
|---|---|---|
| Native GPUI | `ui_api::git::GitApi::changes_diff(&ctx, req)` trực tiếp | `Ctx` dựng bằng `HostUi` của `host-core` (SPEC-01) |
| Native SwiftUI | façade UniFFI `ffi-swift` gọi cùng trait, struct có `#[derive(uniffi::Record)]` khi bật feature `uniffi` | Không phụ thuộc UniFFI khi build Windows |
| Webview (Tauri hôm nay, fallback P3 đến P12) | `invoke('ccm', {channel, args})` -> `ccm.rs` -> `Desk::dispatch` -> adapter `Legacy` -> `FromArgs` -> handler -> `serde_json::to_value` | Adapter giữ đúng hình dạng JSON cũ: `LegacyShape::OkError` đổi `Err(ApiError)` thành `{"ok": false, "error": code}` như `ipc_git.rs:23-25` |

Quy tắc chuyển một kênh: (1) viết struct + test contract với fixture output cũ; (2) chuyển thân handler sang hàm typed; (3) thay `desk.on(MODULE, "ccm:x", ...)` bằng `legacy.on("ccm:x", ...)`; (4) ghi kênh vào registry trạng thái `Typed`. Không đổi tên kênh, không đổi hình dạng JSON trong lúc web còn sống.

Kênh shell (113) chuyển vào `host-core` theo SPEC-01 trước rồi mới type hoá; `ccm.rs` cuối cùng chỉ còn một vòng `Registry::dispatch`.

### A6. Versioning và unknown field

| Quy tắc | Cách làm |
|---|---|
| Request từ webview | Không `deny_unknown_fields`; field mới luôn `#[serde(default)]` + `Option` | 
| Response | Thêm field = tương thích; xoá / đổi nghĩa field = kênh mới hậu tố `-v2`, giữ kênh cũ tới khi web không gọi |
| Enum | Luôn có `#[serde(other)] Unknown`; UI hiện `unknown` (khớp quy ước CLAUDE.md "unknown statuses map to unknown") |
| Monitor | Không đổi: `core-store` giữ `deny_unknown_fields` vì là phía phát (`event.rs:86`, `macros.rs:11`); `core-vm` dùng cùng struct trong process nên không có lệch phiên bản |
| Phiên bản | `UI_API_VERSION` trả qua `ccm:prefs-get-all` / init script; web embed so khi nạp, lệch major thì hiện thông báo "cần tải lại" (chi tiết SPEC-07) |
| Secret | Struct response có field nhạy cảm đánh dấu `#[serde(skip_serializing)]` hoặc kiểu `Masked<String>`; test `contract.rs` quét output fixture bằng regex secret của `backup/format.rs:48-49` |

### A7. Test hợp đồng (L2)

| Test | Nội dung | File |
|---|---|---|
| Inventory | Mọi kênh trong shim (`preload.ts`) có trong `Registry` với trạng thái `Typed` hoặc `Legacy`; số `Legacy` chỉ được giảm (ratchet ghi trong `tests/inventory.lock`) | `ui-api/tests/inventory.rs` |
| Contract fixture | Fixture `tests/contract/<channel>.json` = `{args, output}` thu từ handler cũ trước khi chuyển; output deserialize vào `Resp`, serialize lại, so bằng hàm `same()` kiểu `core-store/tests/golden.rs:11-40` (số so theo `f64`, báo field `dropped` / `added`) | `ui-api/tests/contract.rs` |
| ts-rs sạch | `cargo test -p ui-api export_bindings` rồi `git diff --exit-code packages/shared/src/gen` trong `npm run qa` | `scripts/qa-fast.mjs` (thêm bước) |
| Shim còn đủ kênh | Giữ `desk.rs:180-187`, mở rộng sang kênh shell | `apps/shell/src/desk.rs` |
| Parity monitor | Giữ `shared_ts.rs`, thêm `OfficeSnapshot` bỏ (C1), `ResourceReport` type hoá (đang là `Value`, `event.rs`, `MonitorEvent::Resources(Value)`) | `core-store/tests/shared_ts.rs` |

## B. `core-vm`: state UI dùng chung

### B1. Bảng module

Số dòng là file TS nguồn (không tính test). "Test" = số dòng `it(` / `test(` trong file vitest liên quan.

| Module `core-vm` | Nguồn TS / Rust | Dòng | Test vitest | API Rust đề xuất |
|---|---|---|---|---|
| `client` (logic thuần) + `host-core::monitor` (pump) | `apps/web/src/app/stores/connection.ts` (accept / seq / resync `:290-315`, `isUrgent` `:346-366`, `flush` `:368-379`, `schedule` `:381-397`, hằng số `:25-35`); Rust: `core-http/src/tap.rs:42` `StoreTap` (`attach` `:71`, `send` `:80`), `core-http/src/client/mod.rs:39` `ClientMessage` | 636 | `connection.batch.test.ts` 24 | `core-vm`: `SeqGate::accept(&mut self, m: &ServerMessage) -> Accept`, `is_urgent(..) -> bool`, `FlushPolicy::next(&mut self, now_ms, ev_rate) -> Option<u64>` (thuần, đồng hồ tiêm vào). `host-core::monitor::Pump::start(tap: TrustedTap, sink: Arc<dyn FrameSink>) -> Pump` giữ thread, channel, timer |
| `entities` (reducer) | `core/lib/patch.ts:1-61` (`applyPatch`, `applyEntityOps`); `core/stores/terminals.ts` (46, `sanitize` `:20-22`), `agents.ts` (77), `activity.ts` (32, limit 1000 / 500), `toolSpans.ts` (104), `peers.ts` (268), `extras.ts` (46), `favorites.ts` (33) | 667 | `stores.test.ts` 8, `peers.test.ts` 12, `toolSpans.test.ts` 5, `extras.test.ts` 2 | `EntityMap<T: Entity>`: `apply_ops(&mut self, ops: &[EntityOp<T, T::Patch>]) -> KeyDelta`; `MonitorState::apply(&mut self, events: &[MonitorEvent]) -> Changes` |
| `derive::groups` | `core/lib/sessionGroups.ts` (39), `features/monitor/lib/sessionSort.ts` (50), `monitorRows.ts` (89) | 178 | `sessionGroups.test.ts` 5, `monitor/lib/lib.test.ts` 9, `monitorRows.test.ts` 6 | `group_sessions(sorted: &[TerminalRef]) -> Vec<SessionGroup>`; `sort_sessions(list, key: SortKey) -> Vec<Id>`; `monitor_rows(...) -> Vec<MonitorRow>` |
| `derive::header` | `core/lib/headerStatus.ts` (77: `worstLimit` `:20`, `limitRisk` `:48`, `limitsStale` `:74`) | 77 | `settings/lib/headerStatus.test.ts` 13 | `worst_limit(claude, codex) -> Option<WorstLimit>`; `limit_risk(...) -> Option<LimitRisk>` |
| `derive::attention` | `core/lib/attention.ts` (39, `cacheState` `:19`), `features/workspace/stores/attention.ts` (22) | 61 | chưa kiểm | `cache_state(agent, terminal, now_ms) -> Option<CacheState>` |
| `derive::inbox` | `features/click-menu/lib/inbox.ts` (188), `packages/shared/src/inbox.ts` (54) | 242 | `inbox.test.ts` 7 | `inbox_items(state: &MonitorState, menus: &MenuQueue) -> Vec<InboxItem>` |
| `derive::inbox_answer` | `features/click-menu/lib/inboxAnswer.ts` (39) | 39 | `components/InboxAnswer.test.ts` | `inbox_answer_plan(item, entry, running) -> Option<InboxAnswerPlan>`, `clean_answer_text(raw) -> Option<String>`; dùng chung cho nút Send của Inbox và ô trả lời notification (ngoại lệ #10, R3 C6, SPEC-01 mục 13.1) |
| `derive::rail` | `features/rail/lib/railModel.ts` (485: `buildRail` `:344`, `treeIds` `:236`, `tabStopOf` `:253`), `features/next/lib/railLive.ts` (275), `railPeek.ts` (236) | 996 | `rail.test.ts` 50, `railLive.test.ts` 16, `railPeek.test.ts` 27, `railMode.test.ts` 11 | `build_rail(input: &RailInput) -> Vec<RailCluster>`; `rail_items(...)`; `tree_ids(clusters, collapsed: &dyn Fn(&str) -> bool) -> Vec<String>` |
| `derive::usage` | `features/usage/stores/usage.ts` (397, hàm thuần `:41-122`), `packages/shared/src/pricing.ts` (71) | 468 | `usage.test.ts` 21 | `aggregate(buckets: &[UsageBucket], range: Range, metric: UsageMetric) -> UsageView`; `cost(model: &str, tokens: &Tokens) -> Option<f64>` |
| `derive::recap` | `features/history/lib/recap.ts` (170), `toolTimeline.ts` (144) | 314 | `recap.test.ts` 4, `toolTimeline.test.ts` 8 | `recap(history: &[SessionRecord], now_ms: i64) -> Recap`; `tool_timeline(spans: &ToolSpansData, window: Window) -> Vec<Lane>` |
| `derive::status` | `packages/shared/src/{status,agentStatus,toolSummary,sensitive}.ts`; chip workflow `.orrery/status.json` (`features/monitor/lib/agentStatus.ts`, `monitor/stores/agentStatus.ts:51`, event `ccm:agent-status`) | 458 | chưa kiểm số | port 1:1, hàm thuần; `secretMask.ts` port vào `ui-base::secret_mask` (dùng chung với `term-core`, `host-core`) |
| `workspace` | `features/workspace/lib/splitLayout.ts` (428), `layout.ts` (377), `layoutUndo.ts` (85), `layoutPresets.ts` (99), `layoutSnap.ts` (25), `layoutSplitHint.ts` (40), `layoutPaneMenu.ts` (67), `stores/stage.ts` (79); store `stores/workspace.ts` (2 091, key persist `:275-280`, đọc / ghi `:455-463`) | 1 200 lib + 2 091 store | `splitLayout` 24, `layout` 19, `layoutUndo` 7, `layoutPresets` 14, `layoutSnap` 5, `layoutSplitHint` 8, `layoutPaneMenu` 7, `stage` 7, `workspace.test.ts` 102 | `LayoutNode` enum; `split_leaf`, `remove_leaf`, `move_pane`, `dock_tree`, `set_ratio`, `boxes`, `dividers`, `neighbor`, `settle_groups`, `fold_layout`; `WorkspaceModel { panes, tabs, layout, undo: UndoStack }` với `fn dispatch(&mut self, a: WsAction) -> WsChanges` |
| `search` | `core/lib/fuzzy.ts` (140: `fuzzyScore` `:28`, `fuzzyFilter` `:94`, `parseQuickOpen` `:123`), `features/palette/lib/paletteSearch.ts` (93, `fold` `:20-25`) | 233 | `paletteSearch.test.ts` 21, `next/lib/palette.test.ts` 9, `agent-tools/lib/reviewTools.test.ts` 17 (dùng `fuzzyScore`) | `fold(s: &str) -> String`; `fuzzy_score(q, t) -> Option<FuzzyHit>`; `fuzzy_filter(items, q, opts) -> Vec<FuzzyHit>`; `match_files(files, text, opts) -> FileMatch` |
| `diff` | `features/git/lib/diff.ts` (166, `parseUnifiedDiff` `:51`), `diffBlocks.ts` (243, `wordDiff` `:149`, `WORD_DIFF_LIMIT` `:140`, `foldRows` `:217`), `splitDiff.ts` (147, `splitModel` `:45`) | 556 | `diffBlocks` 13, `splitDiff` 15, `diffOpts` 4 (`parseUnifiedDiff` không có test riêng) | `parse_unified_diff(text) -> Vec<DiffFile>`; `change_blocks(&DiffFile) -> Vec<Block>`; `word_diff(old, new, mode) -> (Vec<WordMark>, Vec<WordMark>)`; `split_model(file, blocks, opts) -> SplitModel` |
| `graph` | `features/git/lib/commitGraph.ts` (84, `extendGraph` `:40`, `MAX_LANES` 30) | 84 | `commitGraph.test.ts` 7 | `extend_graph(state: GraphState, commits: &[CommitLink]) -> (GraphState, Vec<GraphRow>)` |
| `ui-base::i18n` (không ở `core-vm`, D8) | `apps/web/src/i18n/index.ts` (26), `en.ts` + `vi.ts` + ~15 file `i18n/*.ts` theo feature; 8 452 key mỗi locale (`i18n/__snapshots__/keys.*.txt`); 50 chuỗi literal `{'...'}`; không có linked message `@:` | | `keys.snapshot.test.ts` 2, `messages.test.ts` 1 | `I18n::load(json: &str) -> I18n`; `fn t(&self, key: &str, args: &[(&str, Arg)]) -> Cow<str>`; `fn tc(&self, key, n: i64, args) -> Cow<str>` |
| `ui-base::theme` (không ở `core-vm`, D8) | `apps/web/src/core/lib/themes.ts` (87), `packages/mist-tokens/{tokens.css 258, palettes.css 376, palettes.ts 180}`; nguồn JSON do SPEC-04 xuất | | `themes.test.ts` 15, `next/palettes.test.ts` 14, `customTheme.test.ts` 17 | `Theme::load(json) -> Theme`; `fn color(&self, token: Token) -> Rgba`; `fn derived(&self) -> DerivedColors` (hover, pressed, contrast) |

Ngoài phạm vi SPEC-02: `features/click-menu/lib/termMenu.ts` (191, 19 test), `shellMarks`, `terminalProblems` thuộc `term-core` (SPEC-03); token / i18n xuất JSON thuộc SPEC-04; highlight tree-sitter thuộc crate `core-syntax` (SPEC-00, SPEC-04).

### B1b. Module bổ sung cho P4.0 đến P7 (X19, X23)

Tên module lấy từ cột Rust của SPEC-08a (dòng parity nêu hàm cụ thể và file TS nguồn); bảng này chỉ chốt chỗ đứng, phase và WP. Mọi module là hàm thuần + golden spy từ test vitest gốc (mục D).

| Module `core-vm` | Phase | Nguồn chính (theo SPEC-08a / SPEC-01 mục 13) | WP |
|---|---|---|---|
| `derive::remote_summary` (dựng summary, `summaryHash`, `rev`, ops patch) | P4.0 (dời từ P10, X23) | `features/remote/lib/remoteSummary.ts` (`buildSummary` `:88`), `remote/composables/useRemoteSummary.ts`; golden hợp đồng 10 trạng thái workspace, so JSON với `remote/workspace.rs` (`rev_of`, `snapshot_event`, `patch_event` `:44-56`) | 02.18 |
| `notify::rules`, `notify::break_reminder`, `derive::counts`, `derive::away`, `derive::resources`, `toasts`, `share_mode`, `remote::{push, guard}` | P4.0 | SPEC-01 mục 13 D1, D2, D4, D7, D10, D12, D14, D23 (D22 `derive::status` ở WP-02.8) | 02.18 |
| `derive::board`, `derive::compact`, `derive::quota`, `derive::phone_chip`, `menu_queue`, `nav`, `sys_sample`, `cli_version`, `agent_touches` | P4 | SPEC-08a nhóm Monitor + rail | 02.19 |
| `derive::{groups, header, attention, inbox, status}` | P4 | SPEC-08a Monitor (header, board group, Inbox, chip workflow D22) | 02.8 |
| `workspace::{layout, layout_undo, stage, stage_list, presets, templates, projects, keys, drag, drop_compass, close, focus, overview, launch, launch_shell_with, head_actions, pane_menu, pane_state, tab_menu, split_hint, explorer_pin, insert_into, open_changes, persist}`, `file_links::hover`, `checks` | P5 | SPEC-08a nhóm Workspace (`overview` thay Mission Control bằng `PaneOverview`, X20) | 02.11 mở rộng, 02.20 |
| `explorer::{changes, changes_scheduler, check_entry_name, menu, tree_width}`, `file_icons::resolve`, `editor::{session, autosave, colors, declaration_query, edit_block, encoding, find, keys, minimap, outline, pane_menu, problems, send_selection}`, `search_view`, `json_tree`, `http_file`, `markdown::sync`, `todo_view` | P6 | SPEC-08a nhóm Files; span màu do `core-syntax`, không ở `core-vm` | 02.21 |
| `git_view::*`, `git_refs::*`, `diff::{block_patch, first_changed_line, fold_rows, map_row, split_modified, text_diff}`, `diff_comments::{build_prompt, reconcile}`, `merge::{parse_conflicts, resolve_conflict}`, `pr::*`, `worktree::*`, `overlap::who_is_editing` | P7 (`overlap::who_is_editing` dùng từ P4.0 cho MCP) | SPEC-08a nhóm Git | 02.22 |

### B2. Gập dấu tiếng Việt

`paletteSearch.ts:20-25`: `toLowerCase()` -> `normalize('NFD')` -> bỏ `\p{M}` -> `đ` thành `d`. Rust hiện có `core-sources/src/prompt_search/nfc.rs:67` (`fold_text` = NFC + lowercase), **không** bỏ dấu nên không dùng lại được. Đề xuất dùng crate `unicode-normalization` (MIT / Apache-2.0) cho NFD + bảng `General_Category=Mark`; golden test gồm chuỗi tổ hợp sẵn và tổ hợp rời (Telex trên macOS sinh NFD).

### B3. Luồng monitor trong process

```
core-store Store --listener--> TrustedTap (core-http/tap.rs) --Arc<ServerMessage>--> host-core::monitor::Pump (host-rt)
   Pump: core_vm::SeqGate kiểm seq, core_vm::is_urgent phân loại, gom batch theo core_vm::FlushPolicy
   Pump gọi core_vm::MonitorState::apply (thuần) -> Changes -> derive (lười, theo revision) -> Arc<VmSnapshot> + Frame
   Frame -> GPUI: Entity<VmModel>.update + cx.notify   |   Swift: VmObserver.on_frame(FrameDto)
```

| Hạng mục | Thiết kế |
|---|---|
| Nguồn | `StoreTap::attach` (`tap.rs:71`) trả snapshot + đăng ký listener cùng lúc nên không hở event. Hôm nay listener nhận `Arc<str>` (JSON); thêm `attach_typed` nhận `Arc<ServerMessage>` để khỏi parse lại (đổi trong `core-http`, WP-02.7). Shell đã nhận `StoreTap` qua `TapSink` của `run_embedded` (`core-serve/src/lib.rs:70`; dùng ở `apps/shell/src/remote/ctx.rs:74`) |
| Seq | Giữ đúng `connection.ts:290-315`: `direct` bỏ qua seq; snapshot đặt lại; lệch `seq` thì gửi `ClientMessage::Resync` qua `StoreTap::send` và bỏ event tới khi có snapshot |
| Mất event | Channel trong process có giới hạn 4 096 message; đầy hoặc broadcast trả `RecvError::Lagged(n)` thì bật cờ `need_resync`, bỏ message, state đánh dấu **stale** (UI hiện trạng thái cũ kèm dấu stale theo CLAUDE.md), Pump gửi `resync` và tự lấy snapshot mới, xoá stale khi snapshot về. Không chặn thread của store (R1B-14) |
| Khẩn | Port `isUrgent` (`connection.ts:346-366`): terminal / agent có `status` thuộc `waiting`, `error`, `completed`, hoặc trùng pane đang focus / agent đang chọn. `focused_terminal_id`, `selected_agent_id` do UI đặt qua `Pump::set_focus` |
| Nhịp flush | Không khẩn: 16 ms khi cửa sổ hiện (khớp `requestAnimationFrame`), `HEAVY_FLUSH_MS` 300 ms khi tải nặng, `HIDDEN_FLUSH_MS` 1 000 ms khi ẩn (`connection.ts:33-34`). Khẩn: flush ngay. Tải nặng vào khi ≥ 20 event/s hoặc ≥ 10 event trong 250 ms, ra khi < 8 event/s (`connection.ts:29-32`, `noteRate` `:323-344`). Snapshot luôn flush ngay |
| Ẩn cửa sổ | UI gọi `Pump::set_visible(false)`; Pump vẫn giữ state đúng nhưng chỉ phát Frame 1 lần / giây, và không tính model dẫn xuất nào không có observer (C15: CPU khi ẩn < 1%) |

### B4. Cơ chế đẩy thay đổi

```rust
pub struct Rev(pub u64);

pub struct KeyDelta {
    pub upserted: Vec<Arc<str>>,
    pub removed: Vec<Arc<str>>,
}

pub struct Changes {
    pub terminals: KeyDelta,
    pub agents: KeyDelta,
    pub links: KeyDelta,
    pub activity_appended: u32,
    pub slices: SliceMask,
}

pub struct Frame {
    pub rev: Rev,
    pub base_rev: Rev,
    pub full: bool,
    pub changes: Changes,
    pub terminal_order: Option<Vec<Arc<str>>>,
    pub order_changed: bool,
    pub header: Option<HeaderSlice>,
    pub urgent: bool,
}

pub trait FrameSink: Send + Sync {
    fn on_frame(&self, frame: Frame);
}

pub struct VmSnapshot {
    pub rev: Rev,
    pub stale: bool,
    pub state: Arc<VmState>,
}

pub struct Pump { }

impl Pump {
    pub fn start(tap: TrustedTap, sink: Arc<dyn FrameSink>) -> Pump;
    pub fn snapshot(&self) -> Arc<VmSnapshot>;
    pub fn set_focus(&self, terminal: Option<&str>, agent: Option<&str>);
    pub fn set_visible(&self, visible: bool);
    pub fn observe(&self, view: DerivedView) -> ObserveGuard;
    pub fn send(&self, m: ClientMessage) -> Result<(), VmError>;
}
```

`Pump` ở `host-core::monitor` (D4); `Frame`, `FrameDto`, `VmState`, `VmSnapshot` ở `core-vm`. **Bảng này là nguồn duy nhất của `Frame` / `FrameDto`** (R1A-26): SPEC-05, SPEC-06 dùng đúng các trường `rev`, `base_rev`, `full`, `terminal_order`, `order_changed`, `header`; gộp nhiều frame thì giữ liên tục `base_rev -> rev`, lệch thì yêu cầu frame `full`. Snapshot xuất bằng `ArcSwap<VmSnapshot>` mỗi rev: UI đọc không khoá, pump không chờ UI (R1A-15); chi phí sao chép thấp vì entity là `Arc<T>`.

| Điểm | Quy tắc |
|---|---|
| Revision | Mỗi slice (terminals, agents, activity, usage, rail, inbox...) có `Rev` riêng; model dẫn xuất nhớ `Rev` đầu vào, chỉ tính lại khi đầu vào đổi (memo) |
| Entity bất biến | Giá trị trong `EntityMap` là `Arc<T>`; patch không chạm field nào (`touches` ở `patch.ts:15-24`) thì giữ nguyên `Arc` và không vào `KeyDelta` (giống `applyEntityOps` bỏ op thừa) |
| GPUI | `apps/win` bọc `Pump` trong `Entity<VmModel>`; `FrameSink` gửi `Frame` qua `async_channel` về main thread, `VmModel` lấy `Pump::snapshot()` (Arc, không khoá), `cx.notify()` chỉ khi `changes` khác rỗng. Row view dùng `KeyDelta` để chỉ notify row đổi |
| SwiftUI | `ffi-swift` chuyển `Frame` thành `FrameDto` (UniFFI record): chỉ row trong `upserted` (đã map sang `TerminalRowDto`, `AgentRowDto`, `RailRowDto`...), danh sách id `removed`, các slice nhỏ đổi (header, counts). Swift giữ `@Observable final class RowModel` cho mỗi id, sửa field tại chỗ trên `@MainActor`; view list chỉ phụ thuộc mảng id nên thêm / bớt mới vẽ lại list. Không bao giờ gửi cả snapshot, trừ lần đầu và sau resync |
| Model dẫn xuất qua FFI | Swift đăng ký `observe(DerivedView::Rail)`; chỉ view có observer mới được tính và gửi trong Frame; rail gửi dạng diff theo `RailItem.id` |
| Đo | Spike S6: 2 000 event/s không giật, CPU < 5% ở 200 event/s; đếm số `FrameDto` / giây và byte qua FFI trong log debug |

### B5. Workspace model

- Port `splitLayout.ts` 1:1 (thuần, 24 test): `LayoutNode` = `Pane { key }` | `Split { dir, ratio, a, b }` | `Group { group, node, name, tone, folded }` (`splitLayout.ts:3-6`), hằng `MIN_RATIO` 0.15, `MAX_RATIO` 0.85, `MIN_PANE` 220x140 (`:25-26`, `:61`).
- Serde của `LayoutNode` phải đọc / ghi đúng JSON hiện lưu ở `ccm.workspace.panes` (`workspace.ts:275`) để Tauri và native dùng chung layout trong lúc strangler; `isLayout` (`:221`) thành hàm validate khi load.
- `workspace.ts` 2 091 dòng không port nguyên khối: tách 3 phần (a) state thuần + action (`WsAction`) vào `core-vm::workspace`; (b) phần gọi PTY / Desk và instance sống của model ở `host-core::workspace::service::WorkspaceService` (thư mục `apps/core/crates/host-core/src/workspace/service/`, chủ duy nhất SPEC-01 WP-01.14; X4, SPEC-01 mục 5.3), một bản cho 2 nền tảng; UI chỉ observe + gửi `WsAction`, hiệu ứng UI qua `UiEffects`; (c) phần chỉ có ở Vue (DOM, focus, drag preview) bỏ. Danh sách action lấy từ `workspace.test.ts` (102 test) làm golden theo kịch bản (chuỗi action, state cuối).
- Undo: `layoutUndo.ts` (85) port thành `UndoStack<LayoutNode>` giới hạn số bước giống TS (chưa kiểm số).

### B6. i18n runtime (`ui-base::i18n`)

Nằm ở `ui-base` để `host-core` (tray, menu, dialog, notification) và UI dùng chung từ P1 / P2 mà không phụ thuộc `core-vm` (D8, SPEC-04 mục 4.6).

| Điểm | Quy tắc |
|---|---|
| Nạp | JSON phẳng `{key: message}` mỗi locale, do SPEC-04 xuất từ `en.ts` / `vi.ts` + file feature; nhúng vào binary (`include_str!`), chọn locale từ pref `ccm.locale` (mặc định `vi`, `i18n/index.ts:8-18`), fallback `en` (`:23`) |
| Interpolation | `{name}` thay bằng arg; `{'x'}` là literal (50 chỗ); thiếu arg giữ nguyên `{name}` như vue-i18n |
| Plural | Tách theo ` | `; chọn index theo luật mặc định vue-i18n: 2 dạng thì `n == 1` lấy dạng 0, còn lại dạng 1; 3 dạng thì 0, 1, ≥ 2. Có `{n}` / `{count}` ngầm. Luật này phải xác nhận lại bằng golden (chưa kiểm mã vue-i18n bản đang dùng) |
| Hiệu năng | Parse message 1 lần lúc nạp thành `Vec<Part>`; `t()` không cấp phát khi không có arg |

### B7. Theme runtime (`ui-base::theme`)

Nằm ở `ui-base` để `term-core::palette` và UI cùng đọc (D8). Đọc token JSON (SPEC-04 xuất từ `tokens.css`, `palettes.css`, `themes.css`), resolve `var()` lồng nhau lúc build, runtime chỉ còn bảng `Token -> Rgba` cho 22 theme + 4 alias (C3, R3 C1), kèm nhóm **shape theo theme** (bo góc, mật độ, khoảng cách, viền) để 15 theme cũ mang cả hình dáng lên khung next (R3 C2; schema và nguồn CSS classic ở SPEC-04). Màu dẫn xuất (hover / pressed / contrast text / status) port từ `themes.ts` + `customTheme` (17 test) để theme tuỳ chỉnh (`ccm.next.custom`) ra cùng màu trên 2 nền tảng. Test contrast WCAG cho cặp chữ / nền chính. Chủ WP duy nhất: SPEC-04 WP-04.2 (R3, Z3); SPEC-02 không có WP theme riêng.

### B8. Test `core-vm`

| Lớp | Nội dung |
|---|---|
| Golden (L1) | Mục D |
| Replay | `core-store/tests/replay/*` + `core-store/tests/golden/{demo-30x6,monitor-fixture}.json`: chạy toàn bộ ServerMessage qua `MonitorState::apply`, so state cuối với snapshot cuối của trace |
| Fuzz nhẹ | `proptest` cho `apply_ops` (upsert / patch / remove ngẫu nhiên) so với mô hình đơn giản; cho `split_leaf` / `remove_leaf` (cây luôn hợp lệ theo `is_layout`) |
| Pump | Test thời gian giả trên `FlushPolicy` thuần (`core-vm`) và trên `Pump` (`host-core`): khẩn flush ngay, không khẩn gom 16 ms, ẩn 1 000 ms, vào / ra tải nặng đúng ngưỡng; port 24 case của `connection.batch.test.ts` |
| Mất event | Tiêm `RecvError::Lagged(n)` và channel đầy: gửi `resync`, `VmSnapshot.stale == true` tới khi có snapshot, sau đó `false` (R1B-14) |
| Snapshot | UI đọc `snapshot()` trong lúc pump ghi 2 000 event/s: không khoá chờ, không thấy state nửa vời (rev đơn điệu) |

## C. Prefs store

### C1. Hiện trạng

- 87 file trong `apps/web/src` (bỏ test) gọi `localStorage`; 190 chuỗi `ccm.*` khác nhau, trong đó 3 tiền tố động (`ccm.promptQueue.`, `ccm.diffComments.`, `ccm.backup.`) và 1 dạng `ccm.http.env:<dir>` (`features/files/components/HttpPanel.vue:32`). PLAN ghi ~191; khớp sai số.
- Mỗi store tự viết `read` / `persist` bọc try / catch (ví dụ `core/stores/settings.ts:27-41`, `workspace.ts:455-463`).
- Đã có tiền lệ import localStorage ở Rust: `apps/shell/src/webstorage.rs` (đọc LevelDB / file export, `prelude` ghi vào localStorage trước khi page chạy ở `:123-128`, marker `PAGE_MARKER`, giới hạn 5 000 key / 32 MB ở `:11-12`, `bounded` `:16-25`).
- Backup đang eval JS để đọc localStorage: `backup.readLocal` -> `apps/shell/src/hosts.rs:48` / `:335`; phân nhóm key bằng regex ở `core-desk/src/backup/format.rs:44-48`.
- `sessionStorage` dùng ở 9 file (workspace, stage, ui, railSnooze, turnEdits, promptQueue, resumeSchedule...): là state theo cửa sổ, **không** migrate.

### C2. Nhóm key theo feature (đếm literal theo thư mục, 1 key có thể nằm ở 2 nhóm)

| Nhóm | Số | Key (rút gọn `ccm.`) | Mang sang native |
|---|---|---|---|
| `core/stores` (settings, ui) | 61 | `theme`, `themeBase`, `themeFollow`, `themeMigration`, `locale`, `font.ui`, `font.code`, `font.codeSize`, `density`... `notify.*` (8), `stars`, `starsFx`, `starsPanels`, `sound`, `clickMenu`, `menuToast`, `secretGuard`, `autoSave`, `autoSaveDelay`, `shellIntegration`, `shellDone`, `shellDoneSeconds`, `stuckMin`, `contextWarn`, `budget`, `taskbarBadge`, `monitorMode`, `monitor.groupBy`, `view`, `sessionTab`, `panels`, `panelSize`, `pinned`, `hideFinished`, `hideTools`, `keyHints`, `minimap`, `fileIcons`, `footerSys`, `launchTerminal`, `worktreeCopy`, `workspace.dim`, `devPreview.autoOpen`, `breakReminder`, `compactAuto`, `agentShim`, `activityPage`, `cmdPanelOpen`, `freqCmds.show`, `bugReport.nudge`, `dust`, `office`, `mapLayout`, `mapLayout.v53`, `mapView` | Có, trừ `office`, `mapLayout*`, `mapView` (C1) |
| `workspace` | 20 | `workspace.panes`, `.recent`, `.preset`, `.last`, `.projectMru`, `.startedProjects`, `.restoreMode`, `.sidebar`, `.focusTabs`, `.explorerOpen`, `.recentScripts`, `.loginHintOff`, `layoutGroups`, `launchTemplates`, `projectDefaults`, `freqCmds`, `next.splitHintSkip`, `ws.layoutMode`, `ws.stageCount`, `ws.stagePair` | Có |
| `agent-tools` | 13 | `prompts`, `prompts.hiddenSamples`, `prompts.samplesOff`, `promptQueue.<id>`, `resumeText`, `resumeSchedule`, `review.seen.v1`, `turnEdits`, `planBoard.pending`, `notes.mode`, `clash.ignored`, `contextWarned`, `workspace.autoInsert` | Có |
| `core/lib` | 12 | `nextTheme`, `next.custom`, `next.motion`, `next.railGroup`, `next.randomPalette`, `next.clearTerm`, `next.explorerPinned`, `next.explorerWidth`, `density`, `shareMode`, `uiGeneration`, `uiMigration` | Có, trừ `uiGeneration`, `uiMigration` (C2) |
| `settings` | 10 | `settings.page`, `settings.size`, `setupDone`, `setupChip.hidden`, `tourDone`, `tourWorkspaceDone`, `bugReport.seen`, `backup.tokenReminder`, `next.paletteViewAll`, tiền tố `backup.` | Có |
| `files` | 10 | `bookmarks`, `recentFiles`, `recentEdits`, `workspace.explorerView`, `workspace.quickOpenRecent`, `md.split`, `layout.mode`, `http.open`, `http.env:<dir>`, `fwp.open` | Có |
| `git` | 8 | `workspace.changesTree`, `.diffLayout`, `.diffOpts`, `.logCols`, `.logFavorites`, `.logRefsView`, `gh.mergeMethod`, `imageCompare.mode` | Có |
| `office` | 7 | `office.isoUsed`, `.isoView`, `.options`, `.pack`, `.sound`, `.style`, `.volume` | Không (C1) |
| `rail` + `next` | 12 | `rail.othersOpen`, `workspace.autoCollapse`, `.explorerWidth`, `.railOrder`, `.sideCollapsed`, `.sideWidth`, `next.invite`, `next.railCollapsed`, `next.railToolsOpen`, `next.railWidth`, `next.shell`, `railSnooze` | Có |
| `run` | 6 | `run.selected`, `run.apkAuto`, `run.autoReload`, `drawable.options`, `layout.options`, `fwp.devices` | Có |
| `disk` | 6 | `diskRoots`, `diskLevel`, `diskChart`, `diskCleanDays`, `diskCleanFolders`, `buildClean.trash` | Có |
| `usage` | 5 | `usage`, `pickerSize`, `projectCols`, `projectDensity`, `projectPageSize` | Có |
| `update` | 5 | `whatsNew.seen`, `tips`, `setupDone`, `tourDone`, `tourWorkspaceDone` | Có |
| `devices` | 4 | `deviceMerge`, `devices.appDataPkg`, `devices.pairOpen`, `devices.uiTestRoot` | Có |
| `telegram` | 3 | `telegram.tab`, `.collapsed`, `.hideEmpty` | Có |
| `dev/scenes` | 3 | `ws.layoutMode`, `ws.stageCount`, `ws.stagePair` (trùng workspace) | Không (chỉ dev) |
| Còn lại | 15 | `monitor`: `sessionSort`, `favHintDismissed`; `prompts`: `prompts.coreMigrated`; `click-menu`: `inbox`; `shortcuts`; `resources`: `workspace.devUrl`; `notify.projects`; `history.statsOpen`; `ext`; `diffComments.<id>`; `themeViewAll`; `breakSeen`; `locale` (i18n) | Có |

Ghi chú: nhiều key đã có bản ở Rust (appearance, zoom, locale qua `ccm:appearance` / `ccm:locale`, layouts, prompts sau `prompts.coreMigrated`, accounts, run, devices, telegram, remote, update; R0 mục 4). Với key có bản Rust, native đọc bản Rust; prefs chỉ giữ để Tauri đọc lại đúng như cũ. Danh sách key trùng chi tiết: chưa kiểm từng key, làm trong WP-02.5 bằng script so tên.

### C3. Định dạng file

`<data dir>/prefs.json` (data dir `ccm`, C13). Ghi nguyên tử: ghi `prefs.json.tmp`, `fsync`, `rename`; gom ghi 250 ms. **Flush đồng bộ** khi quit, trong panic hook trước khi abort, trước khi chạy installer update, và trước `relaunch` (X15, R1B-09). Một tiến trình ghi (khoá `core-instance` chung Preview + bản chính, SPEC-10). Một bên ghi: prefs store Rust; localStorage của webview chỉ là bản sao do init script đặt; chỉ 1 instance Vue fallback tại một thời điểm, webview Browser pane / treemap / preview không chạy Vue app nên không ghi `ccm.*` (X5).

```json
{
  "format": "orrery-prefs",
  "version": 1,
  "rev": 418,
  "updatedAt": "2026-12-09T10:00:00.000Z",
  "imported": { "from": "localStorage", "at": "2026-12-09T10:00:00.000Z", "count": 143 },
  "values": { "ccm.theme": "galaxy", "ccm.workspace.panes": "{\"pane\":\"a\"}" },
  "revs": { "ccm.theme": 12, "ccm.workspace.panes": 418, "ccm.workspace.recent": 401 },
  "tombstones": { "ccm.workspace.recent": "2026-12-09T10:01:00.000Z" }
}
```

| Quy tắc | Chi tiết |
|---|---|
| Giá trị | Chuỗi nguyên văn như localStorage (nhiều store tự `JSON.stringify`); Rust đọc typed qua `PrefKey<T>` với decoder bắt chước hàm `read` của store TS (có golden) |
| Giới hạn | 5 000 key, 32 MB tổng (như `webstorage.rs:11-12`); 1 giá trị max 4 MB; vượt thì từ chối ghi, log tên key (không log giá trị), **báo lỗi rõ** cho user qua Diagnostics + toast 1 lần, và giá trị vẫn nằm trong backup (X15) |
| `rev` | **Theo từng key** (Y12, R2B-12). `rev` của file là bộ đếm toàn cục tăng mỗi lần `apply` / `import`; mỗi key đổi (kể cả xoá, tombstone) ghi `revs[key] = rev` lúc đổi. Init script đưa `revs` cho page; page giữ `ccm-shell.prefsRevs` (map key -> rev) trong localStorage, mỗi `setItem` / `removeItem` key `ccm.*` đặt `prefsRevs[key] = prefsRevs[key] + 1` (đánh dấu "đổi bên page, chưa ack") cho tới khi `ccm:prefs-apply` ack trả rev mới. Lúc mở ở mode `serve`, chỉ những key có `prefsRevs[key]` lớn hơn `revs[key]` của file (app chết trước khi flush) mới gửi `ccm:prefs-import` mode `Merge {newer: true}`; Rust **merge theo key**, nhận key đó chỉ khi rev page > rev file của chính key đó, nên key A do native / Rust đổi gần đây không bị bản cũ trong page đè ngược (X15). Test `newer_merge_does_not_override_newer_native_key` |
| Flush khi panic | Panic hook gọi `Prefs::flush_on_panic()`: `try_lock` khoá prefs có deadline **200 ms** (Y12); lấy được khoá thì ghi đồng bộ, không lấy được (thread đang panic giữ khoá) thì ghi bản sao snapshot cuối giữ trong `ArcSwap` (cập nhật sau mỗi lần gom ghi 250 ms), không bao giờ chờ khoá vô hạn. Test `panic_while_prefs_locked_still_exits` |
| Migration | `version` tăng khi đổi cấu trúc; `migrate_v1_to_v2` là hàm thuần có test; file lạ (format khác / version lớn hơn) thì không ghi đè, mở chế độ chỉ đọc + backup |
| Hỏng file | Parse lỗi: đổi tên `prefs.json.corrupt-<ts>`, mở `prefs.json.bak` (bản trước lần ghi cuối), không có thì rỗng + import lại từ localStorage |
| Backup | `backup.readLocal` đọc thẳng `Prefs::snapshot()` thay vì eval JS (`hosts.rs:48`), giữ regex phân nhóm / bỏ secret của `format.rs:44-48`. Khôi phục: ghi `Prefs::import` mode `Replace` (có tombstone cho key không có trong backup) rồi `flush` trước khi relaunch, không đi qua page (R1A-20) |
| Giá trị không phải secret | `ccm.http.env:<dir>` chỉ là tên môi trường đang chọn (`features/files/components/HttpPanel.vue:32-36`, `:66`), giữ trong `prefs.json`, không chuyển vault (X22) |

### C4. API Rust và kênh Tauri

```rust
pub struct Prefs { }

pub enum PrefOp {
    Set { key: String, value: String },
    Remove { key: String },
}

pub enum ImportMode {
    First,
    Merge { newer: bool },
    Replace,
}

pub struct ImportReport {
    pub added: u32,
    pub skipped_existing: u32,
    pub skipped_tombstoned: u32,
    pub rejected: u32,
}

impl Prefs {
    pub fn open(data_dir: &Path) -> Result<Prefs, PrefsError>;
    pub fn get(&self, key: &str) -> Option<String>;
    pub fn get_as<T: DeserializeOwned>(&self, key: &PrefKey<T>) -> Option<T>;
    pub fn apply(&self, ops: &[PrefOp]) -> Result<(), PrefsError>;
    pub fn snapshot(&self) -> PrefsSnapshot;
    pub fn import(&self, entries: BTreeMap<String, String>, mode: ImportMode) -> Result<ImportReport, PrefsError>;
    pub fn subscribe(&self, f: Box<dyn Fn(&[String]) + Send + Sync>) -> SubId;
    pub fn flush(&self) -> Result<(), PrefsError>;
    pub fn flush_on_panic(&self, deadline: std::time::Duration) -> Result<(), PrefsError>;
    pub fn rev(&self) -> u64;
    pub fn key_rev(&self, key: &str) -> u64;
}
```

| Kênh | Hướng | Args / trả | Dùng khi |
|---|---|---|---|
| `ccm:prefs-apply` | web -> Rust | `[PrefOp[]]` -> `{ok}` | shim gom `setItem` / `removeItem` theo microtask, 1 lời gọi / tick |
| `ccm:prefs-import` | web -> Rust | `[{entries, mode}]` -> `ImportReport` | lần đầu (mode `First`) và mỗi lần nạp có key chỉ ở localStorage (mode `Merge`) |
| `ccm:prefs-changed` | Rust -> web (event) | `{keys: string[], revs: {key: number}}` | native / cửa sổ khác đổi pref; web đọc lại giá trị trong init map lần sau, hiện tại cập nhật localStorage, đặt `prefsRevs[key]` theo `revs`, phát `storage` event giả |

Không có kênh `get`: web đọc đồng bộ từ localStorage đã được nạp sẵn.

### C5. Khởi động web không nháy

1. Rust mở `Prefs` trước khi tạo webview. Init script (`window.rs:23-28`) thêm `__ccmShell.prefs = {mode, values, tombstones, apiVersion}`; chạy trước mọi script page (cùng cơ chế `webstorage::with_import`, `main.rs:168`).
2. `mode = "serve"` (đã có `prefs.json`): với từng key, nếu `ccm-shell.prefsRevs[key]` > `revs[key]` của file thì giữ giá trị localStorage của key đó và đưa vào lô `ccm:prefs-import` mode `Merge {newer: true}` (C3 dòng `rev`, merge theo key). Mọi key còn lại: với key trong `values`, `localStorage.setItem` nếu khác; với key trong `tombstones`, `removeItem`; đặt `prefsRevs[key] = revs[key]`. Key `ccm.*` chỉ có ở localStorage (không trong `values`, không tombstone) gom lại gửi `ccm:prefs-import` mode `Merge` sau khi page nạp.
3. `mode = "import"` (chưa có file): không đè gì; ngay sau `DOMContentLoaded` shim gửi toàn bộ `ccm.*` qua `ccm:prefs-import` mode `First`.
4. Shim vá `Storage.prototype.setItem` / `removeItem` / `clear` chỉ cho `localStorage` và key bắt đầu `ccm.`: vẫn ghi localStorage như cũ, đồng thời đưa op vào hàng đợi `ccm:prefs-apply`. Lúc `mode = "import"` chưa xong, op giữ trong hàng đợi và gửi sau ack import, nên không mất ghi.
5. Store Vue không đổi dòng nào: vẫn `localStorage.getItem` đồng bộ, đã có giá trị đúng từ bước 2.
6. Cùng init script dùng cho webview fallback trong app native (P3, `WebHost` SPEC-07), giá trị lấy từ cùng `Prefs`.

Kích thước init script: chuỗi `values` có thể tới vài MB (workspace, prompts); đo ở WP-02.5. Vượt 2 MB thì đổi sang nạp qua `fetch` đồng bộ tới endpoint loopback có app key (chưa kiểm khả thi trên WKWebView, ghi câu hỏi mở Q3).

### C6. Migrate một lần từ localStorage

| Bước | Quy tắc |
|---|---|
| Backup trước | Trước khi ghi `prefs.json` lần đầu, ghi `<data dir>/backups/prefs-import-<ts>.json` = toàn bộ entries nhận được (giữ 3 bản gần nhất) |
| Idempotent | Mode `First` chỉ chạy khi chưa có `prefs.json`; mode `Merge` chỉ thêm key chưa có và chưa tombstone; chạy lại nhiều lần cho cùng kết quả |
| Tombstone | `removeItem` ghi `tombstones[key] = now`, xoá khỏi `values`; `setItem` sau đó xoá tombstone. Tombstone chỉ được dọn khi cũ hơn 180 ngày **và** `imported.at` cũng cũ hơn 180 ngày **và** 4.2.x không còn trong feed, để localStorage cũ của Tauri 4.2 không gửi `Merge` làm sống lại key đã xoá (R1B-28); test `merge_after_tombstone_gc` |
| Lọc | Chỉ key bắt đầu `ccm.`, bỏ marker `ccm-shell.webstorage-imported` (`webstorage.rs` `PAGE_MARKER`); key khớp regex secret `format.rs:48` bị từ chối, trừ danh sách cho phép (`ccm.backup.tokenReminder` là cờ, không phải token) |
| Nguồn cũ | Bản Electron cũ đi qua `webstorage.rs` vào localStorage trước, rồi prefs import như thường; không đọc LevelDB lần 2 |
| Kiểm | G1: test Rust (import, merge, `newer` theo key, replace, tombstone, file hỏng, giới hạn, `revs` theo key, `newer_merge_does_not_override_newer_native_key`, `panic_while_prefs_locked_still_exits`) trên **fixture localStorage thật đủ 190 key** (đã ẩn dữ liệu riêng; có key > 1 MB, unicode, 3 tiền tố động, 4 key `agent-tools` còn đọc localStorage trực tiếp: `ccm.promptQueue.`, `ccm.resumeSchedule`, `ccm.contextWarned`, clash ignored); kill -9 ở 50 / 150 / 240 ms sau `setItem` rồi mở lại, giá trị còn (X15, R1B-09); test mã hoá ngược: Rust ghi mọi `PrefKey<T>`, vitest đọc `prefs.json` đó bằng đúng hàm `read` của store; E2E CDP: đặt key trong localStorage, khởi động, xoá localStorage, khởi động lại, đủ key; E2E khôi phục backup rồi relaunch đủ key (R1A-20) |

### C7. Key bỏ và key đổi tên

| Loại | Key | Xử lý |
|---|---|---|
| Không mang theo (native không đọc) | `ccm.office`, `ccm.office.*` (8), `ccm.mapLayout`, `ccm.mapLayout.v53`, `ccm.mapView` (C1); `ccm.uiGeneration`, `ccm.uiMigration` (C2); `ccm.ws.*` từ `dev/scenes` khi chạy scene | Vẫn import vào `prefs.json` để bản Tauri chạy như cũ; schema 2 (P12) xoá |
| Chỉ web cần (UI Vue riêng) | `ccm.themeViewAll`, `ccm.next.paletteViewAll`, `ccm.settings.size`, `ccm.pickerSize`, `ccm.panelSize` (kích thước tính bằng px CSS), `ccm.next.splitHintSkip` | Native có thể đọc lại nếu cùng ý nghĩa; quyết định theo từng màn ở SPEC-08 |
| Đổi tên (schema 2, sau khi gỡ classic) | `ccm.next.*` -> bỏ tiền tố `next.` (`ccm.nextTheme` -> giữ riêng vì trùng `ccm.theme` khác nghĩa); `ccm.workspace.*` và `ccm.ws.*` gộp một tiền tố | Không đổi ở v1. `migrate_v1_to_v2` có bảng tên cũ -> mới + test |

## D. Golden vector

### D1. Cấu trúc

```
apps/web/src/golden/
  golden.ts                    helper spy record/check
  setup.ts                     vitest setupFiles khi ORRERY_GOLDEN=write|check: bọc export module bằng vi.spyOn
  targets.ts                   bảng module/hàm cần ghi
apps/core/crates/core-vm/tests/golden/
  commit_graph/merge-two-lanes.json
  diff_blocks/word-diff-chars.json
  ...
apps/core/crates/core-vm/tests/golden.rs
scripts/golden-export.mjs
```

### D2. Định dạng case

```json
{
  "format": "orrery-golden/1",
  "module": "commit_graph",
  "fn": "extendGraph",
  "case": "merge-two-lanes",
  "source": "apps/web/src/features/git/lib/commitGraph.test.ts:19",
  "sourceHash": "sha256:9f2c...",
  "env": { "tz": "Asia/Ho_Chi_Minh", "now": "2026-12-09T10:00:00.000Z", "locale": "vi" },
  "input": { "state": { "lanes": [], "colors": [], "next": 0 }, "commits": [{ "hash": "M", "parents": ["A", "B"] }] },
  "output": { "rows": [{ "lane": 0, "color": 0, "edges": [], "width": 2 }] },
  "asserted": ["rows[0].lane", "rows[0].width"],
  "compare": { "float": 1e-9, "unordered": [], "known_diff": [] }
}
```

Quy tắc X14 (R1B-08):
- **Ghi bằng spy trên chính test gốc**: `ORRERY_GOLDEN=write` nạp `setup.ts`, bọc export của module trong `targets.ts` bằng `vi.spyOn`, mỗi lần test cũ gọi hàm thì ghi cặp (input, output). Không chép input tay, không sửa 438 file test cũ. `sourceHash` = hash thân hàm `it(...)` gốc; lệch thì `golden-export --check` báo cần ghi lại.
- **`env` cố định** (Y13): mọi case (spy hay viết tay) cố định TZ, `now` (fake timer hoặc `Date.now` lúc gọi), locale ICU; không case nào phụ thuộc đồng hồ / múi giờ / locale của máy chạy. `golden-export.mjs` chạy 2 lần với `TZ=Asia/Ho_Chi_Minh` và `TZ=America/Los_Angeles`; mỗi case so với **chính TZ ghi trong `env.tz`** của nó. Chỉ module đánh dấu `tz_free` trong `targets.ts` (ví dụ `commitGraph`, `diffBlocks`, `fuzzy`) mới đòi output 2 lượt trùng nhau; module theo ngày (`usage`, `recap`, `away`, `break_reminder`) giữ 2 bộ case khác nhau theo TZ (R2B-11 b). Rust nhận `now` + offset tiêm vào, không đọc đồng hồ máy.
- **2 tầng so**: `asserted` = đường dẫn trường mà `expect` của test gốc kiểm (lấy bằng proxy ghi lại truy cập trong `expect`), **bắt buộc khớp, làm cổng G2**; phần còn lại là `observed`, khớp hoặc nằm trong `known_diff` có lý do, **không làm cổng**. Proxy chưa được chứng minh: WP-02.6 có spike 1 ngày trên 3 module (`commitGraph`, `usage`, `sessionSort`) đo tỉ lệ trường `asserted` bắt đúng (so với đọc tay `expect`); không đạt 95% thì `asserted` khai tay theo từng `it` trong `targets.ts` (R2B-11 a). `expect(fn(x)).toEqual(obj)` coi mọi trường của `obj` là `asserted`.
- **Module không có test gốc** (Y13, R2B-11 c): spy không có gì để bọc (khoảng 10 chỗ SPEC-08a ghi "viết mới", vd MON-030, MON-033, MON-036, MON-037, D22 `agentStatus`), nên case golden **viết tay theo hành vi web** (đọc code TS và chạy thử trên bản 4.1.x), đặt `"source": "handwritten"`, thêm `"sourceRef"` trỏ file:line hàm TS, `env` cố định như trên; file case được **review như code** (PR riêng, người review đối chiếu code TS), toàn bộ nằm tầng `asserted`. `golden-export --check` không ghi đè case `handwritten`; đổi code TS của module đó thì `sourceHash` lệch và buộc review lại.
- **Collation**: mọi chỗ sort dùng `localeCompare` (`features/monitor/lib/sessionSort.ts:28,32`, `features/rail/lib/projectGroups.ts:38`, `core/lib/fuzzy.ts:118`) có bộ case thêm: `a2 < a10` (numeric), `Đ` và `D`, NFC và NFD, hoa thường, `sensitivity: 'base'`. Crate collation chốt ở WP-02.8 (đề xuất `icu_collator`).

- `input` / `output` là JSON thuần; `Map` / `Set` đổi sang object / mảng sắp xếp; `undefined` bỏ; `Date` thành ISO; hàm (ví dụ callback `collapsed`) thay bằng dữ liệu (`"collapsed": ["k1"]`).
- Kịch bản có trạng thái (reducer, workspace, pump) dùng `"steps": [{ "action": ..., "expect": ... }]` thay cho `input` / `output`.
- So sánh: dùng lại cách so của `core-store/tests/golden.rs:11-40` (số theo `f64`, báo `dropped` / `added`), thêm `float` và `unordered`.

### D3. Cách chạy

| Lệnh | Việc |
|---|---|
| `node scripts/golden-export.mjs` | Chạy các file vitest gốc liệt kê trong `targets.ts` với `ORRERY_GOLDEN=write` (2 lần, 2 TZ), spy ghi JSON vào `apps/core/crates/core-vm/tests/golden/<module>/`, xoá file case không còn |
| `node scripts/golden-export.mjs --check` | Chạy lại ở chế độ `check`: output TS so với JSON đã commit, `sourceHash` so với test gốc; lệch là đỏ (TS đổi mà quên xuất lại) |
| `cargo test -p core-vm --test golden -j 4` | Đọc mọi JSON, gọi hàm Rust tương ứng qua bảng `module/fn -> closure`, so output |
| `npm run qa` | Map: đổi file TS có golden -> chạy cả 2 lệnh check; đổi `core-vm` -> cargo golden |

Helper:

```ts
export function goldenTarget(module: string, fn: string, impl: (...args: unknown[]) => unknown): void
```

`targets.ts` gọi `goldenTarget` cho từng hàm; `setup.ts` dùng `vi.spyOn` bọc hàm đó khi `ORRERY_GOLDEN` bật, tên case lấy từ `expect.getState().currentTestName`. Kịch bản có trạng thái (reducer, workspace, pump) ghi chuỗi lời gọi trong cùng 1 `it` thành `steps`.

### D4. Module ưu tiên

| Ưu tiên | Module `core-vm` | File vitest nguồn (số test) | Ghi chú |
|---|---|---|---|
| 1 | `entities` + `client` | `connection.batch.test.ts` 24, `stores.test.ts` 8, `peers.test.ts` 12, `toolSpans.test.ts` 5 | Cộng trace replay `core-store/tests/replay` |
| 1 | `derive::groups`, `header` | `sessionGroups` 5, `monitor/lib/lib.test.ts` 9, `monitorRows` 6, `headerStatus` 13 | P4 |
| 1 | `derive::rail` | `rail.test.ts` 50, `railLive` 16, `railPeek` 27, `railMode` 11 | P4, khối lớn nhất |
| 2 | `derive::inbox`, `usage`, `recap` | `inbox` 7, `usage` 21, `recap` 4, `toolTimeline` 8 | P4, P11 |
| 2 | `workspace` | `splitLayout` 24, `layout` 19, `layoutUndo` 7, `layoutPresets` 14, `layoutSnap` 5, `layoutSplitHint` 8, `layoutPaneMenu` 7, `stage` 7, `workspace.test.ts` 102 (chọn phần thuần) | P5 |
| 3 | `search` | `paletteSearch` 21, `next/lib/palette` 9, `reviewTools` 17 | P6, P8; thêm case tiếng Việt NFD |
| 3 | `diff`, `graph` | `diffBlocks` 13, `splitDiff` 15, `diffOpts` 4, `commitGraph` 7 | P7; thêm 10 diff thật từ `git log -p` repo này cho `parseUnifiedDiff` |
| 3 | `ui-base::theme` | `themes` 15, `palettes` 14, `customTheme` 17 | P3 (cùng SPEC-04) |
| 3 | `ui-base::i18n` | sinh tự động: mọi key có `{` hoặc ` | ` × 2 locale × bộ arg mẫu (~300 key, chưa kiểm số chính xác) | P3 |
| 1 | `derive::remote_summary` + nhóm P4.0 (B1b) | `remoteSummary.test.ts`, `useRemoteSummary.test.ts`, `notify.test.ts`, `projectNotify.test.ts`, `shareMode.test.ts`, `resources.test.ts`, `useMenuToast.test.ts`, `useCiEvents.test.ts`, `bugReport.test.ts`, `telegramInbound.test.ts`, `useRemotePhone.test.ts` | P4.0 |

Tổng test vitest làm nguồn ở bảng trên: khoảng 520 (đếm dòng `it(`, gồm `workspace.test.ts`).

## E. Gói việc

Quy tắc chung: không comment trong code; cột "xong khi" tách **Agent:** (lệnh agent tự chạy: `cargo test --locked -j 4 -p <crate>` ở `apps/core`, `npm test -w @ccm/web -- <file>`, `npm run typecheck`, `node scripts/golden-export.mjs --check`; build debug / QA, `xcodebuild test`, E2E nhóm của WP: agent tự chạy, R3 C31, trong giới hạn 90% CPU / RAM) và **Cổng:** (chạy bằng `node scripts/gate.mjs G<n> --os <win|mac>`, SPEC-09, Z7). Cột "máy": `any` = Rust / TS dùng chung, chạy trên máy nào cũng được; `mac` = cần Xcode. Cỡ theo thang chung ở `EXECUTION.md` (S ≤ 2 ngày, M 3 đến 6, L > 6).

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| WP-02.1 | P1 | any | Khung `ui-api` | `apps/core/crates/ui-api/*` (mới), `apps/core/Cargo.toml`, `core-desk/src/lib.rs` (cho `Legacy` đăng ký) | `ApiError`, `FromArgs`, `Legacy`, `Registry`; chuyển 2 kênh mẫu (`ccm:cmdhist-*`) | `ui-api/tests/inventory.rs`, `ui-api/tests/contract.rs` cho 2 kênh | **Agent:** `cargo test --locked -j 4 -p ui-api` xanh; 404 kênh có trong registry (`Legacy`), lock file ratchet. **Cổng:** G1 | WP-01.0 | M |
| WP-02.2 | P1 | any | ts-rs + parity | `ui-api`, `packages/shared/src/gen/`, `packages/shared/src/index.ts`, `scripts/qa-fast.mjs` | Thêm `ts-rs`, script copy bindings, bước diff trong qa | `git diff --exit-code packages/shared/src/gen` sau export; typecheck web | **Agent:** `npm run typecheck` xanh với type sinh; `git diff --exit-code` sạch sau export. **Cổng:** G1 | 02.1 | S |
| WP-02.3 | P1 | any | Type hoá domain P3 | shell `ccm.rs` 15 kênh (sau khi vào `host-core`), desk `layouts`, `cmdhist`, `prompts`, `restore` | Struct + chuyển handler + fixture contract thu từ handler cũ trước khi sửa | `ui-api/tests/contract.rs` 28 kênh | **Agent:** `cargo test --locked -j 4 -p ui-api -p host-core` xanh; 28 kênh `Typed`; E2E CDP `p2.cjs` đến `p6.cjs` (R3 C31). **Cổng:** G1 bộ CDP so mốc 4.1 | 02.1, WP-01.11 | M |
| WP-02.4 | P1 | any | Type hoá domain P4 | desk `agent_status`, `bridge`, `claude_hooks`; `ResourceReport` trong `core-store` | Như 02.3 | contract 9 kênh, `core-store/tests/shared_ts.rs` thêm `ResourceReport` | **Agent:** `cargo test --locked -j 4 -p ui-api -p core-store` xanh; 9 kênh `Typed`. **Cổng:** G1 | 02.1 | S |
| WP-02.5 | P1 | any | `core-prefs` + Tauri | `apps/core/crates/core-prefs/*` (mới), `apps/shell/src/{window.rs,main.rs,ccm.rs,hosts.rs}`, `scripts/gen-desk-shim.mjs`, `apps/shell/shim/preload.ts` | Theo mục C1 đến C6 của file này và SPEC-09 mục 7.2 (a) đến (f): crate, file nguyên tử, import / merge theo key / tombstone, init script, vá `Storage`, kênh `ccm:prefs-*`, backup đọc prefs, script so key trùng bản Rust | Unit `core-prefs` (import, merge, tombstone, hỏng file, giới hạn 4 MB, migrate v1, 190 key); E2E CDP mất localStorage vẫn đủ key; đo kích thước init script | **Agent:** `cargo test --locked -j 4 -p core-prefs` và `cargo test --locked -j 4` ở `apps/shell` xanh; E2E prefs (R3 C31). **Cổng:** G1 mục prefs (SPEC-09 7.2); phát hành được trong 4.2.x | không | L |
| WP-02.6 | P2 | any | Golden export (spy + viết tay) | `apps/web/src/golden/{golden,setup,targets}.ts` (mới), `apps/web/vitest.config.ts` (setupFiles có điều kiện), `scripts/golden-export.mjs`, `apps/core/crates/core-vm/tests/golden.rs` | 1. **Spike 1 ngày trước**: đo proxy `asserted` trên `commitGraph`, `usage`, `sessionSort`, ghi tỉ lệ bắt đúng vào `.planning/native-ui/research/golden-spike.md`. Spike fail (proxy không bắt được `expect`) thì **dừng, báo main** trước khi mở 02.7 đến 02.22. 2. Spy record / check, `env` cố định, `asserted` qua proxy `expect`, `sourceHash`, chạy 2 TZ (so theo `env.tz`, cờ `tz_free`). 3. Khuôn case `source: handwritten` + luật review. 4. 1 module mẫu (`commitGraph`), bảng dispatch Rust | vitest check + cargo golden 7 case ở cả 2 TZ; 1 case `handwritten` mẫu không bị `--check` ghi đè | **Agent:** `node scripts/golden-export.mjs --check` và `cargo test --locked -j 4 -p core-vm --test golden` xanh; báo cáo spike có kết luận proxy hay khai tay. **Cổng:** G2 | không | M |
| WP-02.7 | P2 | any | `core-vm` client + entities; pump `host-core::monitor` | `apps/core/crates/core-vm/src/{client,entities,state,frame}.rs`, `host-core/src/monitor/{mod,pump}.rs`, `core-http/src/tap.rs` (`attach_typed`) | Port `patch.ts`, 7 store core, `SeqGate`, `is_urgent`, `FlushPolicy` (thuần, ở `core-vm`); `Pump` + `ArcSwap<VmSnapshot>` + stale khi `Lagged` (ở `host-core`) | Golden ưu tiên 1 (entities); replay trace `core-store/tests/replay`; proptest; 24 case batch lấy từ `apps/web/src/app/stores/connection.batch.test.ts`; test `Lagged` | **Agent:** `cargo test --locked -j 4 -p core-vm -p host-core -p layer-rules` xanh; replay toàn bộ trace khớp snapshot cuối; `layer-rules` xác nhận `core-vm` không có thread. **Cổng:** G2 | 02.6, WP-01.12 | L |
| WP-02.8 | P2 | any | Model dẫn xuất Monitor | `core-vm/src/derive/{groups,header,attention,inbox,inbox_answer,status}.rs` | Port theo mục B1 dòng groups / header / attention / inbox / inbox_answer / status; memo theo `Rev` | Golden 46 case (groups, header, monitorRows, inbox) + golden `inbox_answer` từ `InboxAnswer.test.ts` | **Agent:** `cargo test --locked -j 4 -p core-vm --test golden` xanh. **Cổng:** G2 | 02.7 | M |
| WP-02.9 | P2 | any | Rail | `core-vm/src/derive/rail.rs` (+ `rail_live.rs`, `rail_peek.rs`) | Port `railModel.ts`, `railLive.ts`, `railPeek.ts`; diff theo `RailItem.id` | Golden 104 case | **Agent:** golden xanh. **Cổng:** G2 | 02.7 | L |
| WP-02.10 | P2 | any | Usage, pricing, recap, timeline | `core-vm/src/derive/{usage,pricing,recap,timeline}.rs` | Port theo mục B1 dòng usage / pricing / recap / timeline (file nguồn và test nguồn ghi ở bảng B1, D4) | Golden 33 case | **Agent:** golden xanh, cost khớp tới 1e-9. **Cổng:** G2 | 02.6 | M |
| WP-02.11 | P2 | any | Workspace model. **Chủ duy nhất** của `core-vm::workspace` (Z3); SPEC-08a WP-08.P5.1 chỉ trỏ về đây và WP-02.20 | `core-vm/src/workspace/*` | Port lib layout + undo + presets + stage; `WsAction` từ `workspace.ts` (mục B5); serde đọc đúng `ccm.workspace.panes` | Golden ~90 case lib + kịch bản chọn từ 102 test `workspace.test.ts` (mục G Q6); round-trip layout thật | **Agent:** golden xanh; đọc / ghi layout thật của chủ nhân không đổi byte (round-trip, fixture ngoài repo theo câu `fixtures`). **Cổng:** G2 | 02.6, 02.5 | L |
| WP-02.12 | P2 | any | Search | `core-vm/src/search/*` | fuzzy, palette, match files; gập dấu gọi `ui_base::fold` (WP-02.15) | Golden 47 case + 20 case tiếng Việt | **Agent:** golden xanh. **Cổng:** G2 | 02.6, 02.15 | M |
| WP-02.13 | P2 | any | Diff + graph | `core-vm/src/{diff,graph}/*` | Port `parseUnifiedDiff`, `commitGraph` và 2 file liên quan theo B1 | Golden 39 case + 10 diff thật; bench diff 5 MB | **Agent:** golden xanh; diff 5 MB parse < 50 ms. **Cổng:** G2 | 02.6 | M |
| WP-02.14 | P2 | any | i18n runtime | `ui-base/src/i18n/*` | Nạp JSON SPEC-04 (WP-04.6), interpolation, plural, literal; `host-core` dùng cho chuỗi tray / menu | Golden sinh tự động 2 locale | **Agent:** `cargo test --locked -j 4 -p ui-base i18n` xanh; mọi key render khớp vue-i18n. **Cổng:** G2 | WP-04.6 | M |
| WP-02.15 | P2 | any | `secret_mask` + `fold` (theme runtime thuộc SPEC-04 WP-04.2, một chủ) | `ui-base/src/{secret_mask,fold}.rs` | Port `secretMask.ts`; `fold` NFD tiếng Việt (mục B2) | Golden `secretMask`; golden `fold` 20 case tiếng Việt | **Agent:** `cargo test --locked -j 4 -p ui-base` xanh. **Cổng:** G2 | 02.6 | S |
| WP-02.0f | P2 | mac | Khung `ffi-swift` + `host-core::facade` tối thiểu (đầu P2; Y6, R2A-08) | `apps/core/crates/ffi-swift/*` (mới), `host-core/src/facade.rs`, `scripts/mac-core.mjs` (SPEC-06 mục 1) | 1. Crate `ffi-swift` (UniFFI, build XCFramework bằng script SPEC-06). 2. Façade tối thiểu: `prepare`, `attach(ui, ShellKind::Native(fx))`, `shutdown`, `log_line`, `web_boot` (URL + init script có prefs, SPEC-07), `vm()` trả **frame stream rỗng** (`FrameDto` chỉ có `rev`, `full`, danh sách rỗng). 3. Callback interface `HostUiCallback`, `UiEffectsCallback`, `VmObserver`. 4. `layer-rules` kiểm `ffi-swift` chỉ dùng `host_core::facade` | XCTest (SPEC-06) gọi `corePrepare` / `attach` / `webBoot`; `no_secret` allowlist `WebBootDto`; test façade so bảng SPEC-00 mục 5.3 | **Agent:** `cargo test --locked -j 4 -p ffi-swift -p host-core -p layer-rules` xanh; `node scripts/mac-core.mjs` sinh XCFramework; `xcodebuild test` façade (R3 C31). **Cổng:** G3 app mac dựng được vỏ + webview fallback mà không chờ G2; SPEC-06 WP-06.0, 06.3 phụ thuộc WP này | WP-01.2, WP-01.14a, WP-02.5 | M |
| WP-02.16 | P2 | mac | Frame qua UniFFI (mở rộng slice thật) | `core-vm/src/frame.rs`, `ffi-swift` | Thay frame rỗng của 02.0f bằng `FrameDto` thật, `VmObserver`, observe theo view; chỉ mở rộng slice dẫn xuất, không dựng lại khung | Spike S6 lặp lại trên `core-vm` thật (Instruments, kết quả ghi `docs/perf/native/s6-real.md`) | **Agent:** `cargo test --locked -j 4 -p core-vm -p ffi-swift` xanh; 200 event/s CPU < 5%, không gửi snapshot ngoài lần đầu / resync (đo, R3 C31). **Cổng:** G2 | 02.0f, 02.7, 02.8, WP-06.S6 | M |
| WP-02.17a | P6 | any | Type hoá JIT: files + tools + chat (47 kênh = 28 desk + 19 shell) | `ui-api/src/{files,tools,chat}.rs`, handler tương ứng | Như 02.3, làm ngay trước phase port. 28 kênh desk (files 13, tools 15) type hoá ở đây; 19 kênh shell (`files_ipc` 8, `preview_ipc` 10, `ccm:chat`) type hoá khi `host-core` nhận handler (SPEC-01) | contract 28 kênh desk | **Agent:** `cargo test --locked -j 4 -p ui-api` xanh; kênh desk của domain đó 0 `Legacy`. **Cổng:** G6, 19 kênh shell 0 `Legacy` | 02.1 | M |
| WP-02.17b | P7 | any | Type hoá JIT: git + wt (56 kênh) | `ui-api/src/{git,worktree}.rs`, handler tương ứng | Như 02.3 | contract 56 kênh | **Agent:** như 02.17a. **Cổng:** G7 | 02.1 | M |
| WP-02.17c | P9 | any | Type hoá JIT: run + devices + preview (113 kênh = 111 desk + 2 shell) | `ui-api/src/{run,devices,preview}.rs`, handler tương ứng | Như 02.3. 111 kênh desk (run 27, devices 65, preview 19); 2 kênh shell `capture-guest`, `capture-rect` type hoá khi `host-core` nhận handler | contract 111 kênh desk | **Agent:** như 02.17a. **Cổng:** G9 | 02.1 | L |
| WP-02.17d | P10 | any | Type hoá JIT: telegram + remote + accounts + update (58 kênh = 30 desk + 28 shell) | `ui-api/src/{telegram,remote,accounts,update}.rs`, handler tương ứng | Như 02.3. 30 kênh desk (telegram 15, accounts 6, update 9); 28 kênh shell `ccm:remote-*` type hoá khi `host-core` nhận handler. Số 85 cũ gộp nhầm 27 kênh desk ngoài 4 domain này, đã chuyển sang WP-02.17f | contract 30 kênh desk | **Agent:** như 02.17a. **Cổng:** G10 | 02.1 | L |
| WP-02.17e | P11 | any | Type hoá JIT: disk + agent data (66 kênh = 15 desk + 51 shell) | `ui-api/src/{disk,agent_data}.rs`, handler tương ứng | Như 02.3. 15 kênh desk (disk 5, agentdata 9, `res-kill`); 51 kênh shell (diskmap 19, diskmove 10, organize 8, diskclean 6, diskapps 5, diskram 2, `sys-sample`) type hoá khi `host-core` nhận handler | contract 15 kênh desk | **Agent:** như 02.17a. **Cổng:** G11 | 02.1 | L |
| WP-02.17f | P10 | any | Type hoá JIT: kênh desk sót ngoài 17a đến 17e (33 kênh) | `ui-api/src/{ext,deepseek,backup,release,build,libs,awake}.rs`, handler tương ứng | Như 02.3. ext 9, deepseek 9, backup 4, release 4, build 3, libs 2, awake 2. 7 kênh còn lại (`cmdhist-remove`, `prompts-get` / `set` / `export` / `import`, `dirs-exist`, `run-state`) thuộc WP-02.3 | contract 33 kênh | **Agent:** như 02.17a. **Cổng:** G10 | 02.1 | M |
| WP-02.18 | P4.0 | any | Model P4.0 | `core-vm/src/derive/{remote_summary,counts,away,resources}.rs`, `core-vm/src/{notify,toasts,share_mode,remote}/*` | Port theo B1b dòng P4.0; summary sinh JSON đúng hợp đồng `remote/workspace.rs` | Golden spy từ test nguồn ở D4 dòng P4.0; golden hợp đồng summary 10 trạng thái | **Agent:** `cargo test --locked -j 4 -p core-vm --test golden` xanh; SPEC-01 WP-01.15a, 01.15b, 01.16 dùng được. **Cổng:** G4 | 02.6, 02.8, 02.11 | M |
| WP-02.19 | P4 | any | Model P4 Monitor còn lại | `core-vm/src/derive/{board,compact,quota,phone_chip}.rs`, `menu_queue.rs`, `nav.rs`, `sys_sample.rs`, `cli_version.rs`, `agent_touches.rs` (`derive::header`, `derive::attention` thuộc WP-02.8) | Port theo B1b dòng P4 | Golden spy | **Agent:** golden xanh. **Cổng:** G4 | 02.8, 02.9 | M |
| WP-02.20 | P5 | any | Model P5 Workspace mở rộng (cùng chủ với 02.11) | `core-vm/src/workspace/*` (các module B1b dòng P5), `file_links.rs`, `checks.rs` | Port theo B1b dòng P5 | Golden spy + kịch bản `workspace.test.ts` | **Agent:** golden xanh. **Cổng:** G5 | 02.11 | L |
| WP-02.21 | P6 | any | Model P6 Files | `core-vm/src/{explorer,editor,search_view,json_tree,http_file,markdown,todo_view,file_icons}/*` (gồm hình học minimap `editor::minimap`) | Port theo B1b dòng P6; span màu gọi `core-syntax` (hàm thuần, cạnh `core-vm -> core-syntax` có trong SPEC-00 mục 3.1, Y7). Chiều phụ thuộc một phía: 02.21 dùng `core-syntax` của WP-04.13, WP-04.13 không chờ 02.21 (Z6) | Golden spy; module không có test gốc dùng case `handwritten` (mục D2) | **Agent:** golden xanh. **Cổng:** G6 | 02.12, WP-04.13 | L |
| WP-02.22 | P7 | any | Model P7 Git | `core-vm/src/{git_view,git_refs,diff_comments,merge,pr,worktree,overlap}/*`, mở rộng `diff` | Port theo B1b dòng P7 (`overlap` làm trước, cần ở G4 cho `who_is_editing`) | Golden spy | **Agent:** golden xanh. **Cổng:** G7 (`overlap` kiểm ở G4) | 02.13 | L |

Thứ tự: 02.1 -> 02.2 -> (02.3, 02.4, 02.5 song song) = G1. 02.6 (spike trước) -> 02.7 -> (02.8 đến 02.15 song song tối đa `JIN_MAX_SUBAGENTS`) -> 02.16 = G2. 02.0f chạy đầu P2, song song 02.6 / 02.7 (chỉ cần WP-01.2, 01.14a, 02.5; 01.14a làm cuối P1). P3 chỉ chờ 02.7, 02.14, 02.15 và SPEC-04 WP-04.2 (theme runtime) (X8), với mac thêm 02.0f; không chờ 02.9, 02.10, 02.12, 02.13, 02.16. 02.18 đầu P4 (P4.0); 02.19 đến 02.22 làm ngay trước phase tương ứng.

Chủ WP (Y11, R2A-11, Z3): model `core-vm` (`notify`, `toasts`, `share_mode`, `menu_queue`, `derive/{board,compact,quota,phone_chip,away,remote_summary,counts,resources}`) chỉ có 1 WP ở đây (02.18, 02.19); workspace model chỉ ở 02.11 + 02.20; SPEC-08a giữ hàng parity + test và ghi "xem WP-02.11 / 02.18 / 02.19 / 02.20", không có WP thứ 2 cho cùng file. `ui-base::theme` thuộc SPEC-04 WP-04.2.

## F. Rủi ro

| Rủi ro | Mức | Cách giảm |
|---|---|---|
| Handler hôm nay trả JSON không đều (cùng kênh lúc `{ok:false}` lúc chỉ một giá trị), struct hoá làm đổi hình dạng | Cao | Fixture contract thu từ handler cũ trước khi sửa; `LegacyShape` giữ hình dạng; adapter có nhánh `Raw(Value)` cho kênh quá lộn xộn, ghi nợ trong registry |
| Vá `Storage.prototype` gây chậm khi store ghi dày (ví dụ kéo split ghi `workspace.panes` mỗi frame) | TB | Gom op theo microtask + chỉ giữ op cuối mỗi key; đo bằng E2E kéo split 10 s |
| Init script lớn làm chậm mở cửa sổ (mục tiêu C15 < 1,5 s) | TB | Đo ở WP-02.5; tách key lớn ra nạp sau (`fetch` loopback), Q3 |
| Golden không phủ nhánh hiếm vì test vitest cũ thiếu (`parseUnifiedDiff`, `fuzzy.ts` không có test riêng; `attention.ts` chưa kiểm test) | TB | Thêm case thật (diff repo, tên file repo) vào golden; proptest |
| Luật plural vue-i18n hiểu sai | Thấp | Golden sinh từ chính vue-i18n chạy trong vitest |
| `core-vm` tính dẫn xuất khi ẩn làm vượt CPU 1% | TB | Chỉ tính view có observer; Frame 1 lần / giây khi ẩn; đo ở G3 |
| Swift `Sendable` / UniFFI 0.33 cảnh báo với callback (R0 mục 7) | TB | `FrameSink` chỉ gửi DTO value-type; hop `@MainActor` trong Swift |
| Đếm kênh lệch R0 (R0 ghi Desk 310, đếm lại 291 qua shim + 18 ngoài shim) | Thấp | Inventory test là số chuẩn từ nay |

## G. Câu hỏi mở

| # | Câu hỏi | Đề xuất mặc định |
|---|---|---|
| Q1 | Có chấp nhận thêm crate `core-prefs` riêng (PLAN ghi prefs trong `core-vm`)? | Có, `core-vm` re-export |
| Q2 | Type hoá JIT theo phase thay vì "domain lớn ở P1"? | Có; P1 chỉ 37 kênh + prefs |
| Q3 | Prefs lớn hơn 2 MB: nạp qua `fetch` đồng bộ loopback hay giữ trong init script? | Đo trước; nếu < 2 MB giữ init script |
| Q4 | ~~`ccm.http.env:<dir>` có thể chứa secret HTTP?~~ | Đã chốt (X22): chỉ là tên môi trường, giữ trong `prefs.json` |
| Q5 | Đổi tên key (`ccm.next.*`) ở P12 hay giữ mãi tên cũ? | P12, cùng lúc gỡ classic |
| Q6 | `workspace.test.ts` 102 test: port bao nhiêu thành kịch bản golden? | Chỉ test không chạm DOM / PTY, ước ~60 (chưa kiểm) |
| Q7 | `ts-rs` sinh file vào `packages/shared/src/gen` có commit hay sinh lúc build? | Commit, để web build không cần cargo |

## H. Điểm lệch so với PLAN

1. Prefs ở crate `core-prefs`, không nằm trong `core-vm` (PLAN mục 2 liệt kê prefs trong `core-vm`).
2. P1 chỉ type hoá domain cho P3 đến P5 (37 kênh); domain khác type hoá ngay trước phase port (PLAN P1 ghi "domain lớn").
3. Prefs v1 giữ tên key + chuỗi giá trị nguyên văn, web không refactor sang module prefs; đổi tên dời sang schema 2 ở P12.
4. Pump monitor cần `StoreTap::attach_typed` và `TrustedTap` trong `core-http` (đổi nhỏ ngoài `core-vm`); pump nằm ở `host-core`, không ở `core-vm` (X2).
5. Số key: 190 chuỗi `ccm.*` (PLAN đã sửa theo); số kênh Desk qua shim 291 (R0 ghi 310 kênh Desk tổng).
6. i18n và theme runtime ở `ui-base`, không ở `core-vm` (PLAN bản 1 liệt kê trong `core-vm`).

## Lịch sử sửa

- R1, 09/12/2026: áp X2 (pump sang `host-core`, `ui-base`, `TrustedTap`), X4 (workspace model sống trong `WorkspaceService`), X5 (prefs 1 bên ghi), X14 (golden spy, `env`, `asserted` / `observed`), X15 (`rev`, flush, 4 MB, 190 key), X19 (B1b module P4 đến P7), X22, X23 (`derive::remote_summary` P4.0), X25 (chip workflow trong `derive::status`), X26 (22 + 4 alias); R1A-02, R1A-15 (`ArcSwap`), R1A-20 (khôi phục backup), R1A-23 (golden hợp đồng summary), R1A-26 (`Frame` nguồn duy nhất); R1B-08, R1B-09, R1B-14, R1B-28; R1C S2, S3, S5 (break reminder), T2, T6.
- R2, 09/12/2026: áp Y6 (WP-02.0f khung `ffi-swift` + façade tối thiểu ở đầu P2, WP-02.16 chỉ mở rộng, thứ tự E), Y7 (`URGENT_EVENTS` ở `ui-base` (D8), cạnh `core-vm -> core-syntax` ở WP-02.21), Y11 (chủ WP model `core-vm`), Y12 (`revs` theo key, merge theo key, `ccm:prefs-changed` mang `revs`, `flush_on_panic` `try_lock` 200 ms), Y13 (case `source: handwritten`, `env` cố định, so theo `env.tz`, cờ `tz_free`); R2A-08 (phần SPEC-02), R2A-10 (phần SPEC-02), R2A-11; R2B-11 (spike proxy `asserted`, TZ, golden viết tay), R2B-12.
- R3, 09/12/2026: áp Z2 (cột "xong khi" tách Agent / Cổng), Z3 (workspace model một chủ WP-02.11 + 02.20, SPEC-08a WP-08.P5.1 chỉ trỏ; đường dẫn `host-core::workspace::service`; theme runtime một chủ SPEC-04 WP-04.2, WP-02.15 chỉ còn `secret_mask` + `fold`), Z4 (bảng WP cột chuẩn, bỏ dòng trống giữa bảng, R3-05; WP-02.17a đến e tách 5 hàng có phase riêng), Z6 (vòng WP-02.21 ↔ WP-04.13: WP-04.13 là chủ `core-syntax`, không chờ 02.21; WP-02.0f hết phụ thuộc ngược vì 01.14a dời về cuối P1; WP-02.6 về P2), Z9 (02.1, 02.3 phụ thuộc id WP; 02.5 bước trỏ C1 đến C6 + SPEC-09 7.2, phụ thuộc "không"; 02.6 spike fail thì dừng báo main; 02.7 nguồn 24 case `connection.batch.test.ts`; 02.10 bước theo B1; 02.14 phụ thuộc WP-04.6; 02.16 phụ thuộc WP-06.S6).
- Sửa SPEC SAI 10/12/2026: WP-02.17a đến 17e tách số kênh desk / shell theo handler thật (17d 85 thành 58), thêm WP-02.17f (33 kênh desk sót); kênh shell type hoá khi `host-core` nhận handler.
- Áp trả lời R3, 09/12/2026: `reviews/ANSWERS-R3.md` C1 + C2 (token 22 + 4 alias kèm nhóm shape theo theme), C3 (Layout / Drawable / Flutter preview port native, kênh vẫn type), C6 (`derive::inbox_answer` dùng chung cho Inbox Send và ô trả lời notification, WP-02.8), C31 (cột "xong khi": agent tự build debug / QA + E2E nhóm WP).
