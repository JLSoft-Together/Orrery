# GAP: app mac còn thiếu gì so với app Windows (2026-12-22)

Soát chỉ đọc code, không build, không chạy. Căn cứ: `PLAN-2026-12-22-mac-parity.md`.
"Đã xác nhận" = đã tra view / model / chỗ gắn trong `apps/mac/Sources`. "Chưa chắc" = ghi rõ ở từng dòng.
Đường dẫn: `W/` = `apps/win/src/`, `M/` = `apps/mac/Sources/`, `C/` = `apps/core/crates/`. Channel bỏ tiền tố `ccm:`. Cỡ S / M / L.

## Plan sơ bộ cần sửa

- Git Log mac ĐÃ CÓ fetch, cập nhật / tạo / xoá / so sánh / yêu thích nhánh (`M/FeatureGit/Log/GitLogRefsModel.swift:196-262`). Thiếu push, không thiếu "fetch / tạo nhánh".
- Công tắc tự lưu có (`M/FeatureSettings/Pages/SettingsPrefDefs.swift:59`, `SettingsPagesWork.swift:24`), chưa chỗ nào đọc: đúng.
- `Kit/CodeEditor.swift` có nhưng CHƯA được gắn vào app nào (chỉ test). Không phải "có sẵn, chỉ thiếu lưu".
- `Kit/ImageCompare.swift` có, chưa feature nào dùng.
- Mac đọc file bằng FileManager (`M/OrreryBridge/Files/FileSource.swift:49`), không qua core.
- Gói còn bỏ sót: Devices cài APK, amend, stash pop / drop, discard all, đánh dấu đã giải quyết conflict, và mục "Ngoài M1..M9" cuối file.

## M1: sửa file (cỡ L)

### Mac đang có

- `M/FeatureFiles/Model/FilesModel.swift`: cây, mở chỉ đọc (max 2 MiB), tìm trong file. View `Views/FilesView.swift`. Gắn: `M/Router/RootView.swift:211`, cache `AppModel+Tools.swift:57` theo `tab.id`.
- `M/OrreryUI/Kit/CodeEditor.swift` + `CodeEditorCore.swift`, `CodeEditorTextView.swift`, `CodeEditorLogic.swift`:
  - Có: NSTextView sửa được, undo / redo gom nhóm (max 500), giữ IME (marked text), tab 4 dấu cách, tự thụt dòng, smart Home, tô cú pháp tăng dần (tắt khi quá giới hạn, có notice), minimap, `text`, `caret`, `setText(text,path)`, `setCaret`, `seek(line)`, `onChange`.
  - Chưa có: số dòng, phím Lưu, thanh tìm trong editor, gutter lỗi, từ dưới con trỏ, chế độ chỉ đọc, hỏi "đang gõ IME" từ ngoài. `setText` xoá undo + đưa cuộn / con trỏ về đầu (reload từ đĩa mất vị trí).

### Luồng Windows (đã xác nhận)

