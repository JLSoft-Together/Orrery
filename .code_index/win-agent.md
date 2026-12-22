# win-agent: Round 10 của `apps/win` (P8 agent, P9 release / device tools, P11 disk tools)

Dialog dạng sheet dùng chung, thanh agent trên pane, release build, công cụ thiết bị, dọn đĩa, kill process. Khung: `win.md`; kênh core + trang công cụ: `win-tools.md`; kit: `win-kit.md`.

## Sheet dùng chung

| Việc | File |
|---|---|
| Model | `ui/kit/sheet.rs`: `trait SheetModel` (`load` -> kênh đầu, `parse` trả `true` = gọi tiếp kênh kế, `rows`, `foot`, `act` -> `Step`, tùy chọn `tabs` / `field` / `qr` / `image` / `events` / `stats` / `hint`), `SheetRow`, `SheetAct`, `Step {Call, Confirm, Fill, FillSession, Open, Event, Note, Progress, Field, Reload, Close, Seq}`, `SheetEvent` |
| View | `SheetView<M>`: chọn nhiều (`toggle`, `toggle_all`, bỏ id cũ khi tải lại), `trigger(act, row, window, cx)`, `set_field`, `set_tab`, `note`; `Confirm` dùng `window.prompt` (test không có window thì bỏ qua) |
| Vẽ | `ui/kit/sheet_render.rs` (nhóm theo `group`, max 400 dòng, Enter = act `enter`, Esc đóng), `ui/kit/qr.rs` (`kit::qr`, nền sáng cả theme tối), `vm/qr.rs` (crate `qrcode` 0.15, `b64_decode`) |
| Mở | `app/root_agent.rs::open_sheet`: `Fill` -> `fill_session` (`PaneInput::insert`, không Enter), `Open` -> URL hoặc `open_file_link`, `Event` -> `sheet_event` |

## Agent bar (P8)

`features/workspace/agent_bar.rs`: chỉ pane agent local chưa kết thúc. Meter context (CTX, `vm/ctx_meter.rs`, cảnh báo 80%, click khi warn / over -> Compact), chip limit (LIM, giờ reset), chip quyền bị từ chối (perm), chip queue có số, 7 nút icon -> `WorkspaceEvent::Agent(AgentTool, sid)` -> `Root::agent_tool`. `AgentTool::parse` cho cờ QA `--agent=<tool>:<sid>`.

| Id spec | File |
|---|---|
| AGT turn review | `features/agent/turn.rs`: `cp-state` -> checkpoint mới nhất -> `cp-diff`; Diff mở file, Hoàn tác `cp-restore` (core hỏi), Commit `git-commit {root, message, scan: true}`, Commit + push thêm `git-push` sau hash; `vm/turn.rs` gợi ý message max 72 |
| CTX / CSD | `features/agent/context.rs`: `CtxSourcesSheet` (`ctx-sources`, doctor), `PermSheet` (`perm-read`, `vm/perm.rs::advise`, rule tự nhập, `perm-allow` max 20, core hỏi) |
| PAD notes | `features/agent/notes.rs` (`notes-read` / `notes-write`, tab xem / sửa, chỉ link file workspace hoặc http(s)) |
| STAT tools | `features/agent/session.rs::SessionToolsSheet` (`ext-project` + `ext-session-usage`, nháp, `ext-project-toggle`) |
| OVL | `features/agent/session.rs::OverlapSheet` (`overlap-files` mỗi checkout, `overlap-dryrun`, nhắn session kia = `FillSession`, max 8) |
| ATCH / CMP / LIM | `features/agent/prefill.rs`: Attach (`pick-files`, dán ảnh clipboard, chèn path), Compact (prompt handoff / `/compact` / dòng resume, chỉ điền), Resume (điền ngay, hẹn giờ `prefs.resume`) |
| LIM hẹn giờ | `vm/resume.rs` (reset + 15s, max 6h, max 100 mục), `root_agent.rs::arm_resume` / `fire_resume` (dán, không Enter) |
| NOT CTX-003 | `root_agent.rs::check_context`: báo 1 lần khi vượt ngưỡng, cửa sổ không focus, lưu `prefs.context_warned` |
| QUE-003 | `features/agent/queue.rs`: `start_edit`, Enter lưu, Esc huỷ |
| PQ-003/004 | `features/agent/picker.rs` + `vm/prompt_io.rs` (`prompts-import` -> trùng tiêu đề chọn Giữ cả hai / Ghi đè / Bỏ qua, `prompts-export`) |
| PAL-010..016 | `features/palette/view.rs` + `vm/palette_rank.rs`: All max 5 dòng / nhóm + "Hiện thêm", tab Files (`walk_files` bỏ thư mục nặng, max 20000, hiện max 50), session xếp theo status |
| PAL-001..016 (P8.4) | `features/palette/{filter,scope,view,render}.rs`: rank / prefix / cycle / file match đi qua `core_vm::search::{palette::match_text,next::parse_next_prefix,cycle_next_scope,fuzzy::fuzzy_filter}` (không còn bản tự viết); list ảo hoá `uniform_list` phẳng (`Line::Header` / `Line::Row`, cùng cao `row_h`), Tab / Shift+Tab đổi scope, mũi tên + scroll `Nearest`; chord `Ctrl+K` (`Orrery && !Terminal`), `Ctrl+Shift+K` trong terminal; test `tests/palette_win.rs` |
| FLT | `features/rail/render.rs`: lọc All / Cần xử lý / Đang chạy / Xong (`rows::filter_status`) |

