# core-vm: agent_tools (WP-08.P8.1) + chip tài khoản (WP-08.P4.16)

View-model thuần cho P8 (turn review, queue, clash, overlap, resume, perm advisor, context, plan board, session tools, commit footer), port từ `apps/web/src/features/agent-tools/lib/*`, khớp TS qua golden. Không IO: host đọc / ghi prefs, gọi `ui-api`.
Report: `.planning/native-ui/wp/WP-08.P8.1-report.md`, `.planning/native-ui/wp/WP-08.P4.16-report.md`.

## Module (`apps/core/crates/core-vm/src/agent_tools/`)
- `queue.rs` (promptQueue: max 50 mục, 20 000 UTF-16; `turn_ended` chỉ working -> idle; không bao giờ Enter), `resume.rs` (resumeSchedule; `reset_label` nhận closure offset múi giờ, thứ en / vi theo ICU: `Thứ 2`, `CN`).
- `touches.rs::build_touch_index` (agentTouches; `TouchIndex.files` là Vec giữ thứ tự chèn), `clash.rs` (clash list / pair key / ignore max 200), `overlap.rs` (`root_key`, `overlap_hits`), `who.rs` (`who_is_editing`, `checkout_of`).
- `plan.rs` (parse checklist, `toggle_item` giữ nguyên byte và kiểu xuống dòng, `is_plan_file`), `perm_rule.rs` (bản Rust của `parsePermRule` / `isRiskyPermRule` / `permRuleCovered` ở `packages/shared/src/permissions.ts`; core-desk có bản riêng, core-vm không được dep core-desk), `perm.rs` (permAdvisor).
- `ctx.rs` (ctxSources + contextWarn; `measured` chỉ đọc 3 field token thật, không đoán), `commit.rs::suggest_commit_message` (max 72), `tools.rs` (sessionTools; `ToolRow` giữ field lạ qua `flatten`).
- `turn.rs` (turnEdits + turnEdges; `PathSet` giữ thứ tự chèn, `split_by_session` generic qua trait `EntryPaths`), `turn_review.rs` (`cp_label`, `turn_pair`, `latest_turn_pair`).
- `prefs.rs` (F5): key `ccm.promptQueue.<pane>`, `ccm.resumeSchedule`, `ccm.resumeText`, `ccm.contextWarned`, `ccm.clash.ignored`; `load(entries, now)` đọc đúng chuỗi web đã ghi, `*_write` trả `PrefWrite { key, value: None = xoá }`. Queue / resume trên web ở sessionStorage, native giữ qua restart.
- Regex JS dùng `crate::js_re::Re` (cache `OnceLock`).

## Chip tài khoản (`accounts/chip.rs`, WP-08.P4.16)
- `chip_menus(list_reply, limits, now)`: 1 `ChipMenu` mỗi agent (claude, codex) từ reply `ccm:accounts-list`: `visible` (>= 2 dòng, ẩn khi chỉ "Máy này"), `label`, `auto_row` (Some khi có thể "Tự chọn"), dòng radio (checked, relogin, expiry, `limit_pct`). Không token: đi qua `normalize_group`.
- `pick_request(menu, id)` trả `("ccm:accounts-pick", [provider, id])`, None khi id lạ hoặc đã chọn.
- `ui-api::accounts` list / pick đã type hoá + contract test từ trước (`ui-api/src/accounts/`, `tests/contract_accounts.rs`).

## Golden
- Target `at_*` 15 module trong `apps/web/src/golden/targets.ts` (137 case). Runner `tests/golden_fns/{agent_tools,agent_tools_more}.rs`. Unit thêm: `tests/agent_tools.rs`, `prefs.rs`, `chip.rs`.
- `serializeWarned` không vào golden: input Set mất thứ tự chèn khi export; test bằng Rust.
- Hàm callback (`turnKey`, `alive`, `inside`, `keyOf`) tra bảng theo tham số đầu (`by_first`), vì `.filter` truyền thêm index.
- `at_touches/caps-the-number-of-files.json` khoảng 1 MB (test cap 2000 file).