| Luồng | Windows | Channel và tham số |
|---|---|---|
| Vào sửa: nút Sửa hoặc phím E | `W/features/files/edit.rs:102` | `read-file [path]` lấy `text, size, mtimeMs, invalidUtf8, bom, eol` |
| Lưu: Cmd+S / nút | `edit.rs:203` | `file-write [{path,text,expectedMtime,auto?}]` trả `{ok,mtimeMs,size}` hoặc `error` = `conflict, denied, missing, too-large, encoding, busy, failed` |
| Đĩa đổi ngoài app | `watch.rs`, `edit_guard.rs:25-95` | `watch [thư mục chứa file]` / `unwatch`; event `preview-changed {root,paths}` (khớp theo tên file) rồi đọc lại |
| Conflict: Nạp lại / Ghi đè | `edit_guard.rs:97-176` | mỗi nút 1 confirm nêu tên file; Ghi đè = lấy mtime mới rồi lưu |
| File biến mất: nút "Lưu lại" | `edit_guard.rs:178-220` | `create-entry` rồi `file-write` không `expectedMtime`; `exists` thì chuyển sang conflict |
| Rời file khi dirty (mở file khác, Xong, đóng tab) | `closing.rs` `guard_leave`, `request_close`, `W/features/workspace/closing.rs:25` | dải Lưu / Bỏ thay đổi / Huỷ; đang conflict thì Lưu bị chặn, báo xử lý đĩa trước; tự lưu bật thì đóng tab tự lưu |
| Thoát app | `closing.rs:36-95`, `C/host-core/src/lifecycle.rs:298-336` | app gửi `editor-dirty [[{path,name}], autoSaveOn]`; core phát `editor-save-all(id)`, app trả `editor-save-reply [id, ok]` (core chờ max 15 s); core hỏi Lưu / Bỏ / Huỷ, lưu lỗi thì báo và không thoát |
| Update / khởi động lại | `lifecycle.rs:275`, `closing.rs` `flush_drafts` | event `editor-draft-flush(id)`, ghi nháp rồi `editor-save-reply` (max 1 s) |
| Tạo file / thư mục | `entry.rs`, `entry_render.rs` | `create-entry [{root,parent,name,kind:"file"\|"directory"}]`, form tên inline, tạo file xong mở luôn |
| Đổi tên | `entry.rs` `start_rename` | `rename-entry [{root,path,name}]`; dirty bên trong thì chặn (`files.entry.dirty`), kiểm lại lúc xác nhận |
| Xoá | `entry.rs` `start_trash`, `confirm_trash` | `trash-entry [{root,path}]` (vào Trash); 1 confirm của app, câu riêng cho thư mục; dirty thì chặn |
| Nháp | `drafts/{mod,queue,offer,list}.rs`, `W/app/drafts.rs` | `draft-write {path,root,owner,text,baseMtime,exit,seq,live}`, `draft-delete {path,owner,seq}`, `draft-list {path?,live,seen?}`, `draft-read {path,owner}` |
| Đang chặn quyền | `W/features/files/load.rs:266` | `request-access [path]` |

Menu chuột phải trên cây + phím đổi tên / xoá lấy từ `core_vm::explorer::menu::explorer_key` (`C/core-vm/src/explorer/menu.rs`, phía mac: Delete / Enter theo `mac=true`).

### Trạng thái, giới hạn, pref

- Trạng thái editor: chưa lưu / đang lưu / đã lưu; note `Conflict(mtime)`, `Failed(key)`, `Gone`; `Leave` = Close / Tab / Open(path,line); `Confirm` = Reload / Keep. Phiên lưu: `C/core-vm/src/editor/session.rs` (`revision, saved_revision, saving, failed`), gõ tiếp khi đang lưu thì vẫn dirty.
- Chặn sửa: `editor/edit_block.rs`: không phải text, UTF-8 hỏng, > 2 MiB, > 50.000 dòng, không có core. Core: xem max 2 MiB, ghi max 4 MiB, giữ BOM + EOL, ghi temp + rename (`C/core-desk/src/preview/files.rs:7-8, 257-320`).
- Đĩa đổi: mtime lệch < 0,5 ms thì bỏ qua; dirty thì Conflict, sạch thì tự nạp lại. Đọc lỗi thử lại 1 lần sau 300 ms rồi mới `Gone`. Đang lưu thì không kiểm; reply đọc cũ hơn lần ghi thì đọc lại.
- Pref: `ccm.autoSave` = `off` (mặc định) / `afterDelay` / `onFocusChange` / `onWindowChange`; `ccm.autoSaveDelay` 500 / 1000 / 2000 / 5000 (mặc định 1000). `onFocusChange` ăn cả blur lẫn mất focus cửa sổ. Hoãn khi conflict / gone / đang confirm / đang hỏi rời / lưu lỗi / IME (`W/features/files/autosave.rs`). Gửi `auto:true` để core gộp local history.
- Nháp: ghi sau 2 s ngừng gõ, max 10 s; owner 16 hex mỗi editor, `seq` tăng dần (core trả `stale`); max 2 MiB, max 50 bản, 14 ngày; secret không ghi (`secret`). Xoá chỉ khi đã Lưu hoặc bấm Bỏ. Khi mở file: banner Khôi phục / So sánh / Bỏ nháp (Bỏ có "Bỏ hẳn"); đĩa đã đổi thì khôi phục xong vào Conflict. Lúc mở app có thông báo số nháp + danh sách (Mở tệp, Sao chép, Bỏ). Chữ: `apps/win/i18n/dr`, `i18n/w5`.

