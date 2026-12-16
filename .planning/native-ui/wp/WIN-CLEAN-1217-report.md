# WIN-CLEAN-1217 Report

Trạng thái: xem dòng cuối (kết quả test / clippy).

## native-arch-check

Trước: 36 vi phạm Rust (35 trong phạm vi + ffi-swift + ui-base). Sau: 2, đều ngoài phạm vi gói.

| File | Trước | Sau | Module con |
|---|---|---|---|
| host-core disk/clean.rs | 1369 | 333 | clean/{util,service,scan,remove,command,app_deps} |
| disk/clean_dev.rs | 1090 | 215 | clean_dev/{runner,scan_js,sdk,sdk_scan,docker} |
| disk/clean_sys.rs | 679 | 158 | clean_sys/{scan_a,scan_misc,real} |
| disk/map.rs | 967 | 81 | map/{wire,history,dm,fsops,manage} |
| disk/moves.rs | 1278 | 178 | moves/{wire,journal,svc,plan_run,back,app_deps} |
| disk/organize.rs | 982 | 165 | organize/{plan,svc_a,exec,watch,runtime} |
| disk/snap.rs | 693 | 65 | snap/{codec,store,compare,sched,runtime} |
| disk/apps_reg.rs | 557 | 69 | apps_reg/{parse,derive,uninstall} |
| disk/apps.rs | 479 | 147 | apps/{ops,leftovers} |
| disk/apps_left.rs | 430 | 105 | apps_left/{find,roots} |
| disk/guard.rs | 483 | 101 | guard/{path,rules,canon} |
| disk/ram.rs | 425 | 84 | ram/{svc,os} |
| menu_toast.rs | 402 | 358 | menu_toast/parse |
| preview/serve.rs | 423 | 328 | serve/wire |
| pty/host.rs | 427 | 241 | host/res |
| remote/ctx.rs | 412 | 332 | ctx/tokens |
| remote/relay.rs | 425 | 373 | relay/conns |
| remote/mod.rs | 497 | 306 | remote/api |
| remote/relay_setup.rs | 442 | 239 | relay_setup/deploy |
| remote/relay_wrangler.rs | 406 | 299 | relay_wrangler/quick (#[path]) |
| term_hub.rs | 553 | 316 | term_hub/{runner,tests} |
| agent_env/presets.rs | 422 | 241 | presets/tests |
| bug_report.rs | 498 | 366 | bug_report/tests |
| ipc/chat.rs | 596 | 391 | chat/tests |
| core-vm js_re.rs | 480 | 248 | js_re/{parse,tests} |
| core-vm git_refs/log_state.rs | 468 | 325 | log_state/pages |
| core-vm collate/latin.rs | 536 | 7 | latin/{latin0,latin1} + find() |
| core-vm text/fold_table.rs | 2351 | 17 | fold_table/{base0..base5,marks0} + base_of() |
| term-core client.rs | 456 | 280 | client/conn |
| win changes/model.rs | 377 | 280 | model/{tones,tests} |
| win inbox/model.rs | 311 | 241 | model/tests |
| win launch/model.rs | 328 | 257 | model/tests |
| win orbit/board_model.rs | 355 | 287 | board_model/tests |
| win vm/model.rs | 380 | 294 | model/tests |

Cách tách: child module `use super::*`, item chuyển sang `pub(super)`, parent `pub use child::*` giữ nguyên đường dẫn public; impl block chia nhiều module. Inline `mod tests` đưa ra `<tên>/tests.rs`.
Duy nhất đổi code (không đổi hành vi): fold_table / latin chia bảng thành chunk, lookup bằng `partition_point` rồi binary search trong chunk (`base_of`, `latin::find`); bảng đã sắp xếp nên kết quả y hệt.

Còn lại (ngoài phạm vi gói, không đụng): `ffi-swift/src/vm_dto.rs` 619 (crate mac FFI), `ui-base/src/theme/generated.rs` 4122 (file sinh tự động).

## lint-ui-strings

Vẫn 3 lỗi, đều là Swift trong apps/mac (GitLogTable:74, DeviceMenu:96, FooterChips:81). Gói cấm đụng apps/mac, nên không sửa. Phía win không có lỗi.

## lint-feedback

Win: 3 own-timer đã hết (còn 6 ở mac, để nguyên). Sửa:
- inbox/keys.rs snooze: `kit::delayed` thay `cx.spawn` + `timer`.
- orbit/board_menu.rs flash: `kit::delayed` có guard `seq` (đã có sẵn), bỏ field `notice_task` (board_state.rs).
- rail/filter.rs debounce: `kit::delayed` + `window::bounds::Debounce` (`filter_gen`) thay `filter_task`; `clear_query` bump để huỷ lượt đang chờ.

## Test

Xem cuối file.

Kết quả (2026-12-17):
- `cargo test --locked -j 8 -p host-core -p core-vm -p term-core`: 74 binary ok, 0 fail.
- `apps/win cargo test --locked -j 8 --no-fail-fast`: 50 binary ok, 746 test lib, 0 fail. `cargo clippy --all-targets -D warnings` (win): sạch.
- clippy -D warnings core: còn lỗi có sẵn từ trước, không do gói này: `host-core/src/instance.rs:190 forward` (dead code), `core-vm/src/diff/inline.rs:69` (cloned_ref_to_slice_refs), `term-core/tests/record_hub.rs:7` (unused import). Không sửa vì ngoài các file đã tách. term-core `--lib` clippy sạch.
- native-arch: 36 -> 2 (ffi-swift vm_dto.rs, ui-base generated.rs: ngoài phạm vi). lint-ui-strings: 3 lỗi, đều apps/mac (cấm đụng). lint-feedback: win 0, mac 6 (để nguyên).
- Không đụng app/{root_launch,root_ops,root_modes,toasts}.rs, vm/{marks,model_marks}.rs.