## W4 G13

| Việc | File |
|---|---|
| Share mode | `vm/share.rs`: `ShareBackend` (`MemoryShare`, `CoreShare(CoreSlot)` -> host-core `services().share_on/set_share`), global `ShareLink` (`install` ở `Root::new`, `is_on`, `shown` = `core_vm::text::mask_text`, `toggle`); `Services.share`; chip `statusbar/view.rs::share_chip`, banner `app/banners.rs::share_banner`, `Root::toggle_share` (toast), lệnh `Command::ShareMode`, mask tiêu đề cửa sổ. Phím `wsShareMode` vẫn NO_OP (keymap_cmd, W1) |
| Review with Codex | pill `ws.head.<g>.review` + mục menu `review` ở header pane (`workspace/head.rs`, `head_menu.rs`) -> `WorkspaceEvent::Review` -> `Root::review` (chỉ local, chỉ khi bấm, không submit prompt) |
| Checkpoint | `agent/turn.rs`: act `take` -> `ccm:cp-take {root, label: "manual"}`, xong tải lại từ checkpoint mới |

Test: `tests/agent_gaps_w4.rs`, unit trong `vm/share.rs`, `agent/turn.rs`, `workspace/head_menu.rs`.

## P9 / P11 / Resources

| Việc | File |
|---|---|
| G14 / G16 release | `features/run/release.rs`: `release-build-plan` -> `release-board`; nút APK / AAB chỉ bật khi preflight green, qua hộp xác nhận -> `release-build-start {root, variant, artifact, app}`; log từ `run-event`; bản build: `release-build-info`, "Gửi sang điện thoại" (apk) xác nhận -> `release-send`. Nút "Build release" ở header trang Run |
| Device tools | `features/devices/tools.rs`: Capture (`dev-screencap` -> PNG tạm, xem, copy, gửi path cho agent; `dev-uidump` max 300 node; quay màn hình), UiTest (`dev-ui-read/set/restore`), Perf (`perf-measure/cold/reset/history`); `qr.rs` ghép adb Wi-Fi (`dev-qr-start`) |
| Ghép điện thoại | `features/settings/pair_qr.rs` (`remote-pair-start` -> QR, `remote-pair-cancel`, `remote-changed`) |
| Disk | `features/disk/clean.rs` (Clean: `diskclean-*`, Dupes: `diskmap-dupes` + sự kiện), `more.rs` (Apps `diskapps-*`, Move `diskmove-*`), `snap.rs` (`snap-list`, `diskmap-snap-compare`, lịch `diskmap-schedule-set`). Nút ở hàng công cụ dưới volume; cờ QA `--disk-map` mở chế độ bản đồ |
| Processes | `features/resources/procs.rs`: `diskram-snapshot` -> `diskram-kill {targets: [{pid, start}]}` (core hỏi xác nhận) |
| Điều phối | `app/root_sheets.rs` (`run_sheet_tool`, `open_disk_tool`, `open_device_tool`); `ToolCmd` thêm 8 lệnh (`release`, `pairPhone`, `diskClean`, `diskDupes`, `diskApps`, `diskMove`, `diskSnap`, `processes`) |

## Invariant

- Không tự gửi: mọi điền vào pane là `insert` không Enter (compact, resume, attach, capture, overlap).
- Release chỉ khi bấm + green + xác nhận; app không đụng keystore. Xoá đĩa / kill / restore / perm / push: core hỏi xác nhận native.
- i18n Round 10 ở `apps/win/i18n/r10`.

## Test

`tests/ui_round10.rs` (turn review + commit chỉ khi bấm, resume dán không Enter, release không build khi preflight đỏ, clean quét đúng nhóm + xoá đúng chọn, kill đúng target, queue sửa tại chỗ, palette max 5 + file). Unit trong từng file sheet + `vm/{resume,ctx_meter,turn,palette_rank,perm,prompt_io,qr}.rs`. Fixture: `vm/fixture_r10.rs`.

WIN-GAPS-1216 palette: `vm/palette_rank.rs::session_bucket` map `Status` -> `BucketInput` -> `core_vm bucket_of` (needs / running / doneUnseen / recent = 0..3; Idle / Stale = recent). Row và header cao `Size::PALETTE_ROW` 52 (uniform_list). Ô tìm có nút xoá `kit.button.palette-clear` (hiện khi query không rỗng, key `palette.clear`).
- R2 G13: `cp-revert-hunk` ở Turn review: cặp before / after, hoặc checkpoint so với đĩa (`HunkView::live`, win-compare.md): nút Hunks -> `turn_hunks.rs::HunkView` (patch Discard, 1 confirm, bỏ hunk sau khi xong). `cp-set`: nút Bật / Tắt ở chân sheet (`on` từ `cp-state`, 1 confirm, reply bool trần). i18n `r10`. Console / Job popover: core không có kênh.
