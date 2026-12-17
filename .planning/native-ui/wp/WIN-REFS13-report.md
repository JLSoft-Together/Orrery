# WIN-REFS13: báo cáo

Trạng thái: đã sửa theo lượt review 1 (mục "Lượt sửa sau review"), chờ main nghiệm thu. Chưa commit.

## CẦN BÁO CHỦ NHÂN: quyền file của core trên app Windows

**Lỗi nền tìm thấy.** App Windows native chưa bao giờ gọi `host_core::preview::ipc::install`, nên core không có cổng quyền file và từ chối mọi kênh git ghi. Đã thêm đúng 1 dòng ở `apps/win/src/vm/core_source.rs:199` (main đồng ý). Bỏ dòng này thì test core thật đỏ với `preview gate not ready` (đã chạy thử rồi trả lại).

**Mặc định của core là full access BẬT.** `preview/grants.rs:98`: `full.unwrap_or(file.is_some())`. Khi data dir chưa có `preview-full-access.json`, core tự coi là được phép với mọi ổ đĩa, không hỏi câu nào. Nghĩa là thêm dòng trên xong, app native có cùng quyền rộng như bản Tauri đang chạy. Con giữ nguyên mặc định, không đổi `Gate` / `full_access`. Hộp "cho phép thư mục" chỉ hiện khi chủ nhân đã tắt full access. App native hiện chưa có chỗ nào gọi `ccm:full-access`, tức chưa có nút để tắt.

**Kênh trước đây bị từ chối, nay qua được cổng** (đọc code `core-desk`, con CHƯA bấm thử từng màn):

| Chỗ gọi trong `apps/win/src` | Kênh | Ghi đĩa |
|---|---|---|
| `features/agent/turn.rs:63,66,144` và `features/orbit/board_turn.rs` | `cp-diff`, `cp-state`, `cp-restore` | `cp-restore` có, core hỏi lại |
| `features/agent/turn.rs:150` | `git-commit` | có |
| `features/agent/context.rs` | `ctx-sources`, `memory-doctor`, `perm-read`, `perm-allow` | `perm-allow` có, core hỏi lại |
| `features/agent/notes.rs` | `notes-read`, `notes-write` | `notes-write` có |
| `features/agent/session.rs` | `overlap-files`, `overlap-dryrun` | không |
| `features/run/view.rs` | `run-detect`, `run-configs`, `run-start` | `run-start` chạy lệnh |
| `features/files/{load,prepare}.rs` | `read-file`, `request-access` | không |

Lưu ý: `git-commit` ở `turn.rs` còn cần repo đã được đăng ký. `cp-state` có đăng ký, nên mở màn turn trước thì chạy được; gọi thẳng thì vẫn `denied`.

**Lỗi có sẵn, không sửa trong gói này:** nút commit rồi push ở `features/agent/turn.rs:170` gửi `ccm:git-push` chỉ có `root`, không có `ref`, nên core luôn trả `denied` (`preview/ipc_git.rs`, trước đây là `branches.rs:334`). Commit thì được, push thì không bao giờ chạy. Bản báo cáo trước ghi nhầm là kênh này đã chạy được.

## Lượt sửa sau review

