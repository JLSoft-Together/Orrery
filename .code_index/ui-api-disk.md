# ui-api: domain disk + agent data typed (WP-02.17e)

Khung chung, bất biến: `ui-api.md`. Cách bọc giống `ui-api-tele.md`: `bind::<Req, Resp>(desk, MODULE, channel)` (ở `git/fwd.rs`) bắt handler cũ qua `core_desk::Caller::handler` TRƯỚC khi đăng ký typed đè lên cùng kênh; state / service (`DiskWatch`, `AgentDataService`, `res_kill`) vẫn ở `core-desk`. Req dùng `obj_req!` (object 1 tham số) / `pos_req!` (theo vị trí), field sai kiểu rơi về `None` giống `as_str` / `as_f64` của handler cũ.

| File | Nội dung |
|---|---|
| `apps/core/crates/ui-api/src/disk/{mod,types}.rs` | 5 kênh desk `ccm:disk-{state,refresh,set,projects,open}`: `DiskState` (+ `DiskDrive`), `DiskSetReq`, `DiskProjectsReq`; `disk-set` trả `Option<DiskState>` (`null` khi `warnGb` ngoài 0/5/10/20/50); `DiskAlert` là payload `desk:disk-alert` |
| `apps/core/crates/ui-api/src/agent_data/{mod,types}.rs` | 9 kênh `ccm:agentdata-*` + `ccm:res-kill` (module `resources`): `AgentDataState` (+ `AgentDataPlace`, `AgentDataMove`), `Option<Vec<AgentDataRoot>>` cho scan (+ `AgentDataGroup`, `AgentDataEntry`), `AgentDataOutcome` phẳng cho clean / strip / move / undo / delete-original / discard (`ok`, `error?`, `procs?`, `files?`, `bytes?`, `skipped?`, `path?`), `ResKillResult`, `AgentDataProgress` (payload `ccm:agentdata-event`) |
| `apps/core/crates/ui-api/tests/contract_{disk,agent_data}.rs` | so JSON cũ / typed từng bước (`rd::run_pairs`), fixture `tests/contract/ccm_{disk,agentdata,res}-*.json` ghi bằng `UI_API_RECORD=1 cargo test -p ui-api --test contract_disk`; `inline()` cho shape không dựng được (level warn / danger, move / undo / delete / strip thành công, `running` + procs, `res-kill` ok) |

## Bất biến

- 15 kênh desk typed (disk 5, agentdata 9, res-kill 1). Shell chưa typed, chờ host-core: `ccm:diskmap-*` 19 (`disk_map.rs`), `ccm:diskmove-*` 10 (`disk_move.rs`), `ccm:diskclean-*` 6 (`disk_clean.rs`), `ccm:organize-*` 8 (`disk_organize.rs`), `ccm:diskapps-*` 5 (`disk_apps.rs`), `ccm:diskram-*` 2 (`disk_ram.rs`), `ccm:sys-sample` (`sys_sample.rs`).
- An toàn test: HOME / data dir tạm (`rd::world()`), `CCM_E2E_DISK` trỏ file `{free,total}` giả, host giả `agentData.confirm` trả 0 / 1 theo `Step.confirm`, `agentData.pickFolder` trả `null` (move / strip luôn dừng ở `cancelled`). Bước clean có xoá file chạy bằng `sd` (confirm = hủy), không chạy 2 lần trên cùng cây. `ccm:agentdata-move` chạy cho `codex` (root không tồn tại) để không phụ thuộc process `claude` thật. `res-kill` chỉ chạy nhánh `invalid` / `unavailable` (host không trả `resources.report`), không bao giờ tới `kill_tree`.
- Số trong Resp là `f64` (`ts(type = "number")`), `pid` cũng `f64`.
- Cần gọi `ui_api::{disk,agent_data}::register` SAU `Desk::standard` (glue ở WP sau).