### Bẫy riêng của mac (đã xác nhận)

1. `LocalFileSource.classify` decode UTF-8 lossy, không có `mtimeMs`. Sửa file BẮT BUỘC đọc qua `read-file`.
2. Mac không gọi `confirm_quit`: `M/AppShell/Core/CoreLifecycle.swift:74-102` gọi thẳng `shutdown()`; `AppController.swift:143` chỉ hỏi pane đang chạy (`QuitGuard`). FFI chưa export `confirm_quit`. Đề xuất: export trong `C/ffi-swift/src/handle.rs` và thay `QuitGuard` bằng luồng core (tránh 2 hộp hỏi); hộp hỏi chạy trên thread riêng, core không được block main.
3. `M/OrreryBridge/ChannelEventBridge.swift:10` chỉ forward 4 event. Phải thêm `editor-save-all`, `editor-draft-flush`, `preview-changed`.
4. Panel phải: `ToolModelCache.keepSide` (`M/Router/ToolModelCache.swift:26-31`) loại model cũ, `drop` xoá `files[tabId]`: mất chữ chưa lưu. Model dirty phải được giữ.
5. `AppModel.closeTab` (`M/Router/AppModel.swift:232`) không hỏi gì; `CloseFlow` (`AppModel+CloseFlow.swift:23`) chỉ hỏi session bận. Cần cổng dirty cho đóng tab, đóng pane, áp layout, đổi project.
6. `presentConfirm` từ chối khi đang có overlay: hộp Lưu / Bỏ / Huỷ nên là dải trong pane như Windows.
7. Cửa sổ đóng chỉ ẩn (`MainWindowController.swift:54`), không mất dữ liệu; vẫn nên tự lưu `onWindowChange`.

Chưa chắc: cwd của pane Files trên mac có luôn nằm trong root cho phép của core (`C/host-core/src/preview/host.rs:106-166`, root từ session / workspace mirror / grants) hay không. Cần nối `request-access` cho trường hợp `denied`.

### Logic thuần: đề xuất

| Phần | Nguồn | Đề xuất |
|---|---|---|
| `edit_block`, `disk_change_action` | core-vm | FFI mới `ffi-swift/src/editor_ffi.rs` (ffi chưa có hàm editor nào) |
| `EditorSession` | core-vm (có trạng thái) | viết lại Swift (~40 dòng) + test theo cùng ca |
| parse reply, `save_outcome`, `entry_outcome`, `args`, `Leave`, điều kiện tự lưu | `W/features/files/{edit_model,entry_model,autosave}.rs` (vm của win) | viết lại Swift trong `FeatureFiles/Model` |
| Kiểm tên file | core trả `invalid` + `reason` | chỉ map chuỗi, không cần FFI |
| Hàng đợi nháp (FIFO, `seq`, owner) | `drafts/queue.rs` | viết lại Swift |
| So sánh nháp | `core_vm::diff::text_diff` | FFI mới (dùng lại cho M2, M8) |

File max 400 dòng: tách `EditSession`, `DraftStore`, `EntryOps` khỏi `FilesModel`. Editor model phải sống trong `FilesModel`, không trong view (đổi tab phải giữ chữ).

## M2: Git và lịch sử file

Mac đang có: Changes (stage / hunk / discard file, commit, tạo stash, đổi nhánh, diff 2 cột, ghi chú), Git Log + refs, Review with Codex. Git chạy process riêng (`M/OrreryBridge/Git/ProcessGitSource.swift`, `ProcessGitWrite.swift:4`), chỉ có lệnh local.