| Mục | Sửa | Test |
|---|---|---|
| H1 core | `push_preview` trả `head`, log lấy theo hash đó. `ccm:git-push` chốt hash 1 lần, quét và push cùng hash, `head` cũ thì trả `stale`. Upstream đặt riêng sau khi push xong (gồm cả `branch.autoSetupRebase`), lỗi đặt upstream vẫn trả `ok` kèm `detail` | `preview/branches/push_tests.rs` |
| H1 UI | Push và "Vẫn push" gửi `head` của bản xem trước đang hiện. Đang có cảnh báo secret thì không nạp lại. `stale` thì nạp lại, báo, chờ người dùng bấm, quét lại. Không có `head` thì khoá "Vẫn push" và giữ màn cảnh báo | `gitlog_refs/push_safety.rs` |
| M2 tài khoản | Khoá Push tới khi lưu xong, kể cả đóng rồi mở lại dialog. Mỗi lúc 1 lệnh lưu, chọn nhanh thì chỉ lưu lựa chọn cuối. Lỗi thì báo và hiện lại lựa chọn cũ | `push_waits_for_the_picked_account_...`, `the_last_picked_account_wins`, `an_account_that_was_not_saved_...` |
| L1 | Gõ tên sai trước bản xem trước đầu thì báo lỗi tên, sửa tên là chạy tiếp | `a_bad_name_typed_before_...` |
| L2 | Giữ Enter / Space không bấm lại nút ở chân dialog Push, New branch và thanh dọc (gồm menu có Delete). Không sửa kit | `a_held_enter_pushes_once_...` |
| L3 | Repo đã đăng ký mà vẫn `denied` cho lệnh có `ref` thì thành lỗi `gone`, chữ riêng | `a_known_repo_that_still_refuses_...`, core thật |

**Đỏ trước khi sửa.** Core: 5 test trong `push_tests.rs` (3 test còn lại xanh sẵn, dùng để giữ hành vi cũ). Win: 11 test `push_safety`, 1 test `push_sends_exactly_...` (đổi theo field `head`), 1 test `git_remote`. Trong đó `a_held_enter_...` lúc đầu đỏ vì test Tab sai nút; sửa test rồi tắt riêng phần chặn phím thì vẫn đỏ: nhận 3 lần bấm thay vì 1. `a_real_click_...` đỏ vì chưa có `head`, không phải lỗi bấm chuột. Test nút Manage (`wiring.rs`) xanh ngay từ đầu.

**Nên biết.**
- Push bằng hash nên hook `pre-push` của repo thấy tên ref local là hash, không còn là `refs/heads/<tên>`.
- `desk:gh-ci-push` giữ nguyên, vẫn tự tra SHA theo tên ref sau khi push. Nếu có commit chen vào đúng lúc push thì nó theo dõi CI của commit mới, chưa lên remote. Chưa sửa vì main yêu cầu không đổi.
- Web, Tauri, điện thoại không gửi `head`: được chốt hash giữa quét và push, nhưng commit chen giữa xem trước và push thì vẫn đi kèm (có quét).

**Nơi dùng kiểu dữ liệu.** `packages/shared/src/gen/{PushReq,PushPreview}.ts` đổi, sinh bằng `scripts/ts-gen.mjs`. `apps/mac` và `ffi-swift` không dùng `PushPreview` / `PushReq` nên không cần dựng lại vì kiểu, không thêm dòng vào checklist Mac. `apps/web` dùng kiểu viết tay ở `packages/shared/src/gitBranch.ts`, `apps/mobile` có lớp Dart riêng; cả hai bỏ qua field lạ.

**Sơ suất khi chạy.** `ts-gen.mjs` lấy luồng từ `JIN_MAX_THREADS` (7), nên lần đầu chạy `-j 7` vài phút. Con dừng đúng tiến trình của mình và chạy lại với 4 luồng. Trong lúc đó `packages/shared/src/gen` bị trống tạm thời, nay đã đủ file.

## Nối dây thật

- Nút trong UI gọi `vm/git_remote.rs` `ask` (chạy trong `cx.background_spawn`), qua `hub(cx)`.
- App thật đặt `ChannelHub(CoreChannels)` ở `apps/win/src/window/core_boot.rs:77`, rồi `apps/win/src/vm/core_source.rs` `CoreChannels::call` gọi `host_core::ipc::dispatch`.
- Tab Git Log tạo `LogView` và gắn nút Manage ở `apps/win/src/app/tools.rs:112`.
- Test `gitlog_refs/core.rs` boot core thật qua `CoreSource` như app (mặc định, không headless), trong process con có HOME và data dir riêng, remote là repo bare trên đĩa tạm.