| Thiếu (đã xác nhận) | Windows | Channel | Logic thuần | Cỡ |
|---|---|---|---|---|
| Push có xem trước + chặn secret | `W/vm/git_remote.rs:11-12`, `features/gitlog/push.rs` | `git-push-preview`, `git-push`, `log-refs` | `gitlog/push_model.rs` viết lại Swift | M |
| Cập nhật nhánh qua core (mac đã có bản process, kiểm cho khớp) | `git_remote.rs:7-10` | `git-fetch`, `git-branch-*` | không cần | S |
| Amend, discard all (cả Staged), đánh dấu đã giải quyết conflict | `W/vm/git_write.rs:56,173`, `features/changes/discard_all.rs:13`, `conflict.rs:98` | git local | `changes/flow.rs` viết lại | M |
| Stash: danh sách / pop / apply / drop | `W/features/gitlog/stash.rs` | `git-stash` | `core_vm::git_view::stash` + FFI | S |
| Checkpoint + Turn review | `features/agent/{turn.rs:185-198,turn_hunks.rs:25-60}`, `orbit/board_turn.rs:70` | `cp-state/take/set/diff/file-diff/restore/revert-hunk`, `git-commit` | `core_vm::agent_tools::turn_review`, `worktree::checkpoints` + FFI | L |
| Lịch sử file | `features/files/filehist/history.rs:129,243` | `lh-list`, `lh-read`, khôi phục = `file-write` + `requireHistory` | `history_model.rs` viết lại; diff dùng FFI `text_diff` | M |
| Blame | `filehist/blame.rs:94` | `git-blame` | `core_vm::git_view::blame` + FFI | M |
| So ảnh trong Changes | `features/changes/pics/model.rs:140` | `git-show-image` + `read-file` | Kit `ImageCompare.swift` có sẵn | S |
| Incoming / Outgoing trong Git Log | `features/gitlog/range.rs`, `vm/git_range.rs` | git local | `core_vm::git_refs::tracking` + FFI | S |

## M3: PR / CI / worktree (mac: không có, đã xác nhận; chỉ tạo worktree lúc Launch / từ clash)

| Màn | Windows | Channel | Logic thuần | Cỡ |
|---|---|---|---|---|
| PR: tạo, merge, xoá nhánh, chip | `features/gitremote/{data.rs:9,view.rs,ops.rs,render*.rs}` | `gh-pr`, `gh-repo-account(-set)`, `gh-accounts` | `gitremote/{data,ops}.rs` nằm ở win: đưa xuống core-vm + FFI (`core_vm::pr` có sẵn một phần) hoặc viết Swift | M |
| CI chip (header, rail), log job, watch | `gitremote/{data.rs:10,board.rs}`, `vm/ci_board.rs`, `features/rail/ci_chip.rs` | `gh-ci`, event `gh-event` | `vm/ci_board.rs` viết lại | M |
| Issue: danh sách, mở | `gitremote/data.rs:11`, `render_issues.rs` | `gh-issues` | viết Swift | S |
| Worktree: merge, so sánh, xoá, sweep, config, gợi ý, tạo | `features/worktree/{data,ops,view_ops}.rs` | `wt-compare/merge/cleanup/diff/config/suggest/approve/sweep` | `core_vm::worktree::{flow,checklist}` + FFI, `worktree/data.rs` viết lại | L |

Confirm do core hỏi (merge, sweep, approve): app không hỏi thêm. Riêng tạo PR: nút trong form là confirm duy nhất.

## M4: Accounts, Telegram, điện thoại

| Mac đang có | Thiếu (đã xác nhận) | Windows | Channel | Cỡ |
|---|---|---|---|---|
| Danh sách + chọn (`SettingsPagesAccounts.swift`, `AppModel+Launch.swift:29`) | thêm, đăng nhập, đăng nhập lại, huỷ, xoá | `W/vm/setup_accounts.rs:8-14`, `features/settings/accounts*.rs` | `accounts-add/login/relogin/cancel/remove`, event `accounts-changed` | M |
| Danh sách GitHub chỉ đọc | thêm, xoá, đặt mặc định | `vm/setup_github.rs:4-6` | `gh-account-add/remove/default` | S |
| Bật / tắt + test (`SettingsPagesConnect.swift:45`) | ghép bot, discover, route, topic, bỏ ghép, giờ | `vm/setup_telegram.rs:6-11`, `setup_tele_routes.rs:5-8`, `features/settings/telegram*.rs` | `telegram-pair/unpair/discover/route-set/route-remove/create-topic`, event `telegram-event` | M |
| Bật / tắt, gỡ 1 máy (`:96`) | ghép QR, vai trò, đổi tên, thu hồi tất cả, check, keep awake, log truy cập, mạng tin cậy / chặn | `features/settings/{pair_qr,remote_phones,remote_log,remote_guard_view,remote_tools}.rs` | `remote-pair-start/cancel`, `remote-device-role/rename`, `remote-revoke-all`, `remote-check`, `remote-keep-awake`, `remote-guard` | L |
| Hiện trạng thái relay | relay (cài / gỡ / xoá Worker), push, share link, gửi APK | `remote_relay.rs:14-20`, `remote_share.rs` | `remote-relay-*`, `remote-push-*`, `remote-guest`, `remote-install` | L |