## Tiêu chí

| Mã | Kết quả | Bằng chứng |
|---|---|---|
| REF-001 | đạt | `tab_reaches_the_tree_...`, cảnh refs |
| REF-002 | đạt | `the_tooltip_tells_the_state_in_words`, cảnh refs. Kit không có icon Tag / Star: tag dùng icon commit, yêu thích dùng icon ghim |
| REF-003 | đạt | `tab_reaches_the_tree_...`, `the_search_box_narrows_the_tree` |
| REF-004 | đạt | `refs_model_tests`, `tab_reaches_the_tree_...` |
| REF-005 | đạt | `the_toolbar_works_by_keyboard_...`, `the_more_menu_opens_by_key_...`, `navigate_loads_pages_...` |
| REF-006 | đạt | `favorites_width_and_hiding_are_remembered`, `compare_shows_both_sides_...`, `vm::prefs` |
| PSH-001 | một phần | Mở từ thanh công cụ: đạt. Từ PR panel và Explorer Changes: CHƯA (ngoài phạm vi) |
| PSH-002 | đạt | `push_sends_exactly_the_shown_preview_once`, `typing_waits_...`, core thật |
| PSH-003 | đạt | `push_model_tests`, `typing_waits_...` |
| PSH-004 | đạt | `upstream_follows_the_preview_...`, cảnh push |
| PSH-005 | đạt | `a_refused_push_...`, `secrets_stop_the_push_...`, `the_scan_flag_follows_the_setting`, core thật |
| PSH-006 | đạt với dữ liệu giả | `accounts_are_picked_per_repo_...`, `push_safety.rs`, nút Manage qua `app/tools.rs` (`wiring.rs`). Chưa thử với tài khoản GitHub thật |
| PSH-007 | đạt | `escape_closes_and_the_focus_goes_back` |
| BRN-001 | đạt | `new_branch_checks_the_name_live_...`, core thật |
| BRN-002 | đạt | `update_and_delete_send_the_picked_ref_...`, core thật |
| STS-002 | đạt | `stash_menu_lists_applies_...`, core thật |
| STS-003 | đạt | `stash_menu_lists_applies_...` (code `conflict`) |

Tổng 16/17 đạt, PSH-001 một phần.

## An toàn

1. Push đúng bản xem trước, khoá khi đang gõ, bỏ trả lời cũ: `push_is_locked_...`, `a_late_reply_...`, `push_sends_exactly_...`. Enter trong ô tên không push.
2. Không force, không tự thử lại: `push_request_has_..._no_force`, `a_refused_push_is_never_sent_again`; trên repo thật, ref trên remote giữ nguyên sau non-fast-forward.
3. Quét secret: cờ lấy từ setting `secret_guard`. Bị chặn thì hiện số chỗ, đường dẫn, dòng, loại; đoạn đã che cũng không giữ lại. "Vẫn push" là nút riêng, gửi `scan: false`.
4. Delete / Drop: core thật hỏi qua `WinUi::confirm`, bấm Huỷ thì branch và stash còn nguyên.
5. Khoá khi bận, đóng pane giữa chừng: `the_toolbar_works_...`, `closing_the_pane_while_commands_run_is_harmless`.

Giới hạn: "không gọi trên thread UI" được kiểm bằng đọc code (`background_spawn`) và `debug_assert` trong `WinUi::ask`. Test GPUI chạy một thread nên không chứng minh được điều này.

## Số test

- Lượt 1: `--lib features::gitlog` 36 pass, `--lib vm::` 309 pass, `--test gitlog_refs` 21 pass, `--test git_log` 14 pass.
- Lượt sửa, core: `-p ui-api -p core-desk` 1338 pass, 0 fail (gồm contract / golden). Giữa chừng `contract_git` đỏ 1 ca vì file mẫu không có `head`; sửa kiểu `PushPreview.head` (rỗng thì không ghi ra), không đụng file mẫu. `npm run typecheck` pass (chạy trước lần sửa này, file TS không đổi từ đó).
- Lượt sửa, win: `--test gitlog_refs` 33 pass (1 ignored là process con), `git_log` 14, `arch` 5, `core_host` + `host_ui` 5. `--lib` (`features::gitlog`, `vm::`, `ui::i18n`) 353 pass, 1 fail: `vm::file_view::tests::resolve_stays_inside_the_root`, file của gói khác.
- `--test arch`, clippy: xem mục cuối.

## Ảnh

`.jin/shots/refs13/win-gitlog-{refs,push,new-branch,stash}--{galaxy--vi,orrery-light--en}--1280.png`.

## Lệch so với brief

- Code hiển thị 5 phần viết liền rồi mới chạy test giao diện chung, không test từng phần trước khi sang phần sau.
- New branch, Delete, Favorite nằm trong menu More của thanh dọc, đúng như REF-005 và bản web.
- Menu More đóng sau khi bật / tắt tuỳ chọn view (web giữ mở).
- Mấy lần chạy test đầu, core được boot với service `update-start` chưa chặn nên có thể đã gửi 1 yêu cầu kiểm bản cập nhật (chỉ đọc). Nay test trỏ feed về `127.0.0.1:9`.

## Ngoài phạm vi ban đầu (main đã đồng ý)

- `vm/prefs.rs`: `log_favorites`, `log_refs_view`, `log_refs`; giá trị hỏng về mặc định, không mất trường khác.
- `vm/core_source.rs`: 1 dòng `install`.
- Không dùng kênh watch của cổng nên không cần `release` khi đóng pane.

## Để lại cho gói khác

- Kit `Dialog`: Tab chỉ xử lý ở hai mép danh sách, đứng ở giữa thì Tab không đi đâu (`core-vm/src/focus.rs` `trap_tab` trả `Default`). Dialog nào có từ 3 điểm dừng đều dính. Gói này tự xử lý trong `render_ops.rs` `cycle_tab`.
- `vm/git_log_sample.rs` đặt tên ref remote là `main` thay vì `origin/main`, lệch dữ liệu thật.
- Đã sửa trong phạm vi: menu chọn branch cũ hiện `origin/origin/main`.

## Arch và clippy

- `--test arch`: 5 pass. File của gói này đều dưới 400 dòng.
- `scripts/native-arch-check.mjs`: 1 vi phạm có sẵn (`generated.rs`), không thuộc gói này.
- Clippy `--all-targets`: không có cảnh báo nào ở file của gói. `-D warnings` trên cả crate lúc chạy còn bị chặn bởi file agent khác đang sửa (`vm/file_view.rs:163`, `features/files/json.rs`, `features/changes/render_split.rs`).
- `--test core_host --test host_ui`: 5 pass sau khi thêm dòng `install`.
- Ảnh đã tự xem 2 lượt: lượt đầu thấy 4 lỗi hiển thị (số commit ra giữa header, ô nhập không viền, chữ quá to, câu lệnh bị cắt), đã sửa và xem lại.

## Gate `npm run qa -- --no-e2e`

Không chạy trọn: script gọi `cargo test --locked -j 7` cả bộ `apps/win` (kể cả khi có `--no-cargo`), trái giới hạn `-j 4` và không full suite. Con đã lỡ để nó chạy khoảng 3 phút rồi dừng đúng process của mình. Các check native còn lại chạy riêng:

- `lint-test-ids`, `e2e-coverage`: 0 lỗi.
- `lint-ui-strings`: tìm ra 2 cảnh báo ở `vm/git_remote.rs`, đã sửa. Còn 3, đều của `apps/mac`.
- `lint-feedback`: 7 cảnh báo, không có file nào của gói này. `native-arch-check`: 1 có sẵn.