Logic thuần `W/vm/remote_{model,share,guard,phone}.rs` mac không dùng được: đề xuất đưa xuống `core_vm::remote` (đã có guard / push / install / url) + FFI cho phần bảo mật (cidr, đổi vai trò, guest_create), còn lại viết Swift. Mac đã có Kit `QR.swift`.

## M5: Run (và cài APK)

Mac đang có: detect, config, device, start / stop / reload, log, crash, history đọc (`M/FeatureRun/RunModel.swift:90-165`).

| Thiếu (đã xác nhận) | Windows `W/features/run/` | Channel | Cỡ |
|---|---|---|---|
| Sửa / xoá / nhập config, env có mask | `config.rs:305-314`, `import.rs:46` | `run-config-save/delete/import` | M |
| History ghim / xoá | `history.rs:124-131` | `run-history-pin/delete` | S |
| Toolchain + SDK, scripts, libs, env check, i18n scan | `toolchain.rs`, `scripts.rs`, `libs.rs`, `envcheck.rs`, `i18n_scan.rs` | `run-settings/toolchain`, `run-project-sdk-set`, `scripts`, `libs-check/vulns`, `env-check`, `i18n-scan` | L |
| Build release, board, gửi, offer APK | `release.rs:107-281`, `view.rs:192` | `release-build-plan/start/info`, `release-board/send`, `remote-offer-apk` | M |
| Release check + shots | `release_check.rs:115`, `shots*.rs` | `release-check`, `dev-variant`, `dev-open-app` | M |
| Kiểm bản build, so APK | `build_check.rs:75-162`, `apk_compare.rs:57` | `build-pick/check/skip/history/compare`, `apk-pick/compare` | M |
| Problem bar (run / check / terminal) | `features/files/{problems,check}.rs`, `vm/{problem_store.rs:93,run_problems,problem_merge,check_problems}.rs`, `term/problem_scan.rs` | `check-run`, `check-cancel`, `run-event` | L |
| Devices: cài APK vào máy | `features/devices/install.rs:181-265` | `apk-pick`, `apk-analyze`, `dev-bundle-info`, `dev-install` | M |

Logic: `core_vm::run` đã có (history, apk, release_check, lib_versions, i18n_report, crash): thêm FFI, không viết lại. `vm/{run_import,run_build}.rs`: viết Swift. Problem store: đưa phần gộp xuống core-vm (`editor::problems` có parser).

## M6: Disk dọn dẹp

Mac đang có: ổ đĩa, quét, list / treemap, tìm, xoá, reveal (`M/FeatureDisk/DiskModel.swift:68-166`).

| Thiếu (đã xác nhận) | Windows | Channel | Cỡ |
|---|---|---|---|
| Dọn rác | `features/disk/clean.rs:85-175` | `diskclean-categories/scan/delete/cancel`, event `diskclean-progress` | M |
| Trùng lặp | `clean.rs:325-327` | `diskmap-dupes(-cancel)`, event `-progress/-done` | M |
| App + file sót | `more.rs:52-122` | `diskapps-list/leftovers/uninstall/delete` | M |
| Snapshot + lịch | `snap.rs:58-198` | `diskmap-snap-new/list/compare`, `diskmap-schedule-get/set` | M |
| Chuyển ổ | `more.rs:187-313` | `diskmove-pick/plan/run/back/cancel/list/state/volumes` | M |
| RAM, tiến trình | `features/resources/{view.rs:70,procs.rs:65-102}` | `sys-sample`, `diskram-snapshot/kill` | M |
| Sunburst | `features/disk/sunburst.rs`, `vm/sunburst.rs` | không | S |

Logic: `core_vm::disk::{apps,clean,build_clean,snap,search,map}` đã có: thêm FFI. Chưa chắc: mục dọn riêng macOS trong core.

## M7: Organize, dữ liệu agent (mac: chỉ hiện `agentdata-state` trong Settings)

- Organize (L): `features/disk/organize*.rs`; `organize-state/settings/add-source/remove-source/plan/junk/run/undo`, event `organize-changed`. Logic `core_vm::disk::organize`, `vm/disk_organize.rs` viết Swift.
- Dữ liệu agent (M): `features/disk/agentdata*.rs`, `vm/disk_agent.rs:65-71`; `agentdata-scan/clean/strip/move/undo/delete-original/discard/cancel`, event `agentdata-event`.

## M8: So sánh, outline, điều hướng code

| Thiếu (đã xác nhận) | Windows `W/features/` | Channel / core | Cỡ |
|---|---|---|---|
| So hai đoạn chữ | `compare/text.rs`, `vm/text_compare.rs` (max 512 KB, 10.000 dòng) | `text_diff` + FFI | S |
| So hai worktree, lấy file | `compare/worktrees*.rs`, `vm/wt_compare.rs:5-9` | `wt-sweep`, `overlap-files`, `wt-diff/file-diff/take` | M |
| Outline, F12 / Shift+F12 | `files/{outline,goto}.rs` | `core_vm::editor::outline` + FFI, `search` | M |
| Tìm chữ toàn thư mục + TODO | `files/explore*.rs`, `features/quickopen/` | `search` | M |
| Split markdown, JSON / YAML tree, panel HTTP | `files/{split_md,json,yaml,http*}.rs` | `http-send/cancel`; `core_vm::{markdown,json_tree,http_file}` | M |

Mac đã có quick open theo tên file (`M/FeaturePalette/PaletteFiles.swift`). Chưa chắc: mac render markdown trong Files (hiện thấy chỉ `CodeView`).

## M9: Agent tools

Mac đang có: prompts (`prompts-get/set`), queue, plan board, secret guard, clash chip (`M/FeatureAgentTools/`).

| Thiếu (đã xác nhận) | Windows | Channel | Cỡ |
|---|---|---|---|
| Extensions / hooks / MCP, cài, gỡ | `features/extensions/`, `vm/{extensions.rs:4-8,setup_plugins.rs:4-6}` | `ext-status/install/remove/login/mcp`, `hooks-list/toggle/test` | L |
| Session tools, overlap dry run | `features/agent/session.rs:92-321` | `ext-project(-toggle)`, `ext-session-usage`, `overlap-dryrun` | M |
| Nguồn context, memory doctor, quyền | `features/agent/context.rs:79-258` | `ctx-sources`, `memory-doctor`, `perm-read/allow` | M |
| Ghi chú project | `features/agent/notes.rs:70-92` | `notes-read/write` | S |
| Handoff, chip chờ limit, import / export prompt | `features/agent/prefill.rs:172-211` | `handoff-list/preview`, `prompts-import/export` | M |

Logic `core_vm::{extensions,agent_tools::{ctx,perm,perm_rule,overlap,resume}}`: thêm FFI. Mac đã gọi `ext-status` một chỗ (`AppModel+AgentTools.swift:41`).

## Ngoài M1..M9 (nên thêm vào plan)

| Mục | Windows | Mac | Cỡ |
|---|---|---|---|
| Quyền thư mục: toàn quyền, quên, xin quyền | `vm/file_access.rs:4-5`, `settings/access.rs` | không thấy | S |
| Onboarding: bật statusline / hooks | `vm/onboarding.rs:7-10` | không thấy (chưa chắc Swift / host có tự làm) | M |
| Khôi phục backup (mac chỉ xuất) | `vm/restore.rs:6-8` | `DataSection` chỉ export | S |
| Báo lỗi (bug report) | `vm/bug_report.rs:5-6` | không thấy | S |
| Preview Layout / Drawable / Flutter | `features/preview/`, `layout-*`, `drawable-render`, `fwp-*` | không có | L |

Chưa soát kỹ: devtools, terminal (marks, find), rail / Orbit / Inbox, History / Usage, tab Settings còn lại.

## Mac có mà Windows chưa

- Thông báo hệ điều hành có ô trả lời, Dock badge, chuyển app vào Applications (`M/AppShell/`): bản riêng theo OS, win có toast riêng.
- Ngoài mục trên chưa phát hiện tính năng nào chỉ mac có (chưa soát chiều ngược kỹ).
