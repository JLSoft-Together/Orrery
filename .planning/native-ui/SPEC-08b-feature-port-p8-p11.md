# SPEC-08b: Port tính năng P8 đến P11 (Agent tools + palette, Run + Devices, Settings + Telegram + Remote, Disk + Usage + History)

Bản 1, 09/12/2026. Phase: P8 đến P11. Cổng: G8 đến G11. Nguồn: `PLAN-native-ui.md`, `DECISIONS.md` (V1-2, V1-3, V1-4, C2 đến C5, C9 đến C11, C16, C17), `research/R0-digest.md`, `SPEC-00`, `SPEC-02`, `SPEC-04` mục 5, `SPEC-07` mục 4.6 và 6 và 7, `SPEC-09` mục 4, 5, 6, 8; `.planning/ui-inventory/{00,02,03,04}`; code `apps/web/src/features/*`. Khuôn khớp `SPEC-08a` (P4 đến P7): file này chưa tồn tại lúc viết (`ls` 09/12), nên theo khuôn của giao việc; khi `SPEC-08a` có, đối chiếu mục 0.2 (id, cột, ký hiệu kiểm) và sửa bên yếu hơn.

Chỉ port giao diện **next (Mist)** (C2). **Bỏ**: Office 3D, Agent Map / Quỹ đạo, classic. Palette classic có tab `settings` và 6 scope; Mist chỉ 5 scope + prefix `;` (xem mục P8). Phần chưa port chạy trong webview fallback (strangler, SPEC-07). Quy tắc chung: không comment trong code; mọi chuỗi UI đi qua i18n (`en`, `vi`); không dùng dấu chấm giữa làm ngăn cách trong chuỗi UI (GLOSSARY).

## 0. Quy ước dùng chung

### 0.1 Phát hiện cần chủ nhân biết trước khi đọc tiếp

| # | Phát hiện (đã kiểm) | Hệ quả |
|---|---|---|
| F1 | Settings thật có **10 trang**: `general, appearance, workspace, notify, remote, devices, accounts, integrations, data, about` (`apps/web/src/core/lib/uiTypes.ts:13`), 7 tên cũ là alias (`uiTypes.ts:16-23`: `editor`, `telegram`, `github`, `deepseek`, `access`, `disk`, `reminders` đều trỏ vào trang mới). README feature ghi "8 trang", inventory và giao việc ghi "12 trang". Chỉ mục tìm kiếm `settings/components/index.ts:111-240` vẫn gắn mỗi mục với tên trang cũ (`editor`, `telegram`, `github`, `deepseek`, `access`) | Native dựng 10 trang theo `SETTINGS_PAGES`; 12 tên của giao việc được ánh xạ ở bảng SET-xxx; chỉ mục tìm kiếm port nguyên (giữ khoá cũ để `ccm.settings.page` migrate, `index.ts:18-27,30-41`) |
| F2 | Palette Mist có `NEXT_SCOPES` = 5 (`all, sessions, files, commands, projects`, `features/next/lib/palette.ts:7`) và prefix `> @ # : ;` (`palette.ts:10`); scope `prompts` chỉ vào qua `;`, scope `settings` chỉ có ở classic (`CommandPalette.vue:214`). "6 scope" của giao việc = 5 + `prompts` | Native port 6 giá trị scope; tab hiển thị 5; `;` tự nhảy sang `prompts` |
| F3 | `CommandPalette.vue` dài 1 114 dòng, dùng chung classic + Mist (`isNext`, `:225-231`, `:222`) | Native chỉ port nhánh Mist; nhánh classic không dịch |
| F4 | Layout preview (`LayoutPreview.vue`, 988 dòng) và Flutter preview (`FlutterPreviewPanel.vue`, 260 dòng) không cần engine web (ảnh PNG + cây box + danh sách device) | Chốt C3 (R3): port native hết, bỏ webview cho 3 preview; mục P9 chỉ còn phương án B |
| F5 | `agent-tools` còn 4 chỗ dùng `localStorage` trực tiếp (R1C T6): hàng đợi prompt (`ccm.promptQueue.`, `lib/promptQueue.ts:11`), hẹn resume (`ccm.resumeSchedule`, `lib/resumeSchedule.ts:11`), cờ cảnh báo context (`ccm.contextWarned`, `lib/contextWarn.ts:29`), clash đã bỏ qua (`lib/clash.ts:93` `parseIgnored`) | Chuyển sang prefs store Rust (SPEC-02 mục C) trước khi port UI, nếu không native và webview fallback đọc 2 nguồn lệch nhau; test migration phải phủ đủ 4 key (`ccm.promptQueue.`, `ccm.resumeSchedule`, `ccm.contextWarned`, clash đã bỏ qua) |
| F6 | Ngoại lệ core principle liên quan: #1 Compact (Handoff menu), #2 `hand_back` (DeepSeek), #3 và #4 Telegram nhận lệnh, #6 click menu, #7 Remote, #9 Review with Codex (P7) | Mỗi dòng parity có ngoại lệ ghi cột Ghi chú; test "chỉ gõ khi chủ nhân bấm" bắt buộc ở G8, G10 |
| F7 | `Quick setup` (`C/QuickSetup.vue`, inventory 04 mục 6) và `KeepAwakeBadge` nằm ngoài thư mục `settings` ở một số chỗ gắn; vị trí file `QuickSetup.vue` chưa kiểm | Dòng SET-xxx liên quan ghi "chưa kiểm" |

### 0.2 Cột và ký hiệu

Cột bảng parity: `id` | mô tả (mỗi dòng một hành vi user thấy) | nguồn web (`file:line`, đường dẫn rút gọn bên dưới) | logic Rust (module `core-vm` / domain `ui-api`) | widget (SPEC-04 mục 5) | Win | mac | kiểm.

Ký hiệu cột Win / mac: `=` giống nhau, chỉ khác dựng widget; còn lại ghi khác biệt thật.

Ký hiệu cột kiểm: `G:<tên>` golden vector (L1, `core-vm/tests/golden`; module không có test gốc thì test vitest viết trước rồi spy, hoặc case `source: handwritten`, SPEC-09 mục 3.1 bước 8a); `E:<nhóm>-<tên>` = **tên kịch bản E2E** `e2e/<nhóm>/<tên>` (`meta.id` ở `apps/e2e-native/scenarios/<nhóm>/<tên>.e2e.mjs`, nhóm `group <nhóm>`; Y14, SPEC-09 mục 4.3, 4.8; test id phần tử như `palette.input` ghi riêng ở mục 0.3, không đặt ở cột này); `S:<tên>` snapshot (L4, mục 5.3 SPEC-09); `U:` unit L0 / L3 view model; `Q:<id>` dòng QA tay `QA8B-<NHÓM>-nn` trong `qa/<nhóm>.md` (mục 4 của mỗi phase; tiền tố `QA8B-` để không trùng `QA-MON-nn` của SPEC-09 hay `QA8A-` của SPEC-08a, Y11). Mã dạng `agent.turn-review.open` ở cột này là sai loại. Dòng không phải "Bỏ" phải có ít nhất 1 mã máy chấm (`G`, `E`, `S`, `U`); dòng chỉ `Q` ghi lý do.

Rút gọn đường dẫn (tất cả dưới `apps/web/src/features/`):

| Viết tắt | Thư mục |
|---|---|
| `AT/`, `ATL/`, `ATS/` | `agent-tools/components/`, `agent-tools/lib/`, `agent-tools/stores/` |
| `PL/`, `NXL/` | `palette/`, `next/lib/` |
| `PR/`, `CH/`, `SG/`, `DS/` | `prompts/`, `chat/`, `secretGuard/`, `deepseek/` |
| `RN/`, `RNL/` | `run/components/`, `run/lib/` |
| `DV/`, `DVL/` | `devices/components/`, `devices/lib/` |
| `ST/` | `settings/components/` |
| `TG/`, `RM/`, `AC/`, `EX/`, `UP/`, `SH/` | `telegram/components/`, `remote/components/`, `accounts/components/`, `extensions/components/`, `update/components/`, `shortcuts/` |
| `DK/`, `USG/`, `HI/`, `RS/`, `QT/` | `disk/components/`, `usage/components/`, `history/components/`, `resources/components/`, `quota/` |

`core-vm` module: ghi "mới" nghĩa là chưa có trong bảng B1 của SPEC-02, đề xuất thêm ở WP đầu mỗi phase. Module đã có trong B1: `search`, `derive::usage`, `derive::recap`, `derive::header`, `derive::status`, `i18n`, `theme`, `workspace`. Domain `ui-api` theo bảng A2 của SPEC-02.

### 0.3 Test id và vùng đệm webview

- Test id theo `<feature>.<phần-tử>[.<khoá>]` (SPEC-09 mục 4.3): ví dụ `palette.input`, `palette.scope.files`, `palette.row.<id>`, `dialog.perm-advisor.confirm`, `settings.page.notify`, `settings.field.<khoá-pref>`, `run.bar.config`, `devices.row.<serial>`, `disk.row.<path-hash>`.
- Hộp thoại hệ điều hành (xác nhận, chọn thư mục) trong E2E dùng `CCM_E2E_CONFIRM` / `CCM_E2E_PICK` (SPEC-09 mục 4.3).
- Overlay native mở chồng vùng webview (Browser pane; preview và treemap đã native theo C3, C9): theo quy tắc SPEC-07 mục 3 (ẩn webview + ảnh chụp thay thế).

---

# P8. Agent tools + palette (cổng G8)

Phạm vi: `features/agent-tools`, `palette`, `prompts`, `chat`, `secretGuard`, `deepseek`. `AgentChoiceDialog` đã chuyển sang P5 (Y11, X18): bảng P5.3 và dòng AGC-001 của SPEC-08a là chủ, file này chỉ trỏ. Ngoài danh sách giao việc nhưng nằm trong PLAN P8: `diffComments`, `shareMode` (chưa kiểm; đề xuất để SPEC-08a P7 hoặc WP-08.P8.12 nhận, xem câu hỏi mở Q8.4).

Điểm gắn: chip và picker nằm trong pane terminal / rail, nên cần terminal native của P5 (`WorkspaceView`, `TermPane`) có chỗ treo: slot chip trên pane header, slot popover trên ô nhập. Giả định chưa kiểm: P5 để slot trống, P8 lấp (câu hỏi mở Q8.1).

## P8.1 Ma trận parity

Rust chung cho P8 (làm trước, mục P8.2): `core-vm::agent_tools::{turn, queue, plan, clash, overlap, resume, perm, ctx, tools, commit}` (mới); `core-vm::palette` (mới: bucket, scope, prefix); `core-vm::search` (đã có B1: `fold`, `fuzzy_score`, `match_files`); `core-vm::prompts` (mới); `core-vm::chat` (mới: model + markdown); `core-vm::secret` (mới, port `secretGuard.ts` + `derive::status` secretMask); `ui-api` domain `tools` (perm, ctx sources, plan files), `prompts`, `chat`, `git` (checkpoint, P7), `ext` (project MCP, P10), `deepseek`.

### Turn review, turn card, commit footer

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| AGT-001 | Thẻ lượt (TurnCard) hiện dưới lượt agent vừa xong: vùng `region`, trạng thái, nút Xem / Hoàn tác / Bỏ qua | `AT/TurnCard.vue:90,101,103,106,109` | `agent_tools::turn` (`turnPair` `ATL/turnReview.ts:22`) | Banner + Button | = | = | S:turn-card E:agent-turn-card |
| AGT-002 | Bấm Xem mở TurnReview dạng dialog liệt kê file đã sửa trong lượt | `AT/TurnReview.vue:125,134,147` | `agent_tools::turn`; `ui-api::git` checkpoint (P7) | Dialog lg + ListRow + diff view (P7) | = | sheet `.sheet` lớn, đóng bằng Esc | E:agent-turn-review-open |
| AGT-003 | Chọn file trong danh sách: xem diff trước / sau của lượt | `AT/TurnReview.vue:147` | `core-vm::diff` (B1) | diff view P7 | = | = | G:diff E:agent-turn-review-pick |
| AGT-004 | Loading / busy khi tải checkpoint hoặc đang giữ / hoàn tác | `AT/TurnReview.vue:132` | `agent_tools::turn` | Loading | = | = | U:turn busy |
| AGT-005 | Giữ lượt (keep): xoá checkpoint, giữ thay đổi | `AT/TurnReview.vue:160` | `ui-api::git` | Button | = | = | E:agent-turn-review-keep |
| AGT-006 | Hoàn tác từng file (undoFile) về checkpoint trước; xác nhận native | `AT/TurnReview.vue:163` | `ui-api::git` | Dialog sm xác nhận | `CCM_E2E_CONFIRM` | = | E:agent-turn-review-undo Q:AGT-06 |
| AGT-007 | Esc đóng, focus trả về chỗ gọi | `AT/TurnReview.vue:103,120,194` | UI only | Dialog | focus trap gpui-component | `.sheet` tự trả focus | E:agent-turn-review-esc |
| AGT-008 | Host dựng TurnReview theo yêu cầu từ store (mở từ thẻ, từ rail, từ palette) | `AT/TurnReviewHost.vue` (80 dòng), `ATS/turnReviewHost.ts` (anchor chưa kiểm) | `agent_tools::turn` | Dialog | = | = | E:agent-turn-review-host |
| AGT-009 | Store sửa theo lượt: gom `tool.span` Edit / Write / MultiEdit của lượt, nhận biết lượt kết thúc | `ATS/turnEdits.ts`, `ATL/turnEdits.ts` (test `turnEdits.test.ts`) | `agent_tools::turn`, `derive::status` | none | = | = | G:turnEdits |
| AGT-010 | Commit footer dưới TurnCard: ô message đề xuất, sửa tay thì `touched` không bị ghi đè | `AT/TurnCommitFooter.vue:41` | `agent_tools::commit` (`suggestCommitMessage` `ATL/commitSuggest.ts:14`, max 72 ký tự `:1`) | Input | = | = | G:commitSuggest E:agent-commit-footer-edit |
| AGT-011 | Nút Commit và Commit + Push; chỉ chạy khi chủ nhân bấm | `AT/TurnCommitFooter.vue:56,59` | `ui-api::git` | Button (primary, secondary) | = | = | E:agent-commit-footer-submit; ngoại lệ git: không tự commit |
| AGT-012 | Footer ẩn khi không có thay đổi hoặc không phải repo | `AT/TurnCommitFooter.vue:49` (status) | `agent_tools::commit` | Banner | = | = | U:footer visible |
| AGT-013 | Chỉ báo file đang bị agent khác sửa (who is editing) | `ATL/whoIsEditing.ts`, `ATS/agentTouches.ts` | `agent_tools::clash` | Chip | = | = | G:whoIsEditing |

### Clash, overlap, limit resume

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| CLSH-001 | ClashChip: chip hiện khi 2 session sửa cùng file; bấm mở popover | `AT/ClashChip.vue:86,99` | `agent_tools::clash` (`clashList` `ATL/clash.ts:28`) | Chip + Popover | = | = | G:clash E:agent-clash-open |
| CLSH-002 | Popover liệt kê tối đa 3 file rồi "và N khác" | `ATL/clash.ts:5,76` (`TIP_FILES`, `summarize`) | `agent_tools::clash` | ListRow | = | = | G:clash |
| CLSH-003 | Bỏ qua file (ignore), lưu max 200 mục, dọn mục của session đã đóng | `AT/ClashChip.vue:131`, `ATL/clash.ts:4,80,89` | `agent_tools::clash` + prefs (F5) | Button | = | = | G:clash U:ignore persist |
| CLSH-004 | Tạo worktree riêng cho 1 session để tránh clash | `AT/ClashChip.vue:143` | `ui-api::git` wt (P7) | Button | = | = | E:agent-clash-worktree |
| CLSH-005 | Toast khi clash mới xuất hiện (chỉ clash chưa bỏ qua) | `ATL/clash.ts:57` (`newClashes`) | `agent_tools::clash` | Toast | thông báo OS theo SPEC-05 | thông báo OS theo SPEC-06 | G:clash |
| OVL-001 | OverlapChip: chip khi 2 checkout (worktree) cùng sửa file | `AT/OverlapChip.vue:97,108`, `ATL/overlap.ts:22` | `agent_tools::overlap` | Chip + Popover | = | = | G:overlap E:agent-overlap-open |
| OVL-002 | Thử merge nhánh bị overlap | `AT/OverlapChip.vue:132` | `ui-api::git` (P7) | Button | = | = | E:agent-overlap-merge |
| OVL-003 | Gửi lời nhắn cho session kia (tell): điền vào ô nhập, không submit | `AT/OverlapChip.vue:143` | `ui-api::tools` + `workspace` prefill | Button | = | = | E:agent-overlap-tell; không submit |
| LIM-001 | LimitResumeChip trên pane khi gặp limit: bấm mở popover hẹn resume | `AT/LimitResumeChip.vue:116,129` | `agent_tools::resume` | Chip + Popover | = | = | E:agent-resume-open |
| LIM-002 | Nhãn giờ reset theo locale; trễ `RESET_GRACE_MS` 15 s sau reset | `ATL/resumeSchedule.ts:15,78` | `agent_tools::resume` (`resetAtOf` `:22`, `resetLabel` `:78`) | Popover | = | = | G:resumeSchedule |
| LIM-003 | Nút "Tiếp tục ngay" (continueNow) | `AT/LimitResumeChip.vue:146` | `agent_tools::resume` | Button | = | = | E:agent-resume-now; ngoại lệ gõ phím: chỉ khi bấm |
| LIM-004 | Xác nhận hẹn: sửa văn bản resume (max 2 000 ký tự, 1 dòng) | `AT/LimitResumeChip.vue:182`, `ATL/resumeSchedule.ts:13,50` | `agent_tools::resume` | Textarea + Button | = | = | G:resumeSchedule |
| LIM-005 | Huỷ hẹn | `AT/LimitResumeChip.vue:175` | `agent_tools::resume` | Button | = | = | E:agent-resume-cancel |
| LIM-006 | Hẹn đã quá 6 giờ thì bỏ (`STALE_MS`); hẹn xa quá `MAX_DELAY_MS` thì cắt; nhiều hẹn đến hạn cùng lúc thì `fillOrder` | `ATL/resumeSchedule.ts:17,19,37,42,46` | `agent_tools::resume` | none | timer tokio | `DispatchSourceTimer` | G:resumeSchedule |
| LIM-007 | Tab trong popover bị giữ trong popover (focus trap nhẹ) | `AT/LimitResumeChip.vue:134` | UI only | Popover | = | = | E:agent-resume-tab |

### Prompt picker, queue, attachments, notes

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| PQ-001 | PromptPicker mở dạng dialog có ô tìm (combobox) | `AT/PromptPicker.vue:209,222` | `core-vm::prompts` + `search` | Dialog md + SearchInput + ListRow | = | = | S:prompt-picker E:agent-prompt-picker-open |
| PQ-002 | Phím: Lên / Xuống đổi dòng (vòng), Enter chèn, Esc đóng | `AT/PromptPicker.vue:177,188,193,205` | UI only | Command surface | = | = | E:agent-prompt-picker-keys |
| PQ-003 | Nút Nhập, Xuất, Tạo mới | `AT/PromptPicker.vue:230,233,237` | `prompts` (`parseImport` `PR/lib/promptModel.ts:92`, `exportText` `:82`) | Button | dialog chọn file `HostUi::pick` | `NSOpenPanel` | G:promptModel E:agent-prompt-picker-import |
| PQ-004 | Nhập trùng: chọn "cả hai" / ghi đè / bỏ qua | `AT/PromptPicker.vue:245,248` | `prompts` (`parseImport`) | Dialog sm | = | = | G:promptModel |
| PQ-005 | Chèn prompt vào ô nhập của pane agent, **không bao giờ submit**; chặn khi pane đang có prefill / compact | `PR/lib/insertPrompt.ts:15` (`planInsert`) | `prompts::plan_insert`; `workspace.update(prefill)` | none | = | = | G:insertPrompt E:agent-prompt-insert; không submit |
| PQ-006 | Biến `{branch}` `{project}` `{cwd}` thay lúc chèn; thiếu giá trị giữ nguyên chữ và báo nhẹ | `PR/lib/promptVars.ts:9` | `prompts::expand_vars` | Toast | = | = | G:promptVars |
| PQ-007 | Prompt có chuỗi giống secret hiện nhãn "Chỉ desktop" | `PR/lib/promptModel.ts:56` (`looksSecret`) | `core-vm::secret` | Badge | = | = | G:secretMask |
| PQ-008 | Lọc prompt theo phạm vi dự án (`scope`) | `PR/lib/promptModel.ts:74` (`scopeMatches`) | `prompts` | none | = | = | G:promptModel |
| QUE-001 | Nút queue trên ô nhập: bấm mở popover danh sách hàng đợi | `AT/PromptQueueButton.vue:87,98` | `agent_tools::queue` | Button + Popover | = | = | S:prompt-queue E:agent-queue-open |
| QUE-002 | Thêm vào hàng đợi (max 50 mục, mỗi mục max 20 000 ký tự) | `ATL/promptQueue.ts:12,13,19` | `agent_tools::queue` | Textarea | = | = | G:promptQueue |
| QUE-003 | Sửa mục tại chỗ | `AT/PromptQueueButton.vue:150,169` | `agent_tools::queue` (`editItem` `ATL/promptQueue.ts:25`) | Input | = | = | G:promptQueue |
| QUE-004 | Đổi thứ tự lên / xuống | `AT/PromptQueueButton.vue:155,165` | `agent_tools::queue` (`moveItem` `:36`) | Button icon | = | = | G:promptQueue |
| QUE-005 | Xoá mục | `AT/PromptQueueButton.vue:172` | `agent_tools::queue` | Button icon | = | = | G:promptQueue |
| QUE-006 | Tạm dừng / tiếp tục hàng đợi | `AT/PromptQueueButton.vue:111` | `agent_tools::queue` (`setPaused` `:46`) | Switch | = | = | G:promptQueue |
| QUE-007 | Điền mục kế vào ô nhập ngay (fillNow) | `AT/PromptQueueButton.vue:123` | `agent_tools::queue` (`takeNext` `:50`) | Button | = | = | E:agent-queue-fill |
| QUE-008 | Tự điền mục kế khi lượt agent vừa kết thúc (`turnEnded` `:56`, `shouldAutoFill` `:60`); CHỈ điền vào ô nhập, KHÔNG Enter (đã kiểm: `apps/web/src/features/workspace/composables/term/useTermQueue.ts:22` comment "never Enter", `:29` `h.term.paste(item.text)`); không phải ngoại lệ core principle (Q8.2 đã đóng) | `ATL/promptQueue.ts:56,60`, `features/workspace/composables/term/useTermQueue.ts:22,29` | `agent_tools::queue` | none | = | = | G:promptQueue; E:agent-queue kiểm 0 byte Enter |
| QUE-009 | Hàng đợi lưu theo pane, sống qua restart; chuyển sang prefs Rust (F5) | `ATL/promptQueue.ts:11,64,80` | `agent_tools::queue` + prefs | none | = | = | U:queue persist |
| ATCH-001 | AttachmentsPanel: thêm file từ hộp chọn | `AT/AttachmentsPanel.vue:115` | `ATL/promptAttachments.ts` (chưa kiểm hàm) | Button | `HostUi::pick` | `NSOpenPanel` | E:agent-attach-add |
| ATCH-002 | Dán ảnh từ clipboard | `AT/AttachmentsPanel.vue:118` | `ui-api` clipboard (domain cửa sổ / OS, A2 dòng 2) | Button | clipboard Win `CF_DIB` | `NSPasteboard` | E:agent-attach-paste |
| ATCH-003 | Danh sách đính kèm (`role=list`) có xem trước, xoá từng cái | `AT/AttachmentsPanel.vue:125,171`, `AT/AttachmentLook.vue` | `ATS/attachments.ts` | ListRow + ImageCompare thumbnail | = | = | S:attachments |
| ATCH-004 | Xoá hết đã gửi (clearSent) | `AT/AttachmentsPanel.vue:181` | store | Button | = | = | E:agent-attach-clear |
| ATCH-005 | Chèn đường dẫn đính kèm vào ô nhập, không submit | `AT/AttachmentsPanel.vue:206` | store | Button | = | = | E:agent-attach-insert; không submit |
| NOT-001 | NotesPanel: dialog ghi chú theo dự án, Esc đóng | `AT/NotesPanel.vue:144,149` | `ATL/noteLinks.ts` | Dialog | = | = | S:notes |
| NOT-002 | Chuyển chế độ soạn / xem | `AT/NotesPanel.vue:164,173` | UI only | Segmented | = | = | E:agent-notes-mode |
| NOT-003 | Sửa nội dung, tự lưu | `AT/NotesPanel.vue:186` | `ui-api` files (P6) | Textarea (hoặc editor P6) | = | = | E:agent-notes-edit |
| NOT-004 | Bấm liên kết trong ghi chú: mở file / pane / URL đúng, chặn scheme lạ | `AT/NotesPanel.vue:188`, `ATL/noteLinks.ts` | `core-vm::chat` markdown (`safeHref`) | Markdown view | = | = | G:noteLinks |

### Context meter, context sources, perm advisor, plan board

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| CTX-001 | ContextMeter (vòng / thanh % context) có `role=meter`, màu theo ngưỡng | `AT/ContextMeter.vue:23` | `agent_tools::ctx` | Chart nhỏ (gauge) | = | = | S:context-meter |
| CTX-002 | Bấm meter khi quá ngưỡng mở menu Compact | `AT/ContextMeter.vue:36` | `agent_tools::ctx` | Button | = | = | E:agent-ctx-compact |
| CTX-003 | Cảnh báo một lần khi qua ngưỡng, nhớ cờ đã cảnh báo qua restart | `ATL/contextWarn.ts:5,14,29,32,46,54` | `agent_tools::ctx` + prefs (F5) | Toast | = | = | G:contextWarn |
| CTX-004 | Không hiện số token khi không có dữ liệu thật (Hard rule) | `ATL/ctxSources.ts:40` (`measured`) | `agent_tools::ctx` | none | = | = | G:ctxSources |
| CSD-001 | ContextSourcesDialog: dialog liệt kê file nạp vào context theo nhóm | `AT/ContextSourcesDialog.vue:102`, `ATL/ctxSources.ts:10,24` | `agent_tools::ctx`; `ui-api::tools` `ctxSources` | Dialog md + ListRow | = | = | S:ctx-sources E:dialog-ctx-sources |
| CSD-002 | Tổng dung lượng file nạp lúc khởi động (`load==='start'`), format KB | `ATL/ctxSources.ts:31,34` | `agent_tools::ctx` | Badge | = | = | G:ctxSources |
| CSD-003 | Đường dẫn rút gọn theo cwd và home | `ATL/ctxSources.ts:46` | `agent_tools::ctx` | none | đường dẫn dạng `C:\Users\...` | `~` thay home | G:ctxSources |
| CSD-004 | Chạy Doctor (memory doctor) | `AT/ContextSourcesDialog.vue:112`, `RNL/memoryDoctor.ts` | `ui-api::tools` | Button | = | = | E:dialog-ctx-sources-doctor |
| CSD-005 | Tải lại; trạng thái rỗng / lỗi / loading (3 `role=status`) | `AT/ContextSourcesDialog.vue:115,128-133` | UI only | Empty, Loading, Error | = | = | E:dialog-ctx-sources-states |
| PAD-001 | PermAdvisorDialog: gợi ý rule cho những lần bị từ chối quyền | `AT/PermAdvisorDialog.vue:101`, `ATL/permAdvisor.ts:49` (`adviseRules`) | `agent_tools::perm`; `ui-api::tools` `permRead` (`:12`) | Dialog md + Checkbox | = | = | S:perm-advisor E:dialog-perm-advisor |
| PAD-002 | Tick từng rule; rule rủi ro hoặc đã có sẵn không tick được | `AT/PermAdvisorDialog.vue:140`, `ATL/permAdvisor.ts:66` (`tickable`) | `agent_tools::perm` | Checkbox | = | = | G:permAdvisor |
| PAD-003 | Sửa rule tay; báo `invalid` / `risky` | `ATL/permAdvisor.ts:69` (`editedRule`) | `agent_tools::perm` | Input | = | = | G:permAdvisor |
| PAD-004 | Ghi rule vào file settings của dự án (`permAllow` `:14`) chỉ sau khi chủ nhân bấm | `ATL/permAdvisor.ts:14` | `ui-api::tools` | Button | = | = | E:dialog-perm-advisor-apply; chưa kiểm xác nhận native |
| PAD-005 | Danh sách tool bị từ chối lấy từ session (`deniedTools` `:82`) | `ATL/permAdvisor.ts:82` | `agent_tools::perm` | none | = | = | G:permAdvisor |
| PAD-006 | Trạng thái rỗng / lỗi / đang ghi | `AT/PermAdvisorDialog.vue:111,120,121,155,201` | UI only | Empty, Error | = | = | E:dialog-perm-advisor-states |
| PLN-001 | PlanBoard: dialog gom file `PLAN-*`, `PROGRESS-*`, `SPEC-*`, `TODO-*` của dự án (max 80 file) | `AT/PlanBoard.vue:156`, `ATL/planBoard.ts:19,20` | `agent_tools::plan` | Dialog lg + Accordion | = | = | S:plan-board E:dialog-plan-board |
| PLN-002 | Gập / mở từng file | `AT/PlanBoard.vue:192` | UI only | Accordion | = | = | E:agent-plan-fold |
| PLN-003 | Tick checkbox đổi `[ ]` / `[x]` trong file thật, báo busy theo `file:line` | `AT/PlanBoard.vue:211,219,221`, `ATL/planBoard.ts:61` (`toggleItem`) | `agent_tools::plan` + `ui-api` files write | Checkbox | = | = | G:planBoard E:agent-plan-toggle |
| PLN-004 | Đếm done / total, sắp file theo mtime mới nhất | `ATL/planBoard.ts:76,80` | `agent_tools::plan` | Badge | = | = | G:planBoard |
| PLN-005 | Esc đóng; tải lại; lỗi đọc file | `AT/PlanBoard.vue:151,172,175,181` | UI only | Error | = | = | E:dialog-plan-board-states |

### Handoff, compact, session tools, filter

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| HND-001 | HandoffMenu: menu 3 mục (chụp màn hình, console, chọn phần tử) gửi cho agent | `AT/HandoffMenu.vue:64,65,72,82` | `agent_tools::tools` (`formatConsoleBlock` `ATL/agentHandoff.ts:101`, `formatElementBlock` `:112`) | Menu | = | = | G:agentHandoff E:agent-handoff-menu |
| HND-002 | Phím trong menu (Lên / Xuống / Enter / Esc) | `AT/HandoffMenu.vue:64` | UI only | Menu | = | = | E:agent-handoff-keys |
| HND-003 | Chọn phần tử trên trang Browser: chuỗi JS picker dùng chung 2 nền tảng | `ATL/agentHandoff.ts:186,314` (`pickerScript`), SPEC-07 mục 7.1 | file `apps/web-host/picker.js` | none | WebView2 `ExecuteScript` | `WKWebView.evaluateJavaScript` | G:agentHandoff E:browser-pick |
| HND-004 | Làm sạch văn bản gửi agent, console giữ 50 dòng, cắt dài | `ATL/agentHandoff.ts:40,49,52,72` | `agent_tools::tools` | none | = | = | G:agentHandoff |
| CMP-001 | Compact: menu mục theo `compactState` (idle, đang handoff, đang compact, xong) | `ATL/compactHandoff.ts:33,51` | `agent_tools::tools` | Menu | = | = | G:compactHandoff E:agent-compact-menu |
| CMP-002 | Flow Compact: gửi 1 prompt handoff vào pane idle chủ nhân chọn, rồi `/compact`, rồi dòng resume; mỗi bước timeout 10 phút | `ATL/compactHandoff.ts:19,41` | `agent_tools::tools` + `workspace` prefill | none | = | = | G:compactHandoff; ngoại lệ #1: chỉ khi chủ nhân chọn pane, công tắc mặc định bật |
| CMP-003 | Tên file handoff theo cwd + giờ | `ATL/compactHandoff.ts:27` | `agent_tools::tools` | none | = | = | G:compactHandoff |
| STAT-001 | SessionToolsSheet: sheet MCP + plugin của dự án, focus trap, đóng | `AT/SessionToolsSheet.vue:248,253,263` | `agent_tools::tools`; `ui-api::ext` project (P10) | Sheet | = | `.sheet` | S:session-tools E:dialog-session-tools |
| STAT-002 | Bật / tắt từng MCP, plugin dạng nháp, áp dụng một lần | `ATL/sessionTools.ts:39,51` (`draftKey`, `pendingChanges`) | `agent_tools::tools` | Switch | = | = | G:sessionTools |
| STAT-003 | Bật / tắt cả nhóm | `AT/SessionToolsSheet.vue:294`, `ATL/sessionTools.ts:73,79` | `agent_tools::tools` | Checkbox | = | = | G:sessionTools |
| STAT-004 | "Tắt cái không dùng" dựa trên số lần gọi 30 ngày (`isUnused` `:107`) | `AT/SessionToolsSheet.vue:291`, `ATL/sessionTools.ts:107,109` | `agent_tools::tools` | Button | = | = | G:sessionTools |
| STAT-005 | Ô lọc chỉ hiện khi > 8 dòng (`FILTER_MIN_ROWS`) | `ATL/sessionTools.ts:3,15,20` | `agent_tools::tools` | SearchInput | = | = | G:sessionTools |
| STAT-006 | Khởi động lại session với `--resume` để áp thay đổi | `ATL/sessionTools.ts:28` (`canRestartWithResume`) | `agent_tools::tools` | Button | = | = | G:sessionTools |
| STAT-007 | Lỗi theo mã (`sessionTools.error.*`), nút thử lại; cache theo dự án, nháp khôi phục | `AT/SessionToolsSheet.vue:277,282`, `ATL/sessionTools.ts:26,90,91` | UI only | Error | = | = | E:dialog-session-tools-states |
| STAT-008 | Điểm vào chỉ hiện khi có API, có cwd, là Claude, chưa kết thúc | `ATL/sessionTools.ts:32` | `agent_tools::tools` | none | = | = | G:sessionTools |
| FLT-001 | SessionFilterBar: nhóm radio lọc session (`radiogroup`, mũi tên đổi) | `AT/SessionFilterBar.vue:57,62,69` | `agent_tools::tools` | Segmented | = | = | S:session-filter E:rail-filter-segment |

### Palette Ctrl+K

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| PAL-001 | Mở palette bằng Ctrl+K (Windows) / Cmd+K (mac); trong terminal chỉ chord riêng (`isTermPaletteChord`) | `PL/lib/paletteKey.ts:7`, `SH/paletteChord.ts:9` | `core-vm::shortcuts` (mới, WP-08.P10) | Command surface | `Ctrl+K` không nuốt trong terminal | `Cmd+K` luôn mở | G:paletteKey E:palette-open |
| PAL-002 | Chord palette đổi được ở Shortcuts (`overridePalette`) | `SH/bindings.ts:221` | `core-vm::shortcuts` | KeyCapture | = | = | G:bindings |
| PAL-003 | Dialog `role=dialog`, ô tìm `role=combobox`, nút xoá query | `PL/components/CommandPalette.vue:942,954,973` | `core-vm::palette` | Command surface + SearchInput | = | = | S:palette E:palette-input |
| PAL-004 | Phím: Xuống / Lên đổi dòng, Enter chạy, Esc đóng (Tab chỉ ở classic, Mist bỏ) | `CommandPalette.vue:863-877` | `core-vm::palette` | Command surface | = | = | E:palette-keys |
| PAL-005 | 5 tab scope: `all, sessions, files, commands, projects`, mỗi tab có số đếm | `NXL/palette.ts:7`, `CommandPalette.vue:980-995,743` | `palette::scope` | Segmented + Badge | = | = | G:palette E:palette-scope-* |
| PAL-006 | Trái / Phải đổi scope (vòng) khi focus ở tablist | `CommandPalette.vue:846,980`; `NXL/palette.ts:95` (`cycleNextScope`) | `palette::scope` | Segmented | = | = | G:palette |
| PAL-007 | Prefix `>` commands, `@` sessions, `#` files, `:` projects, `;` prompts; gõ prefix là nhảy scope; bảng gợi ý prefix dưới danh sách | `NXL/palette.ts:10,17`, `CommandPalette.vue:1106` | `palette::parse_prefix` | Kbd hint | = | = | G:palette E:palette-prefix |
| PAL-008 | Scope `prompts` qua `;`: danh sách prompt đã lưu, Enter chèn (không submit) | `PR/lib/palettePrompts.ts:16,22`, `CommandPalette.vue:229,457` | `core-vm::prompts` | ListRow | = | = | G:palettePrompts E:palette-prompts |
| PAL-009 | Gập dấu tiếng Việt: `fold` = lowercase + NFD + bỏ dấu + `đ` -> `d`; gõ "dang" khớp "Đăng" | `PL/lib/paletteSearch.ts:20` | `core-vm::search::fold` (B2 SPEC-02) | none | = | gõ Telex ra NFD vẫn khớp | G:paletteSearch (thêm case NFD) |
| PAL-010 | Khớp văn bản + xếp hạng fuzzy, mỗi nhóm max 5 dòng, "hiện thêm N" | `PL/lib/paletteSearch.ts:8,48,68`, `CommandPalette.vue:1005,1009` | `search::fuzzy_filter`, `palette::cap` | ListRow | = | = | G:paletteSearch |
| PAL-011 | File trong dự án: bắt đầu từ 2 ký tự, scope `files` từ 0; tối đa 50; có dòng "bị cắt" khi quá | `PL/lib/paletteSearch.ts:9,89`, `CommandPalette.vue:674,718,1089` | `search::match_files` | ListRow + Tree ảo hoá | = | = | G:paletteSearch E:palette-files |
| PAL-012 | Sessions nhóm theo bucket `needs, running, doneUnseen, recent`, hàng cao 52 | `NXL/palette.ts:9,13,28` | `palette::bucket` | ListRow | = | = | G:palette |
| PAL-013 | Projects: tên repo, mở / chuyển dự án | `NXL/palette.ts` (`repoName`, `groupOfSession`) | `palette` | ListRow | = | = | G:palette |
| PAL-014 | Commands: danh sách lệnh app (ví dụ chẩn đoán `c:diag` `:667`, prompts `:457`, mở bản web của màn này SPEC-07 mục 6.1) | `CommandPalette.vue:667,457` | `palette::commands` | ListRow | menu lệnh Win | trùng mục menu bar (C10) | E:palette-commands |
| PAL-015 | Trạng thái không kết quả; đóng khi mất focus; trả focus về pane | `CommandPalette.vue` (phần template sau `:999`, chưa kiểm dòng) | UI only | Empty | = | = | E:palette-empty |
| PAL-016 | Gợi ý phím tắt hiện cạnh dòng lệnh (KeyHint) và mục `scope: Tab` ở classic bỏ | `CommandPalette.vue:932` | `core-vm::shortcuts` | Kbd | `Ctrl` | `Cmd` glyph | S:palette |

### Prompts (settings + editor), chat, secret guard, DeepSeek

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| PMT-001 | Settings > Prompts: danh sách + trạng thái rỗng (EmptyState) + nút Tạo | `PR/components/PromptsSettings.vue:125,139,141` | `ui-api::prompts` (`ccm:prompts-get`, `prompts-set {op}`, event `prompts-changed`) | ListRow + Empty | = | = | S:prompts-settings E:settings-prompts |
| PMT-002 | Nhập từ file / Xuất toàn bộ | `PromptsSettings.vue:118,121`, `PR/lib/promptModel.ts:3,82,92` | `core-vm::prompts` | Button | `HostUi` dialog | `NSSavePanel` | G:promptModel |
| PMT-003 | Editor prompt: tiêu đề (max 80), nội dung (max 4 000), phạm vi (max 4 096), tối đa 200 prompt | `PR/lib/promptModel.ts:5-8,48`; `PR/components/PromptEditor.vue:56,63,65` | `prompts::fits_draft` | Input + Textarea | = | = | G:promptModel E:prompts-editor |
| PMT-004 | Báo lỗi theo mã (`invalid-title`, `invalid-body`...) | `PR/lib/promptModel.ts:27,29`, `PromptEditor.vue:63` | `prompts` | Error | = | = | G:promptModel |
| PMT-005 | Chặn ký tự điều khiển, chuẩn hoá CRLF | `PR/lib/promptModel.ts:42-46` | `prompts` | none | = | = | G:promptModel |
| PMT-006 | Tự đặt tiêu đề từ nội dung; lưu từ ô nhập hiện tại (`usePromptSave`) | `PR/lib/promptModel.ts:58`, `PR/composables/` (anchor chưa kiểm) | `prompts::auto_title` | Button | = | = | G:promptModel |
| PMT-007 | Migrate prompt cũ từ `localStorage` `ccm.prompts` sang file `prompts.json` một lần | `PR/lib/legacyPrompts.ts:3,4,6,28,37` | `prompts` + prefs migrate (SPEC-10) | none | = | = | G:legacyPrompts |
| PMT-008 | Phone và desktop dùng chung file; mục giống secret không đẩy sang phone | README `prompts`, `core-desk/src/prompts.rs` | `core-desk` giữ nguyên | none | = | = | U:prompts mask |
| CHT-001 | ChatDialog: dialog xem hội thoại session (log) | `CH/ChatDialog.vue:40,53` | `core-vm::chat`; `ui-api::chat` (`chat_ipc`, 1 kênh) | Dialog xl | = | `.sheet` | S:chat E:dialog-chat |
| CHT-002 | ChatView: cửa sổ 60 mục, bước tải thêm 30, poll 1,5 s | `CH/model.ts:6,7,8` | `chat::window` (`applyPage` `:129`, `applyItems` `:141`) | Tree ảo hoá | = | = | G:chat E:chat-view |
| CHT-003 | Cuộn lên gần đỉnh (120 px) thì tải mục cũ, giữ nguyên vị trí cuộn (`anchorTop`) | `CH/model.ts:9,198,203` | `chat::top_action` | Scroll | = | = | G:chat |
| CHT-004 | Cuộn gần đáy (48 px) thì bám đáy; nút "Về mới nhất" khi không ở đáy; nút "Về live" | `CH/model.ts:10,207`, `CH/ChatView.vue:183,299` | `chat::near_bottom` | Button | = | = | G:chat E:chat-to-latest |
| CHT-005 | Mục có thể gập / mở (tool call) | `CH/ChatView.vue:237` | UI only | Accordion | = | = | E:chat-fold |
| CHT-006 | Tóm tắt tool theo loại (`toolParts`), tổng add / del file (`fileTotals`) | `CH/model.ts:168,175` | `chat::tool_parts` | Chip | = | = | G:chat |
| CHT-007 | Lỗi tải, nút thử lại (retry) | `CH/ChatView.vue:200,202` | UI only | Error | = | = | E:chat-retry |
| CHT-008 | Generation đổi (session mới) thì bỏ batch cũ (`stale`) | `CH/model.ts:141` | `chat::apply_items` | none | = | = | G:chat |
| CHT-009 | Markdown: parse inline + block, chặn href nguy hiểm (`safeHref`) | `CH/markdown.ts:26,47,127`, `CH/ChatMarkdown.vue` (218 dòng) | `chat::markdown` | Markdown view | = | = | G:markdown S:chat-md |
| CHT-010 | Menu Xuất: Sao chép / Lưu file / Gửi Telegram (chỉ khi bot sẵn sàng) | `CH/ChatExportMenu.vue:98,99,102,105` | `chat::export` (`paneChatTarget` `CH/export.ts:29`) | Menu | `HostUi` save | `NSSavePanel` | G:chatExport E:chat-export |
| CHT-011 | Chip commit trên log: mở session liên quan, % khớp; lô 60, chờ 250 ms | `CH/CommitChips.vue:38`, `CH/commitSessions.ts:10,11,43` | `chat::commit_sessions` | Chip | = | = | G:commitSessions |
| CHT-012 | Câu trả lời cuối của agent làm gợi ý commit message | `CH/lastReply.ts` (anchor chưa kiểm) | `agent_tools::commit` | none | = | = | G:lastReply |
| SEC-001 | SecretGuard: alertdialog chặn khi staging có secret; nhóm theo file, theo loại (github, aws, openai, slack, cloudflare, private-key, env, assignment) | `SG/SecretGuardDialog.vue:43`, `SG/secretGuard.ts:3,20` | `core-vm::secret` | Dialog sm (alert) | = | = | S:secret-guard E:dialog-secret-guard |
| SEC-002 | Bỏ stage từng file ngay trong dialog | `SecretGuardDialog.vue:76`, `secretGuard.ts:30,34` | `secret::without_path` | Button | = | = | G:secretGuard |
| SEC-003 | Hủy (Esc) và "Vẫn tiếp tục" (proceed) là 2 hành động rõ; focus mặc định ở Hủy | `SecretGuardDialog.vue:61,100,101,51` | UI only | Button (danger) | = | = | E:dialog-secret-guard-proceed |
| SEC-004 | Thông báo quét chỉ hiện nếu quét > 300 ms (`laterNotice`) | `secretGuard.ts:5,38` | `secret` | Toast | = | = | G:secretGuard |
| DPS-001 | Settings > DeepSeek (gated bởi `ccm:deepseek-enabled`): trạng thái CLI | `DS/SettingsDeepSeek.vue:157,185,208` | `ui-api::deepseek` (9 kênh) | Banner + Button | = | = | S:deepseek E:settings-deepseek |
| DPS-002 | Chuỗi các bước cài / đăng nhập / đồng bộ, chặn bước sau khi bước trước chưa xong | `DS/gate.ts:6,17,33` | `core-vm` (mới `deepseek`) | Stepper wizard | = | = | G:deepseekGate |
| DPS-003 | Cài, cập nhật, kiểm bản mới, huỷ, thanh tiến độ | `SettingsDeepSeek.vue:242,246,256,259,265` | `ui-api::deepseek` | Button + progress | = | = | E:settings-deepseek-install |
| DPS-004 | Cache trạng thái 60 s | `DS/store.ts:10` | `deepseek` | none | = | = | U:status ttl |
| DPS-005 | `hand_back` từ pane DeepSeek submit 1 prompt cố định vào pane Claude / Codex đã mở nó | `features/workspace/stores/handBack.test.ts` (logic ở workspace, chưa kiểm dòng) | `core-vm::workspace` | none | = | = | E:deepseek-hand-back; ngoại lệ #2 |
| ACH-001 | AgentChoiceDialog: chọn pane agent khi lệnh có nhiều đích (rộng max 360) | `features/workspace/components/view/AgentChoiceDialog.vue:44-60` | `core-vm::workspace` | Dialog sm + ListRow | = | = | Đã chuyển P5: nghiệm thu bằng AGC-001 và bảng P5.3 của SPEC-08a (`E:workspace-agent-choice` ở G5), không kiểm ở G8 |

## P8.2 Thứ tự làm

1. **Rust chung** (cả 2 nền tảng chờ): chuyển `localStorage` của queue, resume, context-warn, clash-ignore sang prefs Rust (F5); `core-vm` các module mới + golden export từ vitest (`promptQueue`, `resumeSchedule`, `clash`, `overlap`, `planBoard`, `permAdvisor`, `ctxSources`, `contextWarn`, `commitSuggest`, `sessionTools`, `compactHandoff`, `agentHandoff`, `turnEdits`, `promptModel`, `promptVars`, `legacyPrompts`, `paletteSearch`, `palette`, `chat`, `markdown`, `commitSessions`, `secretGuard`, `deepseek gate`); type hoá kênh P8 trong `ui-api` (WP-02.17a: files + tools + chat, 47 kênh).
2. **Palette** (đầu tiên về UI vì mọi phase sau dùng): vì mọi dòng "mở bản web của màn này" và lệnh chuyển view đi qua palette.
3. **Prompts** (settings, editor, picker, `;`): xong trước queue vì queue dùng ô nhập.
4. **Turn review + commit footer** (cần P7 diff + git; nếu P7 chưa qua G7 thì mock bằng fixture).
5. **Queue + attachments + notes**, rồi **context meter + sources + perm advisor + plan board**.
6. **Handoff, compact, session tools, filter, chip clash / overlap / resume**.
7. **Chat** (cần Markdown view widget từ WP-04.x), **SecretGuard**, **DeepSeek** (`AgentChoice` đã ở P5, SPEC-08a).
8. Cuối: E2E nhóm `agent`, `chat`, `mcp`; snapshot; `qa/agent.md`.

Chia nửa: Win (`apps/win/src/features/agent_tools/`, `features/palette/`, `features/chat/`) và mac (`apps/mac/Sources/FeatureAgentTools/`, `FeaturePalette/`, `FeatureChat/`) làm cùng lúc sau bước 1; widget thiếu trong Kit (Markdown view, Command surface, Accordion) do WP-04 giao trước; nếu chưa có thì dòng parity dùng bản tạm và ghi vào PROGRESS.

## P8.3 Route webview tắt khi xong

| Route (SPEC-07 mục 4.6) | Tắt khi |
|---|---|
| route `dialog:<id>` với id `Chat`, `ContextSources`, `PermAdvisor`, `SecretGuard` (`AgentChoice` đã native ở P5, SPEC-08a) | WP tương ứng qua cổng G8; thêm id vào `NATIVE_ROUTES` (mục 4.7) |
| Palette, prompt picker, queue, chip, handoff menu, turn review | không có route riêng (nằm trong `embed=app` của term pane và shell); gỡ cùng term pane native P5, phần chưa port vẫn dùng `embed=app` nếu P5 để lại |
| Settings > Prompts, Settings > DeepSeek | cùng cơ chế route `dialog:<id>` của Settings (P10); trong P8 là trang Settings native nhúng tạm hoặc chạy qua `forceWeb` cho tới G10 (câu hỏi mở Q8.3) |

Bản web của từng route còn trong bundle để `forceWeb` dùng được tới 2 bản Preview sau (SPEC-07 mục 4.7).

## P8.4 E2E, snapshot, QA tay

E2E (`group agent`, `group chat`, `group mcp`; script Node dùng chung 2 app; chuyển từ `apps/shell/e2e/*.cjs` theo SPEC-09 mục 4.8):

| Id | Nội dung |
|---|---|
| `agent.palette` | mở bằng Ctrl/Cmd+K, gõ prefix, đổi scope, chạy lệnh, Esc; gõ "dang" khớp "Đăng"; không mở khi terminal focus (Win) |
| `agent.prompts` | tạo, sửa, xoá, nhập, xuất; chèn vào pane không submit; biến thiếu giữ nguyên |
| `agent.queue` | thêm 3 mục, đổi thứ tự, pause; kết thúc lượt (fixture) thì điền mục kế vào ô nhập, 0 byte Enter (Q8.2 đã đóng) |
| `agent.turn-review` | mở từ thẻ, chọn file, keep, undo có xác nhận; commit footer sửa message, commit; không có commit khi chưa bấm |
| `agent.resume` | hẹn, huỷ, continue ngay; đồng hồ giả (fake clock) qua `seed` |
| `agent.clash` | 2 session cùng file thì chip, ignore, worktree |
| `agent.perm` | tick rule, rule rủi ro không tick được, ghi rule |
| `agent.plan` | tick checkbox ghi đúng dòng file fixture |
| `agent.session-tools` | nháp bật / tắt, áp, restart `--resume` |
| `chat.view` | cuộn lên tải cũ giữ vị trí, bám đáy, export copy |
| `agent.secret-guard` | chặn, unstage, proceed |
| `agent.compact` | flow compact đủ 3 bước với agent giả; ngoại lệ #1 |

Snapshot (L4): `palette` x {all, sessions, files, prompts, empty} x 3 theme (`orrery-light`, `galaxy`, 1 theme cũ) x vi / en; `prompt-picker`; `prompt-queue`; `turn-card`; `turn-review`; `plan-board`; `perm-advisor`; `ctx-sources`; `session-tools`; `chat` (markdown đủ block); `secret-guard`. Ngưỡng theo SPEC-09 mục 5.3.

QA tay `qa/agent.md` (tối thiểu 15 dòng, 30 phút, cả 2 nền tảng):

| ID | Việc kiểm | Kỳ vọng |
|---|---|---|
| QA8B-AGT-01 | Ctrl/Cmd+K từ Monitor, Workspace, trong terminal | mở đúng; trong terminal Win không nuốt Ctrl+K của shell |
| QA8B-AGT-02 | Gõ tiếng Việt Telex "đăng" rồi "dang" | khớp cùng kết quả; gõ IME không mất ký tự |
| QA8B-AGT-03 | Palette 30 session, 2 000 file | cuộn mượt, không giật khi gõ |
| QA8B-AGT-04 | Chèn prompt có `{branch}` | thay đúng; không submit |
| QA8B-AGT-05 | Queue 5 mục, agent xong lượt | mục kế được điền vào ô nhập, KHÔNG tự Enter (Q8.2 đã đóng) |
| QA8B-AGT-06 | Turn review: undo 1 file, keep | file đúng; không mất thay đổi khác |
| QA8B-AGT-07 | Commit footer | không commit khi chưa bấm; message đề xuất sửa được |
| QA8B-AGT-08 | Hẹn resume sau limit, đóng và mở lại app | hẹn còn |
| QA8B-AGT-09 | Perm advisor | rule rủi ro bị chặn; ghi rule đúng file |
| QA8B-AGT-10 | Plan board tick | file markdown đổi đúng 1 dòng |
| QA8B-AGT-11 | Chat 5 000 mục | cuộn mượt, RAM không tăng quá ngân sách |
| QA8B-AGT-12 | Markdown độc (`javascript:` link, HTML) | không chạy, không mở |
| QA8B-AGT-13 | SecretGuard với file `.env` | chặn; proceed chỉ khi bấm |
| QA8B-AGT-14 | VoiceOver / Narrator đọc palette | đọc ô tìm, scope đang chọn, số kết quả (mức Narrator theo C11) |
| QA8B-AGT-15 | 22 theme x 2 locale | không chữ tràn, tương phản đủ |
| QA8B-AGT-16 | Chỉ bàn phím | Tab / mũi tên qua picker, queue, menu, dialog; focus ring thấy |

## P8.5 Ngân sách RAM

Nhóm "Agent tools + palette + chat" = **10 MB** (SPEC-09 mục 6.6). Đo `perf/budget.mjs --group agent`: mở palette với 2 000 file, chat 5 000 mục, queue 50 mục, 8 popover; chờ 2 phút; fail nếu > 12 MB (20%). Rủi ro: danh sách chat ảo hoá phải giới hạn cửa sổ (`CHAT_WINDOW` 60) để không giữ 5 000 mục layout; cache file palette dùng chung với explorer (P6), không tạo bản thứ 2.

### P8.5a Bổ sung từ Orca (O7, O9)

Nguồn ý tưởng: Orca (MIT), `.planning/research/orca/`. Quyết định giữ: session mặc định là terminal; chat view là cách nhìn thứ 2 của cùng session, 1 phím chuyển (WP-08.P8.13, WP-08.P8.14). Gõ trong composer là chủ nhân gõ vào pane, đi đường pane-input có sẵn, không thêm ngoại lệ core principle. Jump palette `Ctrl+J` nhảy giữa session / worktree, tách khỏi `Ctrl+K` là lệnh (WP-08.P8.15). Các trang cấp app (Usage, History, Devices, Disk, Extensions, Telegram) nằm trong `Ctrl+K` theo O3 (WP-08.P4.17).

## P8.6 Gói việc

Quy ước: S = 1 đến 2 ngày, M = 3 đến 5, L = 6 đến 10 (một người). "W" = nửa Windows, "M" = nửa macOS. Cả 2 nửa làm song song, nghiệm thu cùng lúc.

Quy ước cột và "xong khi" (R3 Z2, Z4, Z10): cột `máy` là `win`, `mac` hoặc `any` (`any` = chạy trên máy nào cũng được, hoặc mỗi nửa chạy trên máy của nó). "Xong khi" tách 2 dòng: **Agent tự kiểm** (unit, golden, typecheck, clippy, `cargo test -p`, `xcodebuild test` nhóm của WP) và **Cổng kiểm** (E2E, app mở được, soak, QA tay, duyệt ảnh). Lệnh build và `xcodebuild test` được agent tự chạy trong dự án này (C31, `.jin/config.json` key `build.agentBuild`); bản phát hành và soak 8 giờ vẫn do chủ nhân bật. Ảnh native duyệt từng màn khi xong, gửi qua Telegram hoặc trang duyệt (C32); một nền tảng xong trước thì nền tảng kia được lệch tối đa 1 phase, cổng đóng khi cả hai đạt (C34). Không chạy test nặng ngoài các lệnh ghi trong WP.

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| WP-08.P8.1 | P8 | any | Prefs + logic agent_tools trong `core-vm` | `apps/core/crates/core-vm/src/agent_tools/*.rs`, `core-prefs` keys, `scripts/golden-export.mjs` | chuyển 4 nhóm key sang prefs (F5); port 10 module; export golden từ 14 file vitest | `cargo test -p core-vm --test golden` | **Agent tự kiểm:** golden xanh, `golden.lock` khớp, key cũ migrate có test; `cargo test --locked -j 4 -p core-vm -p core-prefs` và `cargo clippy -p core-vm -p core-prefs` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G8 qua WP-08.P8.12 | WP-02.5, WP-02.6 | L |
| WP-08.P8.2 | P8 | any | `core-vm` palette, prompts, chat, secret, deepseek gate | `core-vm/src/{palette,prompts,chat,secret,deepseek}/*.rs` | port theo B1; thêm case NFD cho `fold` | golden `paletteSearch`, `palette`, `promptModel`, `chat`, `markdown`, `secretGuard` | **Agent tự kiểm:** xanh + test NFD / NFC; `cargo test --locked -j 4 -p core-vm` và `cargo clippy -p core-vm` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G8 qua WP-08.P8.12 | WP-02.12, WP-02.15 | M |
| WP-08.P8.3 | P8 | any | Type hoá kênh P8 trong `ui-api` | `ui-api/src/{tools,prompts,chat,deepseek}/mod.rs`, `ui-api/tests/{inventory,contract}.rs` | struct Req/Resp từ fixture JSON; ratchet kênh `Legacy` giảm 47 | contract test | **Agent tự kiểm:** kênh P8 không còn `Legacy`; `cargo test --locked -j 4 -p ui-api` và `cargo clippy -p ui-api` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G8 qua WP-08.P8.12 | WP-02.17a | M |
| WP-08.P8.4 | P8 | any | Palette | `apps/win/src/features/palette/*.rs`; `apps/mac/Sources/FeaturePalette/*.swift` | surface + scope tablist + list ảo hoá + prefix + phím; nối `palette::*`; gắn chord (Win không nuốt trong terminal) | `agent-palette`, snapshot `palette` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `agent-palette`, snapshot `palette`; PAL-001 đến PAL-016 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G8 qua WP-08.P8.12 | WP-08.P8.2, WP-04.9, WP-04.10, WP-04.11 | L |
| WP-08.P8.5 | P8 | any | Prompts: settings, editor, picker, `;` | `features/prompts/`, `FeaturePrompts/` | trang Settings (nhúng ở P10 hoặc cửa sổ riêng tạm), editor, picker, import / export, chèn | `agent-prompts` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `agent-prompts`; PQ-001 đến PQ-008, PMT-001 đến PMT-008 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G8 qua WP-08.P8.12 | WP-08.P8.2, WP-08.P8.3, WP-08.P8.4 | M |
| WP-08.P8.6 | P8 | any | Turn review, turn card, commit footer | `features/agent_tools/turn_*.rs`, `FeatureAgentTools/Turn*.swift` | card, dialog, diff view (P7), commit footer, undo xác nhận | `agent-turn-review` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `agent-turn-review`; AGT-001 đến AGT-013 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G8 qua WP-08.P8.12 | WP-08.P8.1, WP-08.P7.4, WP-08.P7.5 | L |
| WP-08.P8.7 | P8 | any | Queue, attachments, notes | `features/agent_tools/{queue,attach,notes}.rs`, `FeatureAgentTools/{Queue,Attach,Notes}.swift` | popover queue, panel đính kèm, dialog ghi chú | `agent-queue`, `agent-attach`, `agent-notes` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `agent-queue`, `agent-attach`, `agent-notes`; QUE-001 đến QUE-009, ATCH-*, NOT-* đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G8 qua WP-08.P8.12 | WP-08.P8.1, WP-08.P8.5 | M |
| WP-08.P8.8 | P8 | any | Context meter + sources, perm advisor, plan board | `features/agent_tools/{ctx,perm,plan}.rs`, `FeatureAgentTools/{Ctx,Perm,Plan}.swift` | 1. Gauge context (CTX-001 đến CTX-004: `ContextMeter` vòng / thanh, `role=meter`, màu theo ngưỡng) bằng Chart nhỏ của Kit. 2. Dialog nguồn context (CSD-001 đến CSD-005). 3. Dialog perm advisor (PAD-001 đến PAD-006). 4. Dialog plan board (PLN-001 đến PLN-005, max 80 file). 5. Đăng ký test id. | `agent-perm`, `agent-plan`, snapshot `context-meter` | **Agent tự kiểm:** widget test của 3 dialog + gauge (Win `cargo test` trong `apps/win`, mac `xcodebuild test`) xanh; snapshot `context-meter` so baseline đã duyệt (C31, agent tự build)<br>**Cổng kiểm:** CTX-001 đến CTX-004, CSD-001 đến CSD-005, PAD-001 đến PAD-006, PLN-001 đến PLN-005 đạt qua E2E `agent-perm`, `agent-plan`; tính vào G8 qua WP-08.P8.12 | WP-08.P8.1, WP-08.P8.3, WP-04.9, WP-04.10 | M |
| WP-08.P8.9 | P8 | any | Handoff, compact, session tools, filter, clash, overlap, limit resume | `features/agent_tools/{handoff,tools,chips}.rs`, `FeatureAgentTools/{Handoff,Tools,Chips}.swift` | menu, sheet, chip popover; picker script dùng chung Chip STAT dùng dữ liệu `ext` project của WP-08.P10.12 (P10): STAT-* kiểm ở G10, không chặn G8. | `agent-compact`, `agent-session-tools`, `agent-clash`, `agent-resume` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `agent-compact`, `agent-session-tools`, `agent-clash`, `agent-resume`; HND, CMP, STAT, FLT, CLSH, OVL, LIM đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G8 qua WP-08.P8.12 | WP-08.P8.1, WP-08.P5.11, WP-08.P5.14 | L |
| WP-08.P8.10 | P8 | any | Chat view, dialog, markdown, export | `features/chat/*.rs`, `FeatureChat/*.swift` | list ảo hoá bám đáy / đỉnh, markdown widget, export | `chat-view`, snapshot `chat` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `chat-view`, snapshot `chat`; CHT-001 đến CHT-012 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G8 qua WP-08.P8.12 | WP-08.P8.2, WP-08.P8.3, WP-04.9, WP-04.10 | L |
| WP-08.P8.11 | P8 | any | SecretGuard, DeepSeek page (AgentChoice đã chuyển P5, WP-08.P5.10 / P5.13 của SPEC-08a) | `features/{secret,deepseek}/`, `{FeatureSecret,FeatureDeepSeek}/` | dialog alert, trang cài đặt gated, dialog chọn pane | `agent-secret-guard`, `deepseek-hand-back` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `agent-secret-guard`, `deepseek-hand-back`; SEC-*, DPS-* đạt (ACH-001 nghiệm thu ở G5); ảnh native duyệt từng màn khi xong (C32); tính vào G8 qua WP-08.P8.12 | WP-08.P8.2, WP-08.P8.3, WP-08.P7.8, WP-08.P7.9 | M |
| WP-08.P8.12 | P8 | any | Nghiệm thu G8 | `apps/e2e-native/agent/*`, `qa/agent.md`, `baseline/agent/*` | gom E2E, snapshot, QA, `budget.mjs --group agent`, cập nhật `NATIVE_ROUTES` | `node scripts/gate.mjs G8 --part fast`; `node scripts/e2e-coverage.mjs`; `node scripts/parity-ids-check.mjs`; `node apps/e2e-native/perf/budget.mjs --group agent` | **Agent tự kiểm:** `node scripts/gate.mjs G8 --part fast` OK (L0, L1, L2, `parity-ids-check`, `e2e-coverage`)<br>**Cổng kiểm:** G8: parity 100%, E2E xanh 2 nền tảng, RAM <= 12 MB; `--part night` (E2E đầy đủ, soak) và `--part manual` (QA tay, duyệt ảnh từng màn đã gửi (C32)); kết quả lưu `docs/qa/native/gates/G8-<ngày>.md`; đóng cổng khi cả 2 nền tảng đạt | WP-08.P8.1 đến WP-08.P8.11 | M |
| WP-08.P8.13 | P8 | any | Rust chung: chế độ chat view của cùng session + composer model (O7) | `core-vm/src/chat/{view_mode,composer}.rs` (mới), `core-vm/tests/golden/chatComposer*.json` | 1. Mỗi pane agent có `view: terminal / chat`, mặc định terminal, 1 phím chuyển qua lại, lưu theo pane; terminal và chat là 2 cách nhìn cùng 1 session (cùng PTY). 2. Composer: `@` chọn file, `/` lệnh, chọn model, chế độ quyền. 3. Bấm gửi trong composer là chủ nhân gõ vào pane, đi đường pane-input có sẵn, không thêm ngoại lệ; không gửi khi pane không idle trừ khi chủ nhân bấm rõ | Golden `chatComposer` (`@` fuzzy file, `/` list lệnh, model list, permission mode); unit `toggle_keeps_session`, `composer_send_uses_pane_input` | **Agent tự kiểm:** `cargo test --locked -j 4 -p core-vm chat` xanh trên cả 2 nền tảng<br>**Cổng kiểm:** tính vào G8 qua WP-08.P8.12 | WP-08.P8.2, WP-08.P8.3 | M |
| WP-08.P8.14 | P8 | any | Chat view + composer dưới + phím chuyển terminal / chat (O7) | `apps/win/src/features/chat/{toggle,composer}.rs`; `apps/mac/Sources/FeatureChat/{Toggle,Composer}.swift` | Phím chuyển 1 lần bấm (mặc định `Ctrl+Shift+M` Win, `Cmd+Shift+M` mac, qua registry WP-04.11); composer dưới chat view với popover `@` / `/` / model / quyền; chuyển view không làm mất vị trí cuộn terminal; terminal ẩn vẫn nhận bytes (cold park theo WP-09.19) | E2E `chat-toggle`, `chat-composer-at`, snapshot `chat-composer` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `chat-toggle`; chuyển qua lại 50 lần không mất dòng; ảnh native duyệt; tính vào G8 | WP-08.P8.13, WP-08.P8.10, WP-04.11 | L |
| WP-08.P8.15 | P8 | any | Jump palette `Ctrl+J` nhảy session / worktree, tách khỏi `Ctrl+K` (O9) | `core-vm/src/palette/jump.rs` (mới), `apps/win/src/features/palette/jump.rs`, `apps/mac/Sources/FeaturePalette/Jump.swift` | 1. Nguồn: session đang mở, worktree, project (và máy khi có máy ghép); xếp theo gần đây + cần bạn lên đầu. 2. Fuzzy theo tên project, branch, tên agent. 3. Enter nhảy tới pane / mở pane, không chạy lệnh (lệnh vẫn ở `Ctrl+K`). 4. Chord đăng ký ở registry WP-04.11, Win không bị terminal nuốt | Golden `paletteJump`; E2E `palette-jump`, snapshot `palette-jump` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win`, nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4`, cùng xanh<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `palette-jump`; ảnh native duyệt; tính vào G8 | WP-08.P8.2, WP-08.P8.4, WP-04.11 | M |

---
# P9. Run + Devices (cổng G9)

Phạm vi: `features/run`, `features/devices`, `RunClose` dialog (vị trí file chưa kiểm). Layout preview, Flutter preview, Drawable preview thuộc `features/run` và port native hết (C3, mục P9.1c). Tab Devices là view (`devices`, SPEC-07 mục 4.6), Run và Log là vùng pane web trong route `panes` của instance fallback duy nhất (từ P5).

Điều kiện chạy thật: adb, `claude` CLI, Android SDK / Flutter SDK trên máy; mọi E2E dùng fixture giả (adb giả, `run` giả) qua `seed`; QA tay cần thiết bị thật.

## P9.1 Ma trận parity

Rust chung cho P9: `core-vm::run` (mới: `runUi`, `runCrash`, `runHistory`, `multiRun`, `multiRunDeps`, `runAutoReload`, `runApk`, `apkOffer`, `releaseCheck`, `libVersions`, `i18nReport`, `memoryDoctor`, `mcpRun`), `core-vm::devices` (mới: `devices`, `mergeDevices`, `emulators`, `apkSize`, `appData`, `devFiles`, `devPerf`, `deviceA11y`, `deviceInspect`, `deviceUiTest`); `ui-api` domain `run` (desk `run` 27 + `build_clean` 3 + `libs` 2 + `release_check` 4 + `apk` 3 = 39 kênh), `devices` (desk `devices` 54 + `capture` 5 = 59 kênh), `layout` + `flutter_preview` (15 kênh, vẫn type dù giữ webview), `tools` (scripts, i18n scan, 15 kênh, dùng chung P6 và P8). MCP `run_app`, `run_status`, `run_log`, `device_screenshot`, `preview_layout` đi qua `WorkspaceHost` (SPEC-01) và phải còn chạy sau P9 không cần page Vue.

### a. Run pane, run bar, log, history

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| RUN-001 | RunPane hiển thị dự án đang chạy (Android / Flutter), nút phát hiện lại (redetect) | `RN/RunPane.vue:254` | `run::ui` (`RNL/runUi.ts`); `ui-api::run` | PaneHeader + Button | = | = | S:run-pane E:run-pane |
| RUN-002 | Thanh tiến độ build / cài / khởi chạy (`role=progressbar`) | `RN/RunPane.vue:311` | `run::ui` | Loading | = | = | E:run-progress |
| RUN-003 | Lỗi SDK: nút chọn SDK (`chooseSdk`), lỗi `pub get` có nút chạy lại (`pubGet`) | `RN/RunPane.vue:323,330,337,342` | `run::ui` | Banner (error) + Button | `HostUi::pick` thư mục | `NSOpenPanel` | E:run-sdk-error |
| RUN-004 | RunBar: toolbar chạy / dừng / chạy lại / hot reload, tên cấu hình hiện tại | `RN/RunBar.vue:174` (nút từng việc chưa kiểm dòng) | `run::ui` | Button group + Tooltip phím | = | = | S:run-bar E:run-bar |
| RUN-005 | Menu chọn cấu hình chạy (radio), phím mũi tên trong menu | `RN/RunBar.vue:184,194,197,201` | `run::ui` | Menu (radio) | = | = | E:run-bar-config |
| RUN-006 | Menu có mục checkbox (ví dụ chạy nhiều thiết bị / tự reload) và dải phân cách | `RN/RunBar.vue:207,210` | `run::multi`, `run::auto_reload` (`RNL/runAutoReload.ts`) | Menu (checkbox) | = | = | G:runAutoReload |
| RUN-007 | Chọn thiết bị đích; chạy cùng lúc nhiều thiết bị (multiRun) kèm phụ thuộc | `RNL/multiRun.ts`, `RNL/multiRunDeps.ts`, `RN/RunBar.vue` (chưa kiểm dòng), `RN/RunShotsDialog.vue:116` | `run::multi` | Menu + Checkbox | = | = | G:multiRun E:run-multi |
| RUN-008 | Nút lịch sử chạy mở RunHistoryDialog | `RN/RunPane.vue:238` | `run::history` | Button | = | = | E:run-history-open |
| RUN-009 | Nút chụp thiết bị mở DeviceCaptureDialog | `RN/RunPane.vue:302` | `ui-api::devices` capture | Button | = | = | E:run-capture-open |
| RUN-010 | RunBadge trên tab / rail báo trạng thái run (đang chạy, lỗi), bấm hiện pane | `RN/RunBadge.vue:55` (`runBadge` lib) | `run::ui` | Badge | = | = | S:run-badge E:run-badge |
| RUN-011 | RunProjectMark: dấu dự án trên chip | `RN/RunProjectMark.vue` (59 dòng, chưa kiểm dòng) | `run::ui` | Chip | = | = | S:run-mark |
| RUN-012 | Tab trong RunLog (log, crash...) bằng tablist | `RN/RunLog.vue:175,180,185` | `run::crash` | Tabs | = | = | E:run-log-tabs |
| RUN-013 | Log: ghim (pin) cuộn, xoá log | `RN/RunLog.vue:218,221` | `run::ui` | Button icon | = | = | E:run-log-pin |
| RUN-014 | Panel crash / ANR: gom nhóm theo dấu vết, chọn nhóm | `RN/RunLog.vue:199,237`, `RNL/runCrash.ts` | `run::crash` | ListRow + Accordion | = | = | G:runCrash E:run-crash |
| RUN-015 | "Gửi crash cho agent" điền vào ô nhập pane agent, **không submit** | `RN/RunLog.vue:245` (`fillCrash`) | `run::crash` + `workspace` prefill | Button | = | = | E:run-crash-fill; không submit |
| RUN-016 | Log lớn: cuộn ảo hoá, max dòng giữ trong bộ nhớ (chưa kiểm số) | `RN/RunLog.vue` (311 dòng), `stores/run.ts` | `run::ui` | Tree ảo hoá | = | = | U:log cap Q:RUN-14 |
| RUN-017 | RunHistoryDialog: danh sách lần chạy, loading, mở log cũ, ghim, xoá, quay lại | `RN/RunHistoryDialog.vue:167,176,185,193,214,217,221` | `run::history` (`RNL/runHistory.ts`) | Dialog lg + ListRow | = | = | G:runHistory S:run-history E:dialog-run-history |
| RUN-018 | RunHistoryLog xem log đã lưu (`role=log`) | `RN/RunHistoryLog.vue:101` | `run::history` | Tree ảo hoá | = | = | E:dialog-run-history-log |
| RUN-019 | RunClose dialog: xác nhận khi đóng pane đang chạy (dừng app hay giữ chạy) | `RunCloseDialog` (SPEC-07 mục 4.6; chưa kiểm vị trí file) | `run::ui` | Dialog sm | `CCM_E2E_CONFIRM` | = | E:dialog-run-close |
| RUN-020 | Tự reload khi file đổi (auto reload) | `RNL/runAutoReload.ts` | `run::auto_reload` | none | = | = | G:runAutoReload |
| RUN-021 | MCP `run_app` / `run_status` / `run_log` dùng chung state run | `RNL/mcpRun.ts`, `app/composables/useMcpCalls.ts` | `core-vm::run` + `WorkspaceHost`; 3 tool `run_*` chạy ở host-core từ P4.0 (SVC-008 SPEC-08a), đọc state run Rust (`ccm:run-event`), không đọc store Vue; P9 chỉ đổi UI Run, không đổi nguồn tool | none | = | = | E:mcp-run (group mcp, chạy ở mọi cổng từ G4) |

### b. Cấu hình, toolchain, SDK, kiểm tra dự án

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| RUN-030 | RunConfigsDialog: danh sách cấu hình, thêm (menu theo loại), nhân bản, xoá | `RN/RunConfigsDialog.vue:320,326,331,347,351,354,358,363` | `run::configs` (anchor lib chưa kiểm) | Dialog xl + Menu + Form | = | = | S:run-configs E:dialog-run-configs |
| RUN-031 | Sửa tham số cấu hình (flavor, args, biến môi trường); focus trap | `RN/RunConfigsDialog.vue:326` (601 dòng, phần form chưa kiểm dòng) | `run::configs` | Input, Select | = | = | E:dialog-run-configs-edit |
| RUN-032 | RunToolchainDialog: chọn / reset SDK, kiểm (`check`), trạng thái lỗi | `RN/RunToolchainDialog.vue:97,122,123,126,132,137,138` | `ui-api::run` | Dialog md | = | = | E:dialog-run-toolchain |
| RUN-033 | RunSdkSettings trong Settings > Integrations: chọn / bỏ SDK theo loại, lỗi | `RN/RunSdkSettings.vue:50,57,67` | `ui-api::run` | Button | = | = | E:settings-run-sdk |
| RUN-034 | XmlPreviewSettings: cài / gỡ daemon layoutlib (Kotlin), thanh tiến độ, lỗi | `RN/XmlPreviewSettings.vue:84,87,92,108-113`, `RNL/xmlPreviewInstall.ts` | `ui-api::layout` | Button + progress | = | = | E:settings-xml-preview |
| RUN-035 | EnvCheckDialog: quét `.env`, nhóm theo file, gập, mở file đúng dòng trong editor (P6), không hiện giá trị secret | `RN/EnvCheckDialog.vue:97,102,120,140,179` | `ui-api::tools` + `core-vm::secret` | Dialog lg + Accordion | = | = | S:env-check E:dialog-env-check; ngoại lệ không lộ secret |
| RUN-036 | I18nScanDialog: quét chuỗi cứng, chọn, sao chép danh sách, quét lại | `RN/I18nScanDialog.vue:93,113,116,145`, `RNL/i18nReport.ts` | `run::i18n_report` | Dialog lg + Checkbox | = | = | G:i18nReport E:dialog-i18n-scan |
| RUN-037 | StringsDialog: bảng chuỗi đa ngữ, chọn ngôn ngữ đích, điền yêu cầu dịch cho agent (không submit) | `RN/StringsDialog.vue:239,264,281,305`, `RNL/strings/` | `ui-api::tools` + `workspace` prefill | Dialog xl + Table | = | = | S:strings E:dialog-strings; không submit |
| RUN-038 | ReleaseCheckDialog: chạy kiểm phát hành, đánh dấu, chạy lại, xác minh sâu | `RN/ReleaseCheckDialog.vue:161,180,183,199,203,206`, `RNL/releaseCheck.ts` | `run::release_check`; `ui-api::run` (4 kênh) | Dialog lg + Checkbox | = | = | G:releaseCheck E:dialog-release-check |
| RUN-039 | LibUpdatesDialog: danh sách lib lỗi thời, kiểm lỗ hổng (OSV), điền yêu cầu cập nhật cho agent | `RN/LibUpdatesDialog.vue:176,206,210,213`, `RNL/libVersions.ts` | `run::libs`; `ui-api::run` (2 kênh) | Dialog lg + ListRow | = | = | G:libVersions E:dialog-lib-updates |
| RUN-040 | ScriptsDialog: combobox lọc script (npm, gradle, make), chạy script vào pane terminal | `RN/ScriptsDialog.vue:175,182,192,196,206` | `ui-api::tools` (scripts) | Dialog md + Combobox | = | = | E:dialog-scripts |
| RUN-041 | Phím trong các dialog trên: Esc đóng, focus trap, trả focus | `EnvCheckDialog.vue:97`, `I18nScanDialog.vue:88`, `StringsDialog.vue:234`, `ReleaseCheckDialog.vue:156`, `LibUpdatesDialog.vue:171` | UI only | Dialog | = | = | E:dialog-*-esc |
| RUN-042 | Mọi trạng thái rỗng / lỗi / loading (`role=status`) của 5 dialog | `EnvCheckDialog.vue:129,130`, `I18nScanDialog.vue:125,126`, `StringsDialog.vue:287,288`, `LibUpdatesDialog.vue:221,222` | UI only | Empty, Error, Loading | = | = | E:dialog-*-states |
| RUN-043 | RunShotsDialog: chọn nhiều thiết bị, chụp hàng loạt, huỷ (`cancelMany`) | `RN/RunShotsDialog.vue:90,116,130,133,153,156` | `run::multi` | Dialog md + Checkbox | = | = | E:dialog-run-shots |
| RUN-044 | RunApkOffer: gợi ý gửi APK vừa build sang điện thoại / thiết bị | `RN/RunApkOffer.vue:31`, `RNL/apkOffer.ts`, `RNL/runApk.ts` | `run::apk` | Banner + Button | = | = | G:apkOffer E:run-apk-offer |
| RUN-045 | BuildClean (dọn build của dự án) nối từ Run pane | `features/disk/components/BuildCleanDialog.vue` (xem DSK-050) | `ui-api::run` build_clean (3 kênh) | Dialog md | = | = | E:dialog-build-clean (dialog dùng chung của WP-08.P9.6, xem DSK-035) |

### c. Layout preview, Flutter preview, Drawable preview (port native, C3)

Chốt C3: port native, không webview. Cột Widget chỉ còn phương án native; phần "A:" trong cột là bản web cũ, không làm.

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget (A / B) | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| LPRV-001 | Thanh công cụ preview XML layout (`role=toolbar`) | `RN/LayoutPreview.vue:633` | `ui-api::layout` (10 kênh); `run::layout` (`RNL/layoutPreview.ts`) | Segmented + Button | = | = | S:layout-preview |
| LPRV-002 | Xoay ngang / dọc | `RN/LayoutPreview.vue:641` | `run::layout` | Button toggle | = | = | E:layout-rotate |
| LPRV-003 | Locale: chọn sẵn hoặc gõ tuỳ chỉnh + Enter | `RN/LayoutPreview.vue:654` | `run::layout` | Combobox | = | = | E:layout-locale |
| LPRV-004 | DPI: chọn sẵn hoặc gõ tuỳ chỉnh + Enter | `RN/LayoutPreview.vue:669` | `run::layout` | Combobox | = | = | E:layout-dpi |
| LPRV-005 | Làm mới model (render lại từ daemon) | `RN/LayoutPreview.vue:687` | `ui-api::layout` | Button | = | = | E:layout-refresh |
| LPRV-006 | Blueprint (khung box) bật / tắt | `RN/LayoutPreview.vue:698`, `RN/LayoutBoxes.vue` | `run::layout` boxes | overlay vẽ trên ảnh | = | = | G:layoutPreview |
| LPRV-007 | So sánh 2 phiên bản (compare) | `RN/LayoutPreview.vue:709` | `run::layout` | ImageCompare | = | = | S:layout-compare |
| LPRV-008 | Bấm box trong ảnh nhảy tới dòng XML (mở file P6) | `RN/LayoutBoxes.vue` (anchor chưa kiểm), SPEC-07 `open-pane` | `run::layout` | bắn thẳng `workspace` | = | = | E:layout-pick |
| LPRV-009 | Trạng thái chưa cài daemon / lỗi render / đang render | `RN/LayoutPreview.vue:675` | `ui-api::layout` | Empty, Error | = | = | E:layout-states |
| LPRV-010 | DrawablePreview: toolbar, trạng thái (pressed, disabled...), kích thước tuỳ chỉnh Enter, danh sách, tải về | `RN/DrawablePreview.vue:199,211,223,244,247` | `run::drawable` (`RNL/drawablePreview.ts`) | ListRow + Button | = | = | G:drawablePreview |
| LPRV-011 | FlutterPreviewPanel: bắt đầu / dừng preview trên thiết bị thật, danh sách thiết bị, mở Run pane | `RN/FlutterPreviewPanel.vue:173,182,186,207,208` | `ui-api::flutter_preview` (5 kênh); `run::flutter_preview` (`RNL/flutterPreview.ts`) | Button + ListRow | = | = | G:flutterPreview E:flutter-preview |
| LPRV-012 | Lỗi Flutter preview (không có thiết bị, `fwp*` lỗi) và hiện widget (`show`) | `RN/FlutterPreviewPanel.vue:190,197,234` | `ui-api::flutter_preview` | Error + ListRow | = | = | E:flutter-states |
| LPRV-013 | Preview chạy trong FilePane khi mở file `.xml` layout, `.dart` | `features/files/` FilePane (P6), SPEC-07 mục 4.6 | `workspace` | widget native | = | = | E:files-preview |
| LPRV-014 | Event `ccm:fwp-state` (snapshot trạng thái Flutter preview từ host đẩy lên): UI nhận và vẽ trạng thái (đang chạy, dừng, lỗi, thiết bị); native đăng ký thẳng từ `host-core`, không qua shim (R1C S7) | `apps/shell/shim/preload.ts:554` (`onFwpState`), `apps/core/crates/core-desk/src/flutter_preview/ipc.rs:14` (`EVENT`), `RN/FlutterPreviewPanel.vue:190` (`data-fwp-state`) | `ui-api::flutter_preview` (event `FlutterPreviewEvent`) | StatusBadge (icon + chữ + màu) | = | = | E:flutter-states |

## P9.1d Devices

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| DEV-001 | DevicesView: danh sách thiết bị (USB, Wi-Fi, emulator) gộp trùng; chọn nhiều | `DV/DevicesView.vue:106,139,163`, `DVL/mergeDevices.ts` | `devices::merge` | ListRow + Checkbox | = | = | G:mergeDevices S:devices-view E:devices-view |
| DEV-002 | Nút "Thêm thiết bị" mở thanh kết nối | `DV/DevicesView.vue:75,149` | UI only | Button | = | = | E:devices-add |
| DEV-003 | Lỗi adb (không tìm thấy, bị chặn), nút mở Settings > Integrations, xoá lỗi | `DV/DevicesView.vue:81,84,92,98` | `ui-api::devices` | Banner | = | = | E:devices-error |
| DEV-004 | Chọn tất cả / bỏ chọn | `DV/DevicesView.vue:139,163` | `devices::select` | Checkbox | = | = | U:select-all |
| DEV-005 | DeviceRow: chọn, trạng thái, tên model, nhãn bận (busy) | `DV/DeviceRow.vue:67,70,78,82` | `devices::row` | ListRow + Badge | = | = | S:device-row E:devices-row.<serial> |
| DEV-006 | Nút nhanh trên hàng: Capture, UI test, App data, Perf | `DV/DeviceRow.vue:137,149,161,173` | UI only | Button icon | = | = | E:devices-row-actions |
| DEV-007 | Menu hàng (DeviceMenu): chọn thiết bị (radio), xoay, mục checkbox | `DV/DeviceMenu.vue:64,66,73` | `devices::menu` | Menu | = | = | E:devices-menu |
| DEV-008 | DeviceMenu cũng dùng ở toolbar Browser pane (giả lập thiết bị) | `DV/DeviceMenu.vue`, `DVL/browserDevices.ts`, SPEC-07 mục 7.1 | `devices::browser_devices` | Menu | = | = | E:browser-device |
| DEV-009 | DeviceConnectBar: ghép đôi (pair) bằng mã, nhập code, gửi | `DV/DeviceConnectBar.vue:137,156,160` | `ui-api::devices` | Input + Button | = | = | E:devices-pair |
| DEV-010 | Kết nối QR (Android 11+): popover QR, thử lại, đóng | `DV/DeviceConnectBar.vue:174`, `DV/DeviceQrPopover.vue:78,91,109,110` | `ui-api::devices`; crate QR | QR + Popover | = | = | S:device-qr E:devices-qr |
| DEV-011 | Tự dò thiết bị trong mạng (discover), kết nối lại thiết bị nhớ | `DV/DeviceConnectBar.vue:178,182` | `ui-api::devices` | Button | = | = | E:devices-discover |
| DEV-012 | Trạng thái kết nối (`role=status`) | `DV/DeviceConnectBar.vue:196` | UI only | Banner | = | = | E:devices-connect-status |
| DEV-013 | DeviceEmulators: danh sách AVD, tải lại, lỗi | `DV/DeviceEmulators.vue:59,66,72,86` | `devices::emulators` (`DVL/emulators.ts`) | ListRow | = | = | G:emulators E:devices-emulators |
| DEV-014 | Khởi động AVD 3 kiểu: normal, cold, wipe (wipe có xác nhận), dừng | `DV/DeviceEmulators.vue:110,116,120,130` | `ui-api::devices` | Button + Menu | `CCM_E2E_CONFIRM` cho wipe | = | E:devices-emulator-start |
| DEV-015 | Settings > Devices: danh sách, lọc, ghép adb, kết nối điện thoại, trạng thái rỗng | `DV/SettingsDevices.vue:50,59,68,109,113,118` | `devices` | Empty + Segmented | = | = | S:settings-devices E:settings-devices |
| DEV-016 | DeviceFilesDialog: duyệt file thiết bị theo phạm vi, lên 1 cấp, breadcrumb, tải lại | `DV/DeviceFilesDialog.vue:299,323,350,356,361`, `DVL/devFiles.ts` | `devices::files` | Dialog xl + Tree ảo hoá | = | = | G:devFiles S:device-files E:dialog-device-files |
| DEV-017 | Kéo / dán file vào thiết bị, tải file về, xoá (xác nhận native) | `DV/DeviceFilesDialog.vue` (492 dòng, phần thao tác chưa kiểm dòng) | `ui-api::devices` | Button + Menu | drag từ Explorer (OLE) | drag từ Finder | E:dialog-device-files-push |
| DEV-018 | DeviceAppDataDialog: danh sách app, xuất / nhập / xoá dữ liệu app (có xác nhận), báo lỗi chi tiết | `DV/DeviceAppDataDialog.vue:292,316,325,326,329`, `DVL/appData.ts` | `devices::app_data` | Dialog xl + ListRow | = | = | G:appData E:dialog-device-app-data |
| DEV-019 | DevicePerfDialog: đo nhanh (measure), cold start, reset, biểu đồ nhỏ | `DV/DevicePerfDialog.vue:207,239,243,247`, `DVL/devPerf.ts` | `devices::perf` | Dialog lg + Chart nhỏ | = | = | G:devPerf S:device-perf E:dialog-device-perf |
| DEV-020 | DeviceUiTestDialog: đổi cài đặt máy để thử (font, dark mode, animation), nhớ giá trị gốc, khôi phục tất cả | `DV/DeviceUiTestDialog.vue:228,244,245`, `DVL/deviceUiTest.ts` | `devices::ui_test` | Dialog lg + Switch | = | = | G:deviceUiTest E:dialog-device-ui-test |
| DEV-021 | DeviceCaptureDialog: chụp màn hình, quay, inspect cây UI, a11y overlay | `DV/DeviceCaptureDialog.vue:414,427,438,449,453`, `DVL/deviceInspect.ts`, `DVL/deviceA11y.ts` | `devices::inspect`, `devices::a11y` | Dialog full + ImageCompare | = | = | G:deviceInspect S:device-capture E:dialog-device-capture |
| DEV-022 | Gửi ảnh chụp cho agent (clipboard + paste vào pane, hoặc đính kèm) | `DV/DeviceCaptureDialog.vue:456` (`attach`) | `ui-api::devices` + attachments | Button | = | = | E:dialog-device-capture-attach; không submit |
| DEV-023 | MCP `device_screenshot` giữ hoạt động | `mcp__orrery__device_screenshot` (server phía Rust, SPEC-01) | `ui-api::devices` | none | = | = | E:mcp-device-screenshot |
| DEV-024 | ApkSizeDialog: chọn APK / AAB, phân tích dung lượng theo thành phần, `role=radio` chọn chế độ | `DV/ApkSizeDialog.vue:117,153,171,185`, `DVL/apkSize.ts` | `devices::apk_size` | Dialog lg + Chart nhỏ (bar) + Tree | `HostUi::pick` | `NSOpenPanel` | G:apkSize S:apk-size E:dialog-apk-size |
| DEV-025 | Lỗi phân tích APK (`role=alert`) và loading | `DV/ApkSizeDialog.vue:179,185` | UI only | Error, Loading | = | = | E:dialog-apk-size-states |
| DEV-026 | Cài APK lên thiết bị (`devicesInstall`), tiến độ, lỗi theo mã | `DVL/devices.ts` (bridge), `DVL/devicesInstall.test.ts` | `ui-api::devices` (`install.rs` 4 kênh) | Button + progress | = | = | E:devices-install |
| DEV-027 | Mọi dialog Devices: Esc đóng, focus trap, trả focus | `DeviceFilesDialog.vue:305`, `DeviceAppDataDialog.vue:297`, `DevicePerfDialog.vue:213`, `DeviceUiTestDialog.vue:233`, `DeviceCaptureDialog.vue:419`, `ApkSizeDialog.vue:158` | UI only | Dialog | = | = | E:dialog-device-*-esc |
| DEV-028 | Hết thiết bị / adb chưa cài: Empty có hướng dẫn | `DV/SettingsDevices.vue:107,118` | `devices` | Empty | = | = | E:devices-empty |
| DEV-029 | `hasDevices`, `hasApkSize`, `hasDeviceCapture`: ẩn tính năng khi kênh không có (thay bằng cờ build) | `features/devices/index.ts` (anchor chưa kiểm) | `ui-api` capability | none | = | = | U:caps |

## P9.2 Chốt C3 (R3, 09/12/2026): port native, không webview

Layout preview, Drawable preview và Flutter preview port native hết (phương án B). Phương án A (giữ webview) bỏ, không còn WP tương ứng. Không còn `WebSlot` `layout-preview` / `flutter-preview`, không còn `webview_private_mb` cho 3 widget này; ảnh PNG + cây box nằm trong ngân sách 10 MB của nhóm Run + Devices. Rủi ro còn lại: blueprint, compare và hit-test box phải khớp bản web (golden `layoutPreview` 3 file test); P9 trễ G9 vài ngày so với phương án giữ webview. Phụ thuộc: P6 FilePane, widget ImageCompare, Chart nhỏ.

WP: chỉ còn WP-08.P9.7b (id giữ nguyên để không vỡ tham chiếu). Disk treemap / sunburst cũng port native (C9), xem P11.

## P9.3 Thứ tự làm

1. **Rust chung**: `core-vm::run` + `core-vm::devices` + golden (20 file vitest: `runUi`, `runCrash`, `runHistory`, `multiRun`, `runAutoReload`, `apkOffer`, `releaseCheck`, `libVersions`, `i18nReport`, `layoutPreview`, `drawablePreview`, `flutterPreview`, `mergeDevices`, `emulators`, `apkSize`, `appData`, `devFiles`, `devPerf`, `deviceUiTest`, `deviceInspect`); type hoá 113 kênh (WP-02.17c); xác nhận MCP `run_*` chạy không cần page.
2. **Run pane + bar + log** (nền cho phần còn lại; cần `WorkspaceHost` và pane `run` / `log` của P5 đã là vùng pane web trong instance fallback).
3. **Devices view + row + connect + emulators** (view độc lập, ít phụ thuộc, làm song song với bước 2 ở nhóm khác nếu đủ người).
4. **Dialog Run** (configs, toolchain, history, env, i18n, strings, release, libs, scripts, shots, APK offer), rồi **dialog Devices** (files, app data, perf, UI test, capture, APK size).
5. **Preview** theo phương án chủ nhân chốt (mục P9.2).
6. Nghiệm thu: E2E nhóm `run`, `devices` (gồm preview native), QA tay với thiết bị thật.

Chia nửa Win / mac: logic adb / process đã ở Rust nên 2 nửa chỉ khác dựng widget, picker, kéo thả (OLE Windows, `NSDraggingDestination` mac), thông báo.

## P9.4 Route webview tắt khi xong

| Route (SPEC-07 mục 4.6) | Tắt khi |
|---|---|
| view `devices` | G9 (WP-08.P9.8 và P9.9) |
| pane `log`, `run` (vùng pane web trong route `panes` từ P5) | G9 (WP-08.P9.3) |
| dialog `ApkSize`, `EnvCheck`, `I18nScan`, `LibUpdates`, `ReleaseCheck`, `RunClose`, `RunConfigs`, `RunHistory`, `RunShots`, `RunToolchain`, `Scripts`, `Strings`, `DeviceAppData`, `DeviceCapture`, `DeviceFiles`, `DevicePerf`, `DeviceUiTest` (17 dialog) | từng dialog khi WP của nó qua cổng, thêm vào `NATIVE_ROUTES` |
| widget `layout-preview`, `flutter-preview` | tắt khi WP-08.P9.7b qua cổng (C3: port native, không `keep_web`) |
| `RunSdkSettings`, `XmlPreviewSettings`, `SettingsDevices` | thuộc trang Settings (P10); trong P9 chỉ dùng qua `forceWeb` hoặc nhúng tạm |

## P9.5 E2E, snapshot, QA tay

E2E (`group run`, `group devices`; fixture adb giả và `run` giả qua `seed`):

| Id | Nội dung |
|---|---|
| `run.pane` | mở dự án Android fixture, run, dừng, chạy lại; thanh tiến độ; lỗi SDK; `pub get` |
| `run.config` | thêm, nhân bản, xoá cấu hình; chọn trong RunBar |
| `run.crash` | log chứa crash + ANR thì panel crash gom nhóm; `fillCrash` điền không submit |
| `run.history` | 3 lần chạy; mở log cũ; ghim; xoá |
| `run.dialogs` | env check, i18n scan, strings, release check, lib updates, scripts: mở, trạng thái rỗng / lỗi / có dữ liệu, Esc |
| `run.multi` | 2 thiết bị giả, run cùng lúc, huỷ |
| `devices.view` | liệt kê, chọn, gộp trùng USB + Wi-Fi |
| `devices.connect` | ghép mã, QR, discover (adb giả) |
| `devices.emulator` | start normal / cold / wipe có xác nhận |
| `devices.dialogs` | files, app data, perf, ui test, capture, APK size trên thiết bị giả |
| `mcp.run`, `mcp.device-screenshot` | công cụ MCP chạy không cần page Vue |
| `run.layout-preview` | E:layout-*, E:flutter-*, E:drawable-* ở mục P9.1c (native, không webview) |

Snapshot (L4): `run-pane`, `run-bar`, `run-history`, `run-configs`, `env-check`, `strings`, `release-check`, `lib-updates`, `devices-view`, `device-row`, `device-files`, `device-perf`, `device-capture`, `apk-size`, `device-qr` x 3 theme x vi / en; `layout-preview`, `layout-compare`, `drawable-preview`.

QA tay `qa/run-devices.md` (thiết bị Android thật + 1 emulator):

| ID | Việc kiểm | Kỳ vọng |
|---|---|---|
| QA8B-RUN-01 | Run dự án Android mẫu trên máy thật | build, cài, khởi chạy; log chảy mượt |
| QA8B-RUN-02 | Run Flutter, hot reload bằng phím | reload nhanh; lỗi hiện trong log |
| QA8B-RUN-03 | Crash app có chủ đích | panel crash hiện, gom nhóm; điền cho agent không submit |
| QA8B-RUN-04 | ANR | hiện đúng nhóm ANR |
| QA8B-RUN-05 | Đóng pane khi đang chạy | RunClose hỏi; chọn dừng thì dừng thật |
| QA8B-RUN-06 | Release check, lib updates | số liệu đúng so với bản 4.1.x |
| QA8B-RUN-07 | Strings dialog với dự án 5 locale | bảng đúng, điền yêu cầu dịch |
| QA8B-RUN-08 | Pair Wi-Fi bằng QR | kết nối được; QR hết hạn thì thử lại |
| QA8B-RUN-09 | Files dialog kéo file vào | file đến máy; kéo từ Explorer / Finder |
| QA8B-RUN-10 | App data xuất + nhập | khôi phục đúng; xoá có xác nhận |
| QA8B-RUN-11 | Perf cold start | số đo hợp lý, không treo UI |
| QA8B-RUN-12 | UI test: bật dark + font lớn, khôi phục | máy về đúng trạng thái gốc |
| QA8B-RUN-13 | Capture + inspect + a11y overlay | khớp bản web |
| QA8B-RUN-14 | Log 100 000 dòng | cuộn mượt, RAM trong ngân sách |
| QA8B-RUN-15 | APK size với AAB thật | số liệu khớp bản web |
| QA8B-RUN-16 | Rút cáp đang chạy | trạng thái stale rõ, không crash |
| QA8B-RUN-17 | Chỉ bàn phím, VoiceOver / Narrator | tab qua RunBar, menu, dialog; đọc được tên thiết bị + trạng thái |
| QA8B-RUN-18 | 22 theme x 2 locale | không tràn, đủ tương phản |

## P9.6 Ngân sách RAM

Nhóm "Run + Devices" = **10 MB**. Đo `perf/budget.mjs --group run`: mở Run pane với log 100 000 dòng (cửa sổ ảo hoá), 4 thiết bị, 3 dialog; chờ 2 phút; fail nếu > 12 MB. Quy tắc: log run giữ ring buffer trên Rust (không sao chép sang UI hết); ảnh chụp thiết bị decode theo kích thước hiển thị, giải phóng khi đóng dialog; không có webview preview nên không có `webview_private_mb` cho nhóm này (C3).

## P9.7 Gói việc

Quy ước cột và "xong khi": như bảng WP đầu của file (R3 Z2, Z4; C31 agent tự build, C32 duyệt từng màn, C34 lệch tối đa 1 phase).

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| WP-08.P9.1 | P9 | any | `core-vm::run` + `core-vm::devices` + golden | `core-vm/src/{run,devices}/*.rs`, `scripts/golden-export.mjs` | port 13 + 10 module; export golden từ ~20 file vitest | `cargo test -p core-vm --test golden` | **Agent tự kiểm:** xanh; `golden.lock` khớp; `cargo test --locked -j 4 -p core-vm` và `cargo clippy -p core-vm` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G9 qua WP-08.P9.10 | WP-02.6 | L |
| WP-08.P9.2 | P9 | any | Type hoá kênh run, devices, preview trong `ui-api` | `ui-api/src/{run,devices,layout,flutter_preview}/mod.rs`, tests contract | struct Req/Resp từ fixture; ratchet `Legacy` giảm theo kênh còn `Legacy` của P9 | contract test | **Agent tự kiểm:** không còn `Legacy` cho P9; `cargo test --locked -j 4 -p ui-api` và `cargo clippy -p ui-api` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G9 qua WP-08.P9.10 | WP-02.17c | L |
| WP-08.P9.3 | P9 | any | Run pane, bar, log, crash, badge | `features/run/{pane,bar,log,crash,badge}.rs`, `FeatureRun/{Pane,Bar,Log,Crash,Badge}.swift` | pane, toolbar, log ảo hoá, crash panel, badge; nối `WorkspaceHost` | `run-pane`, `run-crash`, `mcp-run` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `run-pane`, `run-crash`, `mcp-run`; RUN-001 đến RUN-016, RUN-020, RUN-021 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G9 qua WP-08.P9.10 | WP-08.P9.1, WP-08.P9.2, WP-08.P5.7, WP-08.P5.12 | L |
| WP-08.P9.4 | P9 | any | Run history, configs, toolchain, SDK, XML preview settings | `features/run/{history,configs,toolchain}.rs`, `FeatureRun/{History,Configs,Toolchain}.swift` | 3 dialog + 2 phần Settings nhúng | `run-history`, `run-config` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `run-history`, `run-config`; RUN-017 đến RUN-019, RUN-030 đến RUN-034 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G9 qua WP-08.P9.10 | WP-08.P9.3 | M |
| WP-08.P9.5 | P9 | any | Dialog kiểm: env, i18n, strings, release, libs, scripts | `features/run/checks/*.rs`, `FeatureRun/Checks/*.swift` | 6 dialog dùng chung scaffold Dialog + states | `run-dialogs` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `run-dialogs`; RUN-035 đến RUN-042 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G9 qua WP-08.P9.10 | WP-08.P9.1, WP-08.P9.2, WP-08.P6.8, WP-08.P6.11 | L |
| WP-08.P9.6 | P9 | any | Run shots, APK offer, BuildClean dùng chung nối từ Run (RUN-043 đến RUN-045; DSK-035) | `features/run/{shots,apk,build_clean}.rs`, `FeatureRun/{Shots,Apk,BuildClean}.swift`, `core-vm/src/disk/build_clean.rs` (phần dùng chung, dời từ P11) | 1. Dialog chụp hàng loạt + banner APK offer. 2. BuildClean: logic `core-vm::disk::build_clean` + dialog dùng chung, làm ở đây (C33, dời lên P9 cùng Run) để G9 không chờ P11; WP-08.P11.4 chỉ nối từ tab Clean của Disk. | `run-multi`, `dialog-build-clean`; golden `buildClean` của `core-vm` | **Agent tự kiểm:** `cargo test --locked -j 4 -p core-vm --test golden` (case `buildClean`) xanh; widget test dialog shots, APK banner, BuildClean (C31, agent tự build)<br>**Cổng kiểm:** RUN-043 đến RUN-045 và DSK-035 đạt qua E2E `run-multi`, `dialog-build-clean` trên 2 nền tảng; tính vào G9 qua WP-08.P9.10 | WP-08.P9.3, WP-08.P9.9 | M |
| WP-08.P9.7b | P9 | any | Preview: port native Layout / Drawable / Flutter (C3, duy nhất) | `core-vm/src/run/{layout,drawable,flutter_preview}.rs`, `features/run/preview/*.rs`, `FeatureRun/Preview/*.swift` | port logic + overlay box + compare + Flutter panel | golden `layoutPreview`, `drawablePreview`, `flutterPreview` + `layout-*`, `flutter-*` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; golden `layoutPreview`, `drawablePreview`, `flutterPreview` + `layout-*`, `flutter-*`; LPRV-001 đến LPRV-014 đạt native; ảnh native duyệt từng màn khi xong (C32); tính vào G9 qua WP-08.P9.10 | WP-08.P9.1, WP-08.P6.8, WP-08.P6.11, WP-04.9, WP-04.10 | L |
| WP-08.P9.8 | P9 | any | Devices view, row, connect, QR, emulators, menu | `features/devices/{view,row,connect,emulators,menu}.rs`, `FeatureDevices/*.swift` | view + hàng + thanh kết nối + QR + AVD | `devices-view`, `devices-connect`, `devices-emulator` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `devices-view`, `devices-connect`, `devices-emulator`; DEV-001 đến DEV-015, DEV-028, DEV-029 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G9 qua WP-08.P9.10 | WP-08.P9.1, WP-08.P9.2, WP-04.9, WP-04.10 | L |
| WP-08.P9.9 | P9 | any | Devices dialogs: files, app data, perf, UI test, capture, APK size | `features/devices/dialogs/*.rs`, `FeatureDevices/Dialogs/*.swift` | 6 dialog; kéo thả OLE / NSDragging; chart nhỏ | `devices-dialogs`, `mcp-device-screenshot` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `devices-dialogs`, `mcp-device-screenshot`; DEV-016 đến DEV-027 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G9 qua WP-08.P9.10 | WP-08.P9.8, WP-04.9, WP-04.10 | L |
| WP-08.P9.10 | P9 | any | Nghiệm thu G9 | `apps/e2e-native/{run,devices}/*`, `qa/run-devices.md`, `baseline/run/*` | gom E2E, snapshot, QA, `budget.mjs --group run`, `NATIVE_ROUTES` | `node scripts/gate.mjs G9 --part fast`; `node scripts/e2e-coverage.mjs`; `node scripts/parity-ids-check.mjs`; `node apps/e2e-native/perf/budget.mjs --group run` | **Agent tự kiểm:** `node scripts/gate.mjs G9 --part fast` OK (L0, L1, L2, `parity-ids-check`, `e2e-coverage`)<br>**Cổng kiểm:** G9: parity 100%, E2E xanh 2 nền tảng, RAM <= 12 MB, overlay trên webview đúng SPEC-07; `--part night` (E2E đầy đủ, soak) và `--part manual` (QA tay, duyệt ảnh từng màn đã gửi (C32)); kết quả lưu `docs/qa/native/gates/G9-<ngày>.md`; đóng cổng khi cả 2 nền tảng đạt | WP-08.P9.1 đến WP-08.P9.9 | M |

---
# P10. Settings + Telegram + Remote (cổng G10)

Phạm vi: `features/settings`, `telegram`, `remote`, `accounts`, `extensions`, `update`, `shortcuts`, trang DeepSeek (đã nhắc ở P8, nhúng vào Settings ở P10), `QuickSetup`. Hai view độc lập: `extensions` (view, SPEC-07 mục 4.6) và Settings (dialog). Phần chạy nền của Remote (host, relay, push, guard) nằm ở `apps/shell/src/remote/` (23 464 dòng, R0 mục 1) và chuyển sang crate `host-core` ở P1; P10 chỉ port giao diện.

Điều kiện nghiệm thu đặc biệt: pairing điện thoại giữ nguyên sau migrate (G10 SPEC-09 mục 7), `node scripts/qa-remote.mjs` xanh, kịch bản ngoại lệ #3, #4, #7, #8 xanh.

## P10.1 Ma trận parity

Rust chung cho P10: `core-vm::settings` (mới: registry trang + chỉ mục tìm, `setupChecklist`, `tour`, `bugReport`, `errorLog`, `backup`, `pageLock`, `settingsFlash`), `core-vm::shortcuts` (mới: `keys`, `bindings`, `defaults`, `mru`, `paletteChord`), `core-vm::theme` (đã có B1: token, derived) cộng `theme::custom` + `theme::random` (mới: port `customTheme`, `palettes`), `core-vm::accounts` (mới: `accountView`, `pickAccount`, `switchGate`, `loginExpiry`), `core-vm::remote` (mới: `connectFlow` state machine, `connectCheck`, `connectUsb`, `remoteGuard`, `remotePush`, `remoteMenu`; `remoteSummary` / `derive::remote_summary` KHÔNG làm ở P10, đã dời về SPEC-08a mục P4.0 theo X23), `core-vm::telegram` (mới: `telegram.ts`, store, inbound), `core-vm::update` (mới: `update`, `changelog`, `tips`), `core-vm::extensions` (mới: `extensions`, `claudeHooks`). `ui-api` domain: `prefs`, `telegram` (15 kênh), `remote` + `phone` (shell `remote/mod.rs` 28 + desk `phone` 3), `accounts` (6), `deepseek` (9), `extensions` (9), `update` + `backup` + `power` (15), cửa sổ / OS (window, login-item, capture, clipboard, open-external).

### a. Khung Settings, tìm kiếm, ánh xạ trang

Ánh xạ 12 tên của giao việc sang 10 trang thật (F1): `general`; `appearance` (gồm theme grid, custom theme, random palette); `workspace` (= editor: `uiTypes.ts:17`); `notify` (gồm telegram, reminders: `uiTypes.ts:18`); `integrations` (gồm github, deepseek: `:19,:20`); `data` (gồm access, disk, backup: `:21,:22`); `about`; cộng 3 trang không bị gộp: `remote`, `devices`, `accounts`.

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| SET-001 | Settings mở dạng dialog kính 1 040 x 760, `role=dialog`, nav trái 220, mở bằng nút hoặc phím | `ST/SettingsMenu.vue:313,325,332` | `settings::registry` | Dialog full + Tabs dọc | cửa sổ riêng hoặc dialog trong cửa sổ chính (chưa chốt, Q10.2) | `Settings` scene (Cmd+,) + sheet | S:settings E:settings-open |
| SET-002 | 10 trang theo `SETTINGS_PAGES`; trang chọn lần cuối nhớ trong pref `ccm.settings.page`; alias cũ (`telegram` thành `notify`...) vẫn mở đúng | `core/lib/uiTypes.ts:13-23`, `ST/index.ts:10-49` (`resolvePage`, `loadPage`, `savePage`) | `settings::registry` + prefs | Tabs | = | = | G:settingsPages E:settings-page.<tên> |
| SET-003 | Trang ẩn theo môi trường (`remote`, `devices` cần `remote`; mục cần `terminals`, `mac`, `awake`...) | `ST/index.ts:57-87` (`SettingsEnv`, `PAGE_NEEDS`) | `settings::registry` | none | `mac=false` | `mac=true` | G:settingsEnv |
| SET-004 | Ô tìm Settings: gõ ra danh sách mục khớp (gập dấu tiếng Việt), Enter nhảy tới trang + nháy hàng | `ST/SettingsMenu.vue:396,404`, `ST/index.ts:111-240`, `ST/../lib/settingsFlash.ts` | `settings::search` (dùng `search::fold`) | SearchInput + ListRow | = | = | G:settingsSearch E:settings-search |
| SET-005 | Hàng được nháy sáng (`flashSettingRow`) khi nhảy từ palette hoặc từ liên kết trong app | `ST/../lib/settingsFlash.ts` (47 dòng) | `settings::flash` | none | = | = | E:settings-flash |
| SET-006 | Esc đóng; focus trap; trả focus về nút gọi | `ST/SettingsMenu.vue:332,383` | UI only | Dialog | = | = | E:settings-esc |
| SET-007 | Trang bị khoá (tính năng chưa bật) hiện SettingsLocked với nút "Mở" | `ST/SettingsLocked.vue:4,14,16`, `ST/../lib/pageLock.ts` | `settings::lock` | Empty | = | = | E:settings-locked |
| SET-008 | Thanh bật / tắt thông báo toàn app trên header Settings | `ST/SettingsMenu.vue:298` | prefs | Switch | = | = | E:settings-notifications |
| SET-009 | Settings > Preview "Dùng bản web cho": mỗi route đã native có 1 switch, đổi thì dựng lại ngay | SPEC-07 mục 6.1 | `core-vm::router` | Switch | = | = | E:settings-preview-forceweb |
| SET-010 | Mọi mục Settings có `data-testid` `settings.field.<khoá-pref>` và bài kiểm `ids_coverage` | SPEC-09 mục 4.3 | none | Kit | = | = | E:settings-ids |

### b. general, appearance, theme

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| SET-020 | General: language (en, vi) đổi ngay, không khởi động lại | `ST/index.ts:112`, `ST/SettingsGeneral.vue` (91 dòng) | `i18n` (B1) | Select | = | = | E:settings-language |
| SET-021 | General: mở cùng hệ điều hành (login item) | `ST/index.ts:113` | `ui-api` login-item | Switch | Registry Run key | LaunchAgent plist chung kênh (SPEC-06 mục 5.5, SPEC-10 mục 3.5; không dùng `SMAppService` vì gắn bundle id, Preview và bản chính thành 2 mục, không truyền `--hidden`; R2A-20) | E:settings-login-item |
| SET-022 | General: khôi phục workspace khi mở (`restore`), tips, key hints, launch terminal (mac) | `ST/index.ts:114,116,118,119` | prefs | Select, Switch | không có `launch` | có `launch` | E:settings-general |
| SET-023 | General: cài đặt nâng cao gập / mở (`advancedOpen`) | `ST/SettingsGeneral.vue:79` | UI only | Accordion | = | = | U:advanced |
| SET-024 | General: giữ máy thức (awake) và badge KeepAwake trên header | `ST/index.ts:115`, `ST/AwakeSettings.vue:29`, `ST/KeepAwakeBadge.vue:35`, `remote/composables/useRemoteAwake.ts` | `ui-api::power` (2 kênh) | Switch + Badge | `SetThreadExecutionState` | `IOPMAssertion` | E:settings-awake |
| SET-025 | **Bỏ**: mục `office` (Office 3D) và `uiGeneration` (chuyển classic / next) | `ST/index.ts:117,121` | none | none | không port | không port | U:registry không có 2 id (C1, C2) |
| SET-026 | Appearance: chế độ sáng / tối / theo hệ thống | `ST/index.ts:236` (`mode`) | `theme` | Segmented | `UISettings` | `NSApp.appearance` | E:settings-mode |
| SET-027 | Appearance: lưới 7 palette next (cộng 15 theme cũ = 22 theme, 4 alias) Mist có `radiogroup`, mũi tên đổi, mở rộng "xem thêm" | `ST/SettingsMistAppearance.vue:118,123,129,146` | `theme` (token JSON, SPEC-04 mục 1.4) | Radio (swatch) | = | = | S:theme-grid E:settings-palette |
| SET-028 | Appearance: lưới 15 theme cũ (ẩn sau "Xem tất cả"), áp lên khung next; tổng 22 theme thực + 4 alias (C1 R3: 22 theme thật + 4 tên cũ trỏ về; số đếm trong `themes.ts` chưa kiểm: 18 dòng `id:` ở `core/lib/themes.ts`) | `core/lib/themes.ts:29`, `ST/SettingsAppearance.vue:128-141` | `theme::all` (SPEC-04 mục 1.5) | Radio (swatch) | = | = | S:theme-grid x 22 |
| SET-029 | Appearance: PaletteMini hiển thị mẫu màu trong thẻ | `ST/PaletteMini.vue` (36 dòng) | `theme` | none | = | = | S:palette-mini |
| SET-030 | Custom theme builder: chọn seed màu, tạo palette, reset, "bắt đầu từ palette có sẵn" | `ST/CustomThemeBuilder.vue:41,119,123,128,129` | `theme::custom` (port `customTheme`, test 17) | ColorPicker + Radio | = | = | G:customTheme S:custom-theme E:settings-custom-theme |
| SET-031 | Custom theme: kiểm tương phản, chặn cặp màu không đạt | SPEC-04 mục 1.7 (`themes.test.ts`) | `theme::contrast` | Banner | = | = | G:contrast (24 tập resolved = 9 tập next + 15 cũ, đơn vị test contrast; khác 22 theme chọn được; + 100 seed) |
| SET-032 | Random palette: đổi ngẫu nhiên, giữ (hold), chọn từ lịch sử, bỏ | `ST/RandomPaletteBar.vue:24,28,43,49` | `theme::random` | Button + Radio | = | = | G:randomPalette E:settings-random-palette |
| SET-033 | Appearance: stars (sao tĩnh Galaxy), starsPanels, starsFx; **bỏ lottie**, sao vẽ tĩnh, dừng khi ẩn (C4) | `ST/index.ts:123-125,239` | `theme` | Switch | = | = | E:settings-stars |
| SET-034 | Appearance: font UI, font code, size code, zoom ứng dụng, mật độ, motion (Full / Reduced / Off theo OS), xoá terminal | `ST/index.ts:127-130,236-240` | `i18n` / fonts (SPEC-04 mục 2) | FontPicker, Slider, Segmented | font bundle ~20 họ OFL (C5) | = | E:settings-font Q:SET-04 |
| SET-035 | Appearance: stepper tăng / giảm / đặt lại cho mỗi hàng số | `ST/SettingsAppearance.vue:129,137,141` | UI only | Stepper | = | = | E:settings-stepper |
| SET-036 | Appearance: footerSys (số RAM / CPU dưới chân) | `ST/index.ts:126` | prefs | Switch | = | = | E:settings-footer-sys |

### c. workspace (editor), notify, reminders, integrations, data, access, about

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| SET-040 | Workspace: tự lưu, minimap, dim, shell, shellDone, compactAuto, clickMenu, menuToast, agentShim | `ST/index.ts:137-145` | prefs | Switch, Select | = | = | E:settings-workspace |
| SET-041 | Workspace: fileIcons, dust, secretGuard (bật / tắt), savedPrompts (đi tới trang Prompts), phím tắt (đi tới Shortcuts) | `ST/index.ts:131-135` | prefs | Switch | = | = | E:settings-workspace-links |
| SET-042 | Notify: bật thông báo, loại thông báo (waiting, done, stuck, loop, context, limit) mỗi loại có công tắc trong app + ngoài OS, bảng `role=table` | `ST/index.ts:95-101`, `ST/SettingsNotify.vue:142-151` | prefs | Table + Switch | thông báo Windows (SPEC-05) | `UNUserNotificationCenter` (SPEC-06) | S:notify E:settings-notify |
| SET-043 | Notify: nút thử toast (`testToast`) | `ST/SettingsNotify.vue:111` | `ui-api` toast | Button | = | = | E:settings-notify-test |
| SET-044 | Notify: âm thanh, giờ yên tĩnh (quiet), idle, clash, ngưỡng context, budget, break, stuck | `ST/index.ts:147-160,182-186` | prefs | Switch, Slider, Select | = | = | E:settings-notify-rules |
| SET-045 | Notify: lỗi cấu hình hiện `role=alert` | `ST/SettingsNotify.vue:107` | UI only | Banner | = | = | E:settings-notify-alert |
| SET-046 | Reminders (nghỉ, nhắc): bật / tắt, khoảng thời gian | `ST/SettingsReminders.vue` (82 dòng, chưa kiểm dòng) | prefs | Slider, Switch | = | = | E:settings-reminders |
| SET-047 | Integrations: GitHub accounts: danh sách, đặt mặc định, xoá, thêm token, mở trang tạo token, lỗi | `ST/GitHubAccountsSettings.vue:90,97,119,126,128` | `ui-api::git` github (7 kênh) + keychain `HostUi` | ListRow + Input | Credential Manager | Keychain | E:settings-github; token không lộ ra log |
| SET-048 | Integrations: statusLine, run (SDK), xmlPreview (gắn từ P9), capture | `ST/index.ts:188-193`, `ST/SettingsIntegrations.vue:55` | prefs + `ui-api` | Button | = | = | E:settings-integrations |
| SET-049 | Integrations: sao chép đoạn cấu hình (snippet) vào clipboard | `ST/SettingsIntegrations.vue:55` | clipboard | Button | = | = | E:settings-integrations-copy |
| SET-050 | Capture settings: thư mục lưu ảnh chụp, chọn, về mặc định, lỗi | `ST/CaptureSettings.vue:55,59,67,72,87` | `ui-api` capture | Button | `HostUi::pick` | `NSOpenPanel` | E:settings-capture |
| SET-051 | Data: Backup: xuất file, chọn file nhập, tiến độ, lỗi, thông báo xong; đọc `localStorage` qua kênh `backup.readLocal` đổi thành prefs Rust | `ST/BackupSettings.vue:103,108,116,120,124`, `ST/../lib/backup.ts` | `ui-api::backup` (4 kênh) | Button | = | = | E:settings-backup; test migrate |
| SET-052 | Data: Agent data (CLI data của Claude / Codex): đo dung lượng, huỷ đo, chọn nhóm, dọn, hoàn tác | `ST/AgentDataSettings.vue:158,166,170,191,216,238,254` | `ui-api::agent_data` (9 kênh, nhóm P11) | Table + Checkbox | = | = | S:agent-data E:settings-agent-data |
| SET-053 | Data: disk map settings và disk badge (đi tới P11) | `ST/index.ts:208,209`, `DK/SettingsDiskMap.vue` | xem P11 | Switch | = | = | xem DSK-070 |
| SET-054 | Access: dữ liệu nhạy cảm (sensitive), toàn quyền (fullAccess), quên các quyền đã cấp (`forgetGrants`) | `ST/index.ts:202-204`, `ST/SettingsAccess.vue:47` | prefs + `ui-api` grants | Switch + Button | = | = | E:settings-access |
| SET-054a | Access: rule editor Sensitive watch (`SensitiveSettings.vue`): bật / tắt từng nhóm rule (`SENSITIVE_GROUPS`), thêm / xoá glob riêng (max `MAX_SENSITIVE_GLOBS`, báo khi chạm limit), danh sách ignore theo project (namespace i18n `sensitive.*`, 55 key; R1C S4) | `monitor/components/SensitiveSettings.vue`, `ST/SettingsAccess.vue:47` | `core-vm::sensitive` (rule, glob, ignore) + prefs | Switch, ListRow, TextField | = | = | G:sensitiveRules E:settings-access-sensitive |
| SET-055 | About: phiên bản, liên kết, nút kiểm bản mới (xem UPD) | `ST/SettingsAbout.vue:49`, `ST/index.ts:211` | `update` | Button | = | = | E:settings-about |
| SET-056 | Bug report: lưu báo cáo (log lỗi đã che secret), nhắc báo lỗi | `ST/BugReportSettings.vue:81,126`, `ST/../lib/bugReport.ts`, `lib/errorLog.ts` | `settings::bug_report` + `core-vm::secret`; handler crash + nhắc báo lỗi (`useBugReportPrompts`, `App.vue:77`) chạy ở host-core từ P3 / P4.0 (SVC-013), P10 chỉ làm UI trang | Button + Textarea | = | = | G:bugReport E:settings-bug-report; không lộ secret |
| SET-057 | Setup checklist (chip + danh sách): ẩn / hiện chip, bật hook từng bước, tắt hook | `ST/SetupChecklist.vue:49,50,78,95`, `ST/../lib/setupChecklist.ts` | `settings::setup` | Stepper wizard + Chip | = | = | G:setupChecklist S:setup E:settings-setup |
| SET-058 | Quick setup (lần mở đầu): chọn cài hook, theme, ngôn ngữ; vị trí file chưa kiểm | inventory `04` mục 6 (`QuickSetup.vue`, chưa kiểm) | `settings::setup` | Stepper wizard | = | = | E:onboarding-quick-setup |
| SET-059 | Onboarding tour (spotlight): Esc, bước trước / sau, hoàn tất, lưu trạng thái; thẻ tip phụ `role=complementary` | `ST/OnboardingTour.vue:229,240,265,289,296,310,317,328`, `ST/../lib/tour.ts`, `onboardingGate.ts` | `settings::tour` | Spotlight overlay (mới, đề xuất thêm vào Kit) | overlay cửa sổ con | `.popover` + mask | S:tour E:onboarding-tour Q:SET-10 |
| SET-060 | Tour định vị theo test id (không theo selector CSS) | `ST/../lib/tour.ts` (52 dòng) | `settings::tour` + E2E registry | none | = | = | G:tour |

### d. Telegram

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| TEL-001 | TelegramToggle trên header / Settings: switch bật báo cáo; dừng nhận (`stopReceiving`) | `TG/TelegramToggle.vue:51,60,79` | `telegram::toggle` (`TG/../stores/telegram.ts`); `ui-api::telegram` | Switch | = | = | S:telegram-toggle E:telegram-toggle |
| TEL-002 | TelegramSettings: 3 tab (connect, topics, receive), danh sách việc thiết lập (bot, group, topics, paired, receiving) tự tick | `TG/TelegramSettings.vue:754-758,788` | `telegram::checklist` | Tabs + Stepper wizard | = | = | G:telegram S:telegram-settings E:telegram-settings |
| TEL-003 | Nhập token bot, kiểm, xoá token, đặt lại (xác nhận) | `TG/TelegramSettings.vue:841,842,844` | `ui-api::telegram` + keychain | Input + Button | Credential Manager | Keychain | E:telegram-token; token không lộ log |
| TEL-004 | Gửi tin thử (`test()`) | `TG/TelegramSettings.vue:846` | `ui-api::telegram` | Button | = | = | E:telegram-test |
| TEL-005 | Bật nhận lệnh (`receiving: true`): tin nhắn từ tài khoản đã pair vào pane, kể cả lúc agent đang làm | `TG/TelegramSettings.vue:797`, `TG/../composables/useTelegramInbound.ts` (229 dòng) | `telegram::inbound` (logic chạy ở host-core từ P4.0, dòng SVC-005 SPEC-08a; P10 chỉ làm công tắc + banner) | Switch + Banner cảnh báo | = | = | E:telegram-receive, E:telegram-paired-submit (fixture `telegram`, SPEC-09 mục 4.6); ngoại lệ #3 |
| TEL-006 | Nút trả lời `telegram_send` do agent gắn: bấm thì gõ giá trị vào pane | `useTelegramInbound.ts` (anchor chưa kiểm) | `telegram::inbound` (host-core từ P4.0, SVC-005) | none | = | = | E:telegram-button, E:telegram-send-button; ngoại lệ #4 |
| TEL-007 | Topic theo project: danh sách, tạo, mở link topic (`topicUrl`) | `TG/TelegramSettings.vue` (tab topics), `TG/../composables/useTelegramLinks.ts` | `telegram::topics` | ListRow | = | = | E:telegram-topics |
| TEL-008 | Lỗi cấu hình (`role=alert`) và nhóm nút thao tác | `TG/TelegramSettings.vue:795,839` | UI only | Banner | = | = | E:telegram-alert |
| TEL-009 | TelegramLinkDialog: liên kết pane với topic: mở Settings, thử, ngắt, quét | `TG/TelegramLinkDialog.vue:195,196,203,210,221,235,248` | `ui-api::telegram` | Dialog md | = | = | S:telegram-link E:dialog-telegram-link |
| TEL-010 | TelegramAccountScan: dò tài khoản pair, đăng xuất, chuyển sang trang phone, lỗi | `TG/TelegramAccountScan.vue:76,79,83,124` | `ui-api::telegram` | Button + QR | = | = | E:telegram-scan |
| TEL-011 | Bất biến: chỉ tin từ tài khoản đã pair mới submit vào pane | README `telegram`, docs §11an | `telegram::inbound` (host-core từ P4.0, SVC-005) | none | = | = | E:telegram-unpaired-ignored |
| TEL-012 | Chip pane <-> topic (glyph Telegram trên pane) | `features/telegram/index.ts` (`openTelegramGlyph`; anchor chưa kiểm) | `telegram` | Chip | = | = | E:telegram-glyph |
| TEL-013 | Skill / lệnh `bot-tele-send-notify`, MCP `telegram_*` giữ chạy không cần page | MCP `telegram_send`, `telegram_notify`, `telegram_receive` | `ui-api::telegram` | none | = | = | E:mcp-telegram |

### e. Remote (điện thoại)

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| REM-001 | SettingsRemote: trạng thái rỗng + nút "Kết nối điện thoại" mở wizard | `RM/SettingsRemote.vue:81,84,86` | `remote::connect` (chỉ trạng thái kết nối; `remoteSummary` đã dời về P4.0 SPEC-08a, dòng SVC-003) | Empty + Button | = | = | S:remote-settings E:remote-settings |
| REM-002 | Hero card giới thiệu + nút bắt đầu | `RM/RemoteHeroCard.vue:65` | `remote` | Banner | = | = | S:remote-hero |
| REM-003 | Danh sách điện thoại đã ghép: thu hồi từng cái, thu hồi tất cả (xác nhận) | `RM/SettingsRemote.vue:93,95,97`, `RM/RemoteDeviceRow.vue` (110 dòng; file có byte NUL nên anchor chưa kiểm) | `ui-api::remote` | ListRow + Dialog sm | `CCM_E2E_CONFIRM` | = | E:remote-revoke |
| REM-004 | Wizard kết nối: 7 bước (consent, nền tảng, cài app, USB hoặc QR, ghép, thử, xong) theo state machine `connectFlow` | `RM/../lib/connectFlow.ts:42-61`, `RM/connect/PhoneConnectWizard.vue`, `useConnectWizard.ts` (369 dòng) | `remote::connect_flow` (state machine thuần) | Stepper wizard | = | = | G:connectFlow S:remote-wizard E:remote-wizard |
| REM-005 | Bước consent: Đồng ý bật remote / Không; thử bật lại khi lỗi | `RM/connect/ConnectConsent.vue:30,31,35,41,46` | `remote::connect_flow` | Dialog sm | = | = | E:remote-consent; remote tắt mặc định |
| REM-006 | Bước cài app: mã QR cài app, "đã cài", chuyển sang relay | `RM/connect/ConnectInstallStep.vue:87,102,110` | `remote::connect_flow` | QR | = | = | E:remote-install-step |
| REM-007 | Bước USB: kết nối qua cáp (adb reverse), báo lỗi `downgrade` | `RM/connect/ConnectUsbStep.vue:33,44,57`, `RM/../lib/connectUsb.ts` | `remote::connect_usb` | Banner | = | = | G:connectUsb E:remote-usb |
| REM-008 | Bước QR: QR mã ghép, đồng hồ đếm ngược (`role=timer`), hết hạn thì tạo lại, quay lại | `RM/connect/ConnectQrStep.vue:22,30,40,50,58,66,67` | `remote::connect_flow` (`qrExpired`, `qrRenew`) | QR + Chip timer | = | = | E:remote-qr |
| REM-009 | Bước ghép: xác nhận trên máy, hết hạn, bị từ chối, thử lại | `RM/connect/ConnectPairStep.vue:23,32,38,52,68,77,93` | `remote::connect_flow` (`pairConfirming`, `pairExpired`, `pairDenied`) | QR + Banner | = | = | E:remote-pair |
| REM-010 | Bước thử + bỏ qua + chuyển sang relay | `RM/connect/ConnectTestStep.vue:37,44,57,73`, `RM/../lib/connectCheck.ts` | `remote::connect_check` | Button | = | = | G:connectCheck E:remote-test-step |
| REM-011 | Stepper hiển thị bước hiện tại | `RM/connect/ConnectStepper.vue` (31 dòng) | `remote::connect_flow` | Stepper wizard | = | = | S:remote-stepper |
| REM-012 | Link nối (ConnectLink): copy / mở liên kết cài app | `RM/connect/ConnectLink.vue` (64 dòng) | clipboard | Button | = | = | E:remote-link |
| REM-013 | RemotePairPanel: bắt đầu / huỷ ghép, QR | `RM/RemotePairPanel.vue:104,107,118,128,129` | `ui-api::remote` | QR + Button | = | = | E:remote-pair-panel |
| REM-014 | Thẻ cài app (InstallCard): QR, chọn thư mục APK, dùng gợi ý, xoá, ẩn / hiện QR, sang relay | `RM/RemoteInstallCard.vue:163,185,202,205,209,222,228,229`, `RM/../lib/remoteInstall.ts` | `remote::install` | Card + QR | `HostUi::pick` | `NSOpenPanel` | G:remoteInstall E:remote-install-card |
| REM-015 | Relay setup: mở liên kết, huỷ, sao chép, cập nhật worker, hỏi trước khi đổi | `RM/RemoteRelaySetup.vue:74,80,99,111,127,133,136` | `ui-api::remote` (relay Cloudflare, `apps/relay`) | Stepper + Button | = | = | S:remote-relay E:remote-relay |
| REM-016 | Push setup: chọn file Firebase (`google-services`, service account), xoá, mở Firebase console, gửi thử | `RM/RemotePushSetup.vue:59,80,82,93,106,110,123`, `RM/../lib/remotePush.ts` | `ui-api::remote` push | Button | `HostUi::pick` | `NSOpenPanel` | E:remote-push-setup; ngoại lệ #8 |
| REM-017 | Chuông push theo thiết bị: bật / tắt từng loại | `RM/RemotePushBell.vue:63,71,85,92` | `remote::push` | Switch | = | = | E:remote-push-bell |
| REM-018 | PhoneSettings (thông báo phone): ntfy topic, tạo, sao chép, QR, xoá, gửi thử, liên kết store | `RM/PhoneSettings.vue:138,141,165,172,175,181,195,196` | `ui-api::remote` phone (3 kênh) | Input + QR | = | = | S:phone-settings E:remote-phone-settings |
| REM-019 | Guard: danh sách IP / thiết bị bị chặn, bỏ chặn từng cái hoặc tất cả (xác nhận) | `RM/RemoteGuardBlocked.vue:93,100,102,104,105`, `RM/../lib/remoteGuard.ts` | `remote::guard` | ListRow + Dialog sm | = | = | G:remoteGuard E:remote-guard |
| REM-020 | Guard trust: danh sách rule tin cậy, xoá từng rule | `RM/RemoteGuardTrust.vue:35,40,59` | `remote::guard` | ListRow | = | = | E:remote-trust |
| REM-021 | Access log (nhật ký truy cập): danh sách, làm mới | `RM/RemoteAccessLog.vue:29,48`, `RM/RemoteLogList.vue` | `ui-api::remote` | ListRow | = | = | S:remote-log E:remote-access-log |
| REM-022 | Advanced gập / mở: cổng, tuỳ chọn mạng | `RM/RemoteAdvanced.vue:61` | prefs | Accordion | = | = | E:remote-advanced |
| REM-023 | Phone chip trên pane (có điện thoại đang xem pane này) | `RM/RemotePhoneChip.vue:21` | `derive::phone_chip` (P4, SPEC-08a) + `remote::connect` | Chip | = | = | S:phone-chip E:remote-chip |
| REM-024 | Gửi clipboard sang điện thoại (`useClipToPhone`) | `RM/../composables/useClipToPhone.ts`, `lib/remoteClip.ts` | `ui-api::remote` | Button | = | = | E:remote-clip |
| REM-025 | Menu "mở trên điện thoại" ở mục / pane (`remoteMenu`) | `RM/../lib/remoteMenu.ts` (45 dòng) | `remote::menu` | Menu | = | = | G:remoteMenu |
| REM-026 | Giữ thức khi có phone kết nối (`useRemoteAwake`) | `RM/../composables/useRemoteAwake.ts` | `ui-api::power` | none | = | = | U:awake link |
| REM-027 | Điều khiển từ xa: tắt mặc định; điện thoại ghép được mở / đóng pane, gõ, sửa file, git; secret không rời máy | README `remote`, docs §11au | host-core (P1) | none | = | = | `qa-remote.mjs`, E:remote-host-real (host thật, điện thoại giả; Y8); ngoại lệ #7 |
| REM-028 | Push chứa agent, session, project, câu hỏi (che secret, cắt 120 ký tự, tối đa 3 nhãn lựa chọn 24 ký tự) | docs `remote-integration.md` §7.6, `RM/../lib/remotePush.ts` | host-core | none | = | = | `qa-remote.mjs`, E:remote-host-real (push 3 nhãn masked); ngoại lệ #8 |
| REM-029 | Pairing giữ nguyên sau khi đổi UI (migrate prefs, khoá, relay) | SPEC-10 (chưa viết) | host-core + prefs | none | = | = | E:remote-migrate Q:REM-12 |

### f. Accounts, Extensions, Update, Shortcuts

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| ACCT-001 | PageAccounts: nhóm Claude / Codex, mỗi nhóm có "Máy này" + account thêm, nút thêm, tải lại, lỗi | `AC/PageAccounts.vue:82,85,88,96` | `accounts::view` (`AC/../lib/accountView.ts`); `ui-api::accounts` (6 kênh) | ListRow | = | = | G:accountView S:accounts E:accounts-page |
| ACCT-002 | Chọn account mặc định (radiogroup) và "Tự chọn" | `AC/PageAccounts.vue:103`, `AC/AccountRow.vue:53,57`, `AC/../lib/pickAccount.ts` | `accounts::pick` | Radio | = | = | G:pickAccount E:accounts-pick |
| ACCT-003 | Xoá account có xác nhận (alertdialog) | `AC/PageAccounts.vue:124,127,128` | `ui-api::accounts` | Dialog sm | = | = | E:accounts-remove |
| ACCT-004 | Đăng nhập lại (relogin), menu thêm, chuột phải | `AC/AccountRow.vue:49,86,98`, `AC/AccountMenu.vue` | `accounts` | ContextMenu | = | = | E:accounts-relogin |
| ACCT-005 | Chip hết hạn đăng nhập (ExpiryChip) | `AC/ExpiryChip.vue`, `AC/../lib/loginExpiry.ts` | `accounts::expiry` | Chip | = | = | G:loginExpiry |
| ACCT-006 | FooterAccountChip: chỉ khi nhóm >= 2 account; menu radio đổi nhanh, "Tự chọn"; ẩn khi cửa sổ hẹp (<520) | `AC/FooterAccountChip.vue:116,123,124,134,143`, README `accounts` | `accounts::chip` | Chip + Menu | = | = | G:accountView E:accounts-chip |
| ACCT-007 | Chip nổi lên "visible" khi Tự chọn vừa đổi hoặc account >= 80% quota | `AC/../lib/accountView.ts` (`nearLimit`, `autoTarget`) | `accounts` | Chip | = | = | G:accountView |
| ACCT-008 | Chuyển account trong pane: cổng chặn (`switchGate`), mở pane đăng nhập | `AC/../composables/useSwitchAccount.ts`, `lib/switchGate.ts`, `usePaneAccount.ts` | `accounts::switch` | Dialog sm | = | = | G:switchGate E:accounts-switch |
| ACCT-009 | Lệnh palette đổi account (`useAccountCommands`) | `AC/../composables/useAccountCommands.ts` | `accounts` + `palette` | ListRow | = | = | E:palette-accounts |
| XTN-001 | ExtensionsView: lưới MCP + plugin, lọc, làm mới, mở nguồn (browse), trạng thái rỗng / lỗi | `EX/ExtensionsView.vue:131,148,154,158,167,175,182` | `extensions::view` (`EX/../lib/extensions.ts`); `ui-api::extensions` (9 kênh) | Card grid + Tabs | = | = | S:extensions E:extensions-view |
| XTN-002 | ExtensionCard: nút chính (cài / mở / đăng nhập), menu thêm, busy | `EX/ExtensionCard.vue:117,119,129,131,143,145,153` | `extensions` | Card + Menu | = | = | S:extension-card E:extensions-card |
| XTN-003 | InstallSheet: chọn phạm vi (global / project) bằng ScopeRadio, chọn plugin con, trường cấu hình ẩn / hiện, cài **chỉ sau xác nhận native** | `EX/InstallSheet.vue:154,159,171,177,216,232,233`, `EX/ScopeRadio.vue` | `ui-api::extensions` | Sheet + Radio + Checkbox | `CCM_E2E_CONFIRM` | = | S:install-sheet E:extensions-install; docs §11r |
| XTN-004 | Gỡ extension có xác nhận native | `EX/ExtensionCard.vue:143` (menu), docs §11r | `ui-api::extensions` | Dialog sm | = | = | E:extensions-remove |
| XTN-005 | AddSourceSheet: thêm nguồn (marketplace), tick plugin, header tuỳ chọn, lỗi | `EX/AddSourceSheet.vue:135,138,180,191,197,220` | `ui-api::extensions` | Sheet | = | = | E:extensions-add-source |
| XTN-006 | HooksPanel: danh sách hook Claude, bật / tắt từng hook, tải lại, lỗi | `EX/HooksPanel.vue:116,117,123,142,160`, `EX/../lib/claudeHooks.ts` | `extensions::hooks`; `ui-api` `claude_hooks` (3 kênh) | ListRow + Switch | = | = | G:claudeHooks E:extensions-hooks |
| XTN-007 | Sao chép đường dẫn skill | `EX/ExtensionsView.vue:303` | clipboard | Button icon | = | = | E:extensions-copy-path |
| XTN-008 | Brand icon (`BRAND_ICONS`) dùng trong NextQuotaBar | `EX/brandIcons.ts` (25 dòng) | none | Image | SVG -> `path` GPUI | SF / asset | S:brand-icons |
| UPD-001 | UpdateDialog: ghi chú bản mới (Markdown), thanh tiến độ tải, lỗi, đóng, nút cập nhật và khởi động lại | `UP/UpdateDialog.vue:107,112,121,132,144,153,156` | `update` (`UP/../lib/update.ts`); cargo-packager-updater (Win, C14) / Sparkle 2 (mac) | Dialog md + Markdown view + progress | NSIS updater | Sparkle | S:update E:update-dialog |
| UPD-002 | Bấm liên kết trong ghi chú: mở ngoài, chặn scheme lạ | `UP/UpdateDialog.vue:132` | `core-vm::chat` (`safeHref`) | Markdown view | = | = | G:markdown |
| UPD-003 | UpdateSettings: kiểm bản mới, mở dialog | `UP/UpdateSettings.vue:40,51` | `update::check` | Button | = | = | E:update-check |
| UPD-004 | WhatsNewDialog: danh sách bản theo phiên bản, gập / mở từng bản, mở tất cả; hiện 1 lần sau khi update | `UP/WhatsNewDialog.vue:114,119,127,130,145,163`, `UP/../lib/changelog.ts` (564 dòng dữ liệu) | `update::changelog` | Dialog lg + Accordion | = | = | S:whats-new E:update-whats-new |
| UPD-005 | Tip phím tắt (`useTipsStore`, `tipKeys`) hiện định kỳ | `UP/../stores/tips.ts`, `lib/tips.ts` | `update::tips` | Toast | = | = | G:tips |
| SKEY-001 | ShortcutsDialog: bảng phím tắt hiện hành (theo override), Esc, focus trap | `SH/ShortcutsDialog.vue:74,78,89` | `shortcuts::effective_keys` (`SH/bindings.ts:83`) | Dialog md + Kbd | `Ctrl` | `Cmd` glyph | S:shortcuts E:shortcuts-dialog |
| SKEY-002 | SettingsShortcuts: ghi phím mới (KeyCapture), đặt lại từng mục / tất cả, báo xung đột hoặc phím bị giữ chỗ | `SH/SettingsShortcuts.vue:89,101,109,110,114` | `shortcuts::set_binding` (`bindings.ts:100,134,160,168`) | KeyCapture | = | = | G:bindings E:shortcuts-rebind |
| SKEY-003 | Chord theo `KeyboardEvent.code` + modifier; `Ctrl`/`Cmd` tự đổi theo nền tảng | `SH/keys.ts:82,116` | `shortcuts::chord` | none | scancode Win | `NSEvent.keyCode` | G:keys |
| SKEY-004 | Phím mặc định workspace + toàn cục theo nền tảng | `SH/defaults.ts:7,95` | `shortcuts::defaults` | none | = | = | G:defaults |
| SKEY-005 | MRU chuyển tab (Ctrl+Tab): thứ tự theo lần dùng cuối | `SH/mru.ts:1,8,12` | `shortcuts::mru` | none | = | = | G:mru |
| SKEY-006 | macOS: mọi lệnh có phím tắt có mặt trong menu bar (C10); đổi phím cập nhật menu | `SH/bindings.ts:11,38` (`COMMANDS`, `REBINDABLE`) | `shortcuts` -> FFI Swift | Menu bar | N/A | `Commands` / `NSMenu` | E:menu-shortcuts (SPEC-06) |
| SKEY-007 | Phím tắt trong terminal không bị nuốt khi focus ở terminal (palette chord riêng) | `SH/paletteChord.ts:9` | `shortcuts` | none | = | = | E:shortcuts-terminal-focus |

## P10.2 Thứ tự làm

1. **Rust chung**: prefs đã có (P1); `core-vm::{settings, shortcuts, accounts, remote, telegram, update, extensions}` + `theme::{custom, random}`; golden từ ~25 file vitest (`customTheme`, `palettes`, `setupChecklist`, `bugReport`, `connectFlow`, `connectCheck`, `connectUsb`, `remoteGuard`, `remoteInstall`, `remoteMenu`, `accountView`, `pickAccount`, `switchGate`, `loginExpiry`, `telegram`, `bindings`, `keys`, `defaults`, `mru`, `tips`, `claudeHooks`, `extensions`...); type hoá 85 kênh (WP-02.17d); đảm bảo `settings.json` / prefs migrate.
2. **Khung Settings + tìm kiếm + registry trang** (mọi trang phụ thuộc), rồi **Shortcuts** (palette và menu mac dùng).
3. **Pages nhẹ**: general, appearance + theme (nhóm theme chạy song song, phụ thuộc token JSON SPEC-04), workspace, notify, about.
4. **Setup checklist, Quick setup, Onboarding tour** (cần test id ổn định ở P4 đến P8; làm cuối cụm Settings).
5. **Integrations, data (backup, agent data, capture), access, bug report, keep awake**.
6. **Telegram**, **Accounts**, **Extensions** (độc lập, song song).
7. **Remote** (wizard, QR, USB, relay, push, guard, log); làm cuối vì kiểm bằng điện thoại thật và `qa-remote.mjs`.
8. **Update + What's new** (cần SPEC-10: updater native).
9. Nghiệm thu: E2E `group settings`, `group remote`, `qa-remote`, QA thiết bị, test migrate pref.

Chia nửa: Win `apps/win/src/features/settings/`, mac `apps/mac/Sources/FeatureSettings/`; mac có cảnh `Settings` (Cmd+,) nên SET-001 khác Win (ghi cột); Keychain / Credential Manager qua `HostUi` (SPEC-01) nên UI không đổi.

## P10.3 Route webview tắt khi xong

| Route (SPEC-07 mục 4.6) | Tắt khi |
|---|---|
| view `extensions` | G10 (WP-08.P10.12) |
| dialog `TelegramLink`, `Update`, `WhatsNew`, `Shortcuts` | từng dialog khi WP qua cổng |
| Settings 10 trang (route `dialog:<id>`) | từng trang khi WP qua cổng; bản web Settings tắt khi cả 10 trang native (WP-08.P10.14) |
| Dialog Prompts, DeepSeek trong Settings (P8) | tắt cùng trang `workspace` / `integrations` |
| `SettingsDevices`, `RunSdkSettings`, `XmlPreviewSettings`, `SettingsDisk`, `AgentDataSettings` | tắt cùng trang chứa chúng |

## P10.4 E2E, snapshot, QA tay

E2E (`group settings`, `group remote`; fixture `seed` prefs, adb giả, điện thoại giả qua `apps/mobile` headless nếu có, chưa kiểm; nếu không có thì chỉ kiểm mặt UI + `qa-remote.mjs` chạy với host thật):

| Id | Nội dung |
|---|---|
| `settings.pages` | mở từng trang trong 10, đọc giá trị mặc định khớp bản 4.1.x; alias cũ mở đúng |
| `settings.search` | gõ "dang"/"đăng" nhảy đúng hàng và nháy |
| `settings.theme` | đổi 22 theme, custom builder, random palette; không đỏ test contrast |
| `settings.prefs-roundtrip` | đổi 190 key mẫu, khởi động lại, đọc lại đủ |
| `settings.backup` | xuất, nhập; migrate từ `localStorage` giả |
| `onboarding.tour` | tour 1 lần, Esc, hoàn tất lưu |
| `telegram.*` | token (giả), toggle, nhận lệnh từ tài khoản pair chỉ submit khi tài khoản đúng; nút `telegram_send` |
| `remote.wizard` | 7 bước với host giả; consent không bật remote nếu từ chối |
| `remote.guard`, `remote.push-setup`, `remote.relay` | UI với host giả |
| `accounts.*`, `extensions.*`, `update.*`, `shortcuts.*` | như bảng |
| `mcp.telegram` | công cụ MCP Telegram chạy |

Snapshot (L4): `settings` x 10 trang, `theme-grid` x 22 theme, `custom-theme`, `notify`, `agent-data`, `telegram-settings`, `telegram-link`, `remote-settings`, `remote-wizard` (7 bước), `remote-relay`, `phone-settings`, `accounts`, `extensions`, `install-sheet`, `update`, `whats-new`, `shortcuts`, `tour`, `setup` x 3 theme x vi / en.

QA tay `qa/settings-remote.md`:

| ID | Việc kiểm | Kỳ vọng |
|---|---|---|
| QA8B-SET-01 | Mở 10 trang Settings | giống bản 4.1.x, không chữ tràn, không cuộn ngang |
| QA8B-SET-02 | Đổi ngôn ngữ en / vi | đổi ngay mọi nơi |
| QA8B-SET-03 | Tìm "đăng nhập" / "dang nhap" | nhảy đúng hàng |
| QA8B-SET-04 | Đổi font UI, font code, zoom | áp ngay, bundle font đủ |
| QA8B-SET-05 | Đổi 22 theme | không mất tương phản, sao tĩnh Galaxy dừng khi cửa sổ ẩn |
| QA8B-SET-06 | Custom theme + random palette | kiểm tương phản chặn cặp xấu |
| QA8B-SET-07 | Backup xuất, xoá, nhập | đủ prefs |
| QA8B-SET-08 | Thông báo OS (waiting, done, limit) | đúng chuẩn Windows / macOS, nút trong toast |
| QA8B-SET-09 | Phím tắt: rebind 3 phím, xung đột | báo đúng; mac menu cập nhật |
| QA8B-SET-10 | Onboarding tour trên máy sạch | spotlight đúng chỗ; Esc |
| QA8B-REM-01 | Ghép điện thoại bằng USB | ghép được; downgrade báo đúng |
| QA8B-REM-02 | Ghép bằng QR + relay | ghép được; QR hết hạn thì tạo lại |
| QA8B-REM-03 | Push thật tới điện thoại | thông báo có nhãn lựa chọn; che secret |
| QA8B-REM-04 | Điện thoại bấm nút lựa chọn | app mở trước rồi gõ phím chuẩn (v113) |
| QA8B-REM-05 | Thu hồi điện thoại | không còn truy cập; guard ghi log |
| QA8B-REM-06 | Cập nhật app lên bản native | ghép giữ nguyên (REM-029) |
| QA8B-TEL-01 | Bot Telegram thật: gửi, nhận lệnh, nút trả lời | chỉ tài khoản pair submit được |
| QA8B-ACCT-01 | 2 account Claude, đổi bằng chip | chip đúng quy tắc 80% |
| QA8B-XTN-01 | Cài / gỡ 1 MCP | chỉ sau xác nhận native |
| QA8B-UPD-01 | Cập nhật từ Preview cũ lên mới | cài được, What's new hiện 1 lần |
| QA8B-SETALL-01 | VoiceOver / Narrator trên Settings, wizard | đọc nhãn + trạng thái (mức Narrator theo C11) |
| QA8B-SETALL-02 | Chỉ bàn phím | tab qua mọi trang, wizard, dialog |

## P10.5 Ngân sách RAM

Nhóm "Settings + Telegram + Remote" = **5 MB** (SPEC-09 mục 6.6, rất sát). Đo `perf/budget.mjs --group settings`: mở Settings, lướt 10 trang, wizard Remote tới QR, Telegram settings; chờ 2 phút; fail nếu > 6 MB. Quy tắc: chỉ mục tìm Settings dựng một lần ở Rust (~190 mục); catalog 22 theme dùng chung với nhóm khung app (40 MB), không sao chép; ảnh QR sinh theo kích thước hiển thị rồi bỏ; `changelog.ts` (564 dòng) nạp lười khi mở What's new; 8 452 chuỗi i18n không tính ở nhóm này. Rủi ro vượt ngân sách: `TelegramSettings` 1 556 dòng và wizard Remote; nếu đo vượt thì nhượng 5 MB từ mục "Dự phòng" (SPEC-09 mục 6.6).

## P10.6 Gói việc

Quy ước cột và "xong khi": như bảng WP đầu của file (R3 Z2, Z4; C31 agent tự build, C32 duyệt từng màn, C34 lệch tối đa 1 phase).

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| WP-08.P10.1 | P10 | any | `core-vm` settings, shortcuts, theme custom / random, accounts, remote, telegram, update, extensions + golden | `core-vm/src/{settings,shortcuts,accounts,remote,telegram,update,extensions}/*.rs`, `theme/{custom,random}.rs` | port ~28 module; export golden ~25 file vitest | `cargo test -p core-vm --test golden` | **Agent tự kiểm:** xanh; contrast 24 tập resolved (9 next + 15 cũ) + 100 seed; `cargo test --locked -j 4 -p core-vm` và `cargo clippy -p core-vm` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G10 qua WP-08.P10.14 | WP-02.5, WP-02.6, WP-04.1 | L |
| WP-08.P10.2 | P10 | any | Type hoá kênh P10 trong `ui-api` (30 desk của WP-02.17d + 33 của WP-02.17f + 28 shell `ccm:remote-*`) | `ui-api/src/{telegram,remote,accounts,deepseek,extensions,update,backup}/mod.rs` | struct Req/Resp từ fixture; ratchet `Legacy` giảm theo kênh còn `Legacy` của P10 | contract test | **Agent tự kiểm:** không còn `Legacy` cho P10; `cargo test --locked -j 4 -p ui-api` và `cargo clippy -p ui-api` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G10 qua WP-08.P10.14 | WP-02.17d, WP-02.17f | L |
| WP-08.P10.3 | P10 | any | Khung Settings, registry, tìm kiếm, flash, khoá trang, Preview forceWeb | `features/settings/{frame,search,registry}.rs`, `FeatureSettings/{Frame,Search,Registry}.swift` | dialog + nav + search + alias trang; bảng "Dùng bản web" | `settings-pages`, `settings-search` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `settings-pages`, `settings-search`; SET-001 đến SET-010 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.1, WP-04.8, WP-04.9 | M |
| WP-08.P10.4 | P10 | any | Pages general, workspace, notify, reminders, about | `features/settings/pages/{general,workspace,notify,reminders,about}.rs`, `FeatureSettings/Pages/*.swift` | từng trang theo bảng; mục `office`, `uiGeneration` không port | `settings-prefs-roundtrip` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `settings-prefs-roundtrip`; SET-020 đến SET-025, SET-040 đến SET-046, SET-055 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.3 | L |
| WP-08.P10.5 | P10 | any | Appearance + theme: 7 palette next + 15 theme cũ = 22 theme (4 alias), custom builder, random palette, font | `features/settings/theme/*.rs`, `FeatureSettings/Theme/*.swift` | lưới swatch; ColorPicker; random bar; font picker | `settings-theme`, snapshot `theme-grid` x 23 | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `settings-theme`, snapshot `theme-grid` x 23; SET-026 đến SET-036 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.1, WP-04.4, WP-04.9, WP-04.10 | L |
| WP-08.P10.6 | P10 | any | Integrations, data (backup, agent data, capture), access, bug report, keep awake | `features/settings/pages/{integrations,data,access}.rs`, `FeatureSettings/Pages/*.swift` | GitHub accounts + keychain; backup; agent data; bug report Mục "agent data" của trang data giữ WebSlot tới P11, đổi native ở WP-08.P11.2 và WP-08.P11.3 (kiểm ở G11), không chặn G10. | `settings-backup` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `settings-backup`; SET-047 đến SET-056 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.2, WP-08.P10.3 | L |
| WP-08.P10.7 | P10 | any | Setup checklist, Quick setup, Onboarding tour | `features/settings/{setup,tour}.rs`, `FeatureSettings/{Setup,Tour}.swift`, Kit `Spotlight` | spotlight overlay + định vị theo test id | `onboarding-tour` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `onboarding-tour`; SET-057 đến SET-060 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.3, WP-08.P8.12 | M |
| WP-08.P10.8 | P10 | any | Telegram | `features/telegram/*.rs`, `FeatureTelegram/*.swift` | settings 3 tab, toggle, link dialog, account scan, nút trả lời | `telegram-*`, `mcp-telegram` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `telegram-*`, `mcp-telegram`; TEL-001 đến TEL-013 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.1, WP-08.P10.2 | L |
| WP-08.P10.9 | P10 | any | Remote: settings, wizard, QR, USB | `features/remote/{settings,wizard}.rs`, `FeatureRemote/{Settings,Wizard}.swift` | state machine nối UI; 7 bước | `remote-wizard`, `qa-remote.mjs` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `remote-wizard`, `qa-remote.mjs`; REM-001 đến REM-013 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.1, WP-08.P10.2, WP-04.9, WP-04.10 | L |
| WP-08.P10.10 | P10 | any | Remote: relay, push, guard, access log, phone chip, install card, phone settings | `features/remote/{relay,push,guard,log,chip}.rs`, `FeatureRemote/*.swift` | các thẻ cài đặt + guard + log + chip | `remote-guard`, `remote-push-setup`, `remote-relay` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `remote-guard`, `remote-push-setup`, `remote-relay`; REM-014 đến REM-029 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.9 | L |
| WP-08.P10.11 | P10 | any | Accounts (chip footer đã làm ở P4, C26) | `features/accounts/*.rs`, `FeatureAccounts/*.swift` | page, row, menu, switch gate; chip footer / rail đã làm ở P4 (FTR-007, WP-08.P4.16), ở đây chỉ nghiệm thu lại (C26) | `accounts-*` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `accounts-*`; ACCT-001 đến ACCT-009 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.1, WP-08.P10.2, WP-08.P4.8, WP-08.P4.13 | M |
| WP-08.P10.12 | P10 | any | Extensions + hooks | `features/extensions/*.rs`, `FeatureExtensions/*.swift` | view, card, 2 sheet, hooks panel | `extensions-*` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `extensions-*`; XTN-001 đến XTN-008 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.1, WP-08.P10.2, WP-04.8, WP-04.10 | L |
| WP-08.P10.13 | P10 | any | Update, What's new, Tips, Shortcuts dialog + rebind, menu bar mac | `features/{update,shortcuts}/*.rs`, `FeatureUpdate/*.swift`, `FeatureShortcuts/*.swift` | dialog update + What's new; KeyCapture; menu mac | `update-*`, `shortcuts-*`, `menu-shortcuts` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `update-*`, `shortcuts-*`, `menu-shortcuts`; UPD-001 đến UPD-005, SKEY-001 đến SKEY-007 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G10 qua WP-08.P10.14 | WP-08.P10.1, WP-10.6, WP-10.8, WP-06.7 | M |
| WP-08.P10.14 | P10 | any | Nghiệm thu G10 | `apps/e2e-native/{settings,remote}/*`, `qa/settings-remote.md`, `baseline/settings/*` | gom E2E, snapshot, QA, `qa-remote.mjs`, test migrate, `budget.mjs --group settings`, `NATIVE_ROUTES` | `node scripts/gate.mjs G10 --part fast`; `node scripts/qa-remote.mjs`; `node scripts/e2e-coverage.mjs`; `node apps/e2e-native/perf/budget.mjs --group settings` | **Agent tự kiểm:** `node scripts/gate.mjs G10 --part fast` OK (L0, L1, L2, `parity-ids-check`, `e2e-coverage`)<br>**Cổng kiểm:** G10: parity 100%, E2E xanh 2 nền tảng, `qa-remote` xanh, pairing giữ nguyên, RAM <= 6 MB; `--part night` (E2E đầy đủ, soak) và `--part manual` (QA tay, duyệt ảnh từng màn đã gửi (C32)); kết quả lưu `docs/qa/native/gates/G10-<ngày>.md`; đóng cổng khi cả 2 nền tảng đạt | WP-08.P10.1 đến WP-08.P10.13 | M |

---
# P11. Disk + Usage + History (cổng G11)

Phạm vi: `features/disk`, `usage`, `history`, `resources`, `quota`. Ba view độc lập (`disk`, `usage`, `history`, SPEC-07 mục 4.6) và 5 dialog (`BuildClean`, `Recap`, `Resources`, `Diagnostics`, `DevTools`). **Disk treemap và sunburst port native** (C9 R3: "native hết", chart canvas trong `features/disk`, không webview); mọi phần còn lại của Disk port native. G11 là cổng cuối trước P12 nên có thêm điều kiện: ảnh đủ 22 theme, ngân sách tổng <= 250 MB (SPEC-09 mục 7).

Bất biến an toàn của Disk (docs §11at): mọi lệnh xoá đi qua dialog native xác nhận, mặc định vào Thùng rác (Recycle Bin Windows, Trash macOS); MCP `disk_propose_delete` chỉ đề xuất, chủ nhân luôn xác nhận; MCP `disk_search`, `disk_usage` chỉ đọc chỉ mục, không scan.

## P11.1 Ma trận parity

Rust chung cho P11: `core-vm::derive::usage` (đã có B1: `aggregate`, `cost`), `core-vm::derive::recap` (đã có B1: `recap`, `tool_timeline`), `core-vm::derive::header` (đã có: `worst_limit`, `limit_risk`), `core-vm::history` (mới: `heatmap`, `toolStats`, `resumeAction`, `away`), `core-vm::quota` (mới: port `quota/forecast.ts`), `core-vm::disk` (mới: sắp xếp, nhóm, `topSlices` cho treemap, `formatSize`, `diskClean`, `diskApps`, `diskMove`, `organize`, `diskSnap`, `buildClean`, dupes `model`), `core-vm::resources` (mới: `resources`, `devTools`, `devServer`). `ui-api` domain: `disk` (shell `disk_map` 19, `disk_move` 10, `disk_organize` 8, `disk_clean` 6, `disk_apps` 5, `disk_ram` 2 + desk `disk` 5 = 55 kênh), `agent_data` (9), `resources` (1), `sys_sample` (1), `history` / prompt search (qua monitor stream, `connection.cancelPromptSearch`), `prefs`.

### a. Disk

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| DSK-001 | DiskView khung: thanh scan, tab công cụ, vùng nội dung; lỗi (`role=alert`) và trạng thái rỗng | `DK/DiskView.vue:117,165` | `disk::view`; `ui-api::disk` | Tabs + Empty + Error | = | = | S:disk-view E:disk-view |
| DSK-002 | Breadcrumb thư mục: lên 1 cấp, bấm từng cấp | `DK/DiskView.vue:138,150` | `disk::nav` (`DK/../composables/useDiskSizes.ts`) | Breadcrumb (Button) | đường dẫn `\` + ổ đĩa | `/` + volume | E:disk-nav |
| DSK-003 | Tải lại thư mục | `DK/DiskView.vue:157` | `ui-api::disk` | Button | = | = | E:disk-reload |
| DSK-004 | DiskScanBar: chọn ổ (root) cần quét, scan đầy đủ, scan nhanh | `DK/DiskScanBar.vue:22,30,40,43` | `ui-api::disk` (`disk_map`) | Checkbox + Button | volume Win, quyền | volume macOS, Full Disk Access (chưa kiểm hướng dẫn) | E:disk-scan |
| DSK-005 | Scan đang chạy: tiến độ, tạm dừng, tiếp tục, huỷ | `DK/DiskScanBar.vue:46,48,49` | `ui-api::disk` | Loading + Button | = | = | E:disk-scan-pause |
| DSK-006 | DiskTree: danh sách thư mục / file theo dung lượng, cột sắp xếp (đổi chiều), "top" mở rộng, chọn tất cả | `DK/DiskTree.vue:142,144,149,152,161` | `disk::tree` (`DK/../stores/diskSnap.ts`) | Tree ảo hoá | = | = | G:diskTree S:disk-tree E:disk-tree |
| DSK-007 | Hàng có thanh dung lượng, phần trăm theo cha, màu theo nhóm loại (`GROUP_VAR`) | `DK/DiskTree.vue`, `DK/../lib/diskMap.ts` (432 dòng, `formatSize`) | `disk::format`, `disk::group` | Chart nhỏ (bar) | = | = | G:diskMap |
| DSK-008 | Chọn nhiều (click, Ctrl/Cmd+click, Shift+click) | `DK/DiskResults.vue:106` (`rowClick`) | `disk::selection` | ListRow | = | = | E:disk-select |
| DSK-009 | Chuột phải trên hàng: mở trong Explorer / Finder, sao chép đường dẫn, đưa vào danh sách xoá | `DK/DiskResults.vue:108` (`onContext`) | `ui-api::disk` | ContextMenu | Explorer | Finder | E:disk-context |
| DSK-010 | DiskSearch: tìm theo tên + lọc kích thước min / max, loại, ngày; đặt lại | `DK/DiskSearch.vue:79,108,112,114,130,135` | `disk::search` (index Rust `core-disk`; MCP `disk_search` dùng chung) | SearchInput + Input số | = | = | G:diskSearch S:disk-search E:disk-search |
| DSK-011 | DiskResults: `role=listbox`, `option`, chọn tất cả, ảo hoá hàng chục nghìn kết quả | `DK/DiskResults.vue:85,91,100` | `disk::results` | Tree ảo hoá | = | = | E:disk-results Q:DSK-12 |
| DSK-012 | DiskActions: thanh thao tác nổi khi có chọn: bỏ chọn, xoá vào Thùng rác, xoá vĩnh viễn, chi tiết báo cáo, đóng báo cáo | `DK/DiskActions.vue:23,29,30,33,37,43,47` | `ui-api::disk` (`disk_clean`) | Banner + Button (danger) | Recycle Bin (`SHFileOperation`) | `NSWorkspace.recycle` | E:disk-actions; xác nhận native; docs §11at |
| DSK-013 | Xoá vĩnh viễn luôn có xác nhận riêng, nêu số file + dung lượng | `DK/DiskActions.vue:33` (`run(true)`; ngữ nghĩa `true` chưa kiểm) | `ui-api::disk` | Dialog sm (danger) | `CCM_E2E_CONFIRM` | = | E:disk-permanent-confirm |
| DSK-014 | DiskHistory: lịch sử snapshot dung lượng, so sánh 2 lần quét | `DK/DiskHistory.vue` (34 dòng), `DK/../stores/diskSnap.ts`, `lib/diskSnap.ts` | `disk::snap` | Chart nhỏ (line) + ListRow | = | = | G:diskSnap E:disk-history |
| DSK-015 | DiskTip: tooltip dung lượng khi rê (treemap native cũng dùng) | `DK/DiskTip.vue:18` | UI only | Tooltip | = | = | S:disk-tip |
| DSK-016 | DiskVolumeRow: thanh dung lượng ổ (`role=meter`) | `DK/DiskVolumeRow.vue:22` | `disk::volume` | Chart nhỏ (gauge) | = | = | S:disk-volume |
| DSK-017 | DiskBadge trên header: popover ổ đĩa, làm mới, mở thư mục ổ, mở Disk, Esc, ngưỡng cảnh báo đầy | `DK/DiskBadge.vue:125,128,132,135,147,153,166` | `disk::volume` | Chip + Popover | = | = | S:disk-badge E:disk-badge |
| DSK-018 | Settings > Data > Disk: bật badge, ngưỡng, thư mục quét | `DK/DiskSettings.vue`, `DK/SettingsDiskMap.vue` (94 dòng), `DK/SettingsDisk.vue` | prefs | Switch, Input | = | = | E:settings-disk |

### b. Disk: clean, build clean, organize, dupes, apps, RAM, move

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| DSK-030 | Tab Dọn dẹp: nhóm rác (cache dev, node_modules cũ, build, log), thư mục dự án tuỳ chọn, số ngày không dùng | `DK/clean/DiskClean.vue:165,169,176,184,191`, `DK/../lib/diskClean.ts` (163 dòng) | `disk::clean` | Tabs + Accordion | = | = | G:diskClean S:disk-clean E:disk-clean |
| DSK-031 | Thêm / xoá thư mục dự án để quét; huỷ quét | `DK/clean/DiskClean.vue:169,175,191` | `ui-api::disk` | Button | `HostUi::pick` | `NSOpenPanel` | E:disk-clean-folders |
| DSK-032 | Dọn 1 chạm (CleanOneTap): danh sách nhóm đề xuất, tick, chạy, đóng | `DK/clean/CleanOneTap.vue:30,34,48,57,16` | `disk::clean` | Dialog md + Checkbox | = | = | S:clean-onetap E:disk-clean-onetap |
| DSK-033 | CleanGroup: tick cả nhóm, đo lại dung lượng nhóm (measure), busy | `DK/clean/CleanGroup.vue:33,39,45` | `ui-api::disk` | Accordion + Checkbox | = | = | E:disk-clean-group |
| DSK-034 | CleanRow: tick, sao chép đường dẫn, lệnh dọn thay thế (`command`), di chuyển, mở thư mục, dọn Thùng rác | `DK/clean/CleanRow.vue:61,90,100,104,107,111` | `disk::clean` | ListRow | = | = | E:disk-clean-row |
| DSK-035 | BuildCleanDialog: đo dung lượng build của từng dự án đã biết (Gradle, Flutter, Xcode...), dọn, huỷ build đang đo | `DK/BuildCleanDialog.vue:173,178,188,191,198,201`, `DK/../lib/buildClean.ts` | `ui-api::run` build_clean (3 kênh); `disk::build_clean` | Dialog lg + Checkbox | = | = | G:buildClean S:build-clean E:dialog-build-clean |
| DSK-036 | Tab Dọn Downloads (Organize): chọn nguồn (Downloads, Desktop, thư mục tuỳ chọn; `radiogroup`), xoá nguồn | `DK/organize/OrganizeTab.vue:41,50,56,60,67-69` | `disk::organize` (`DK/../lib/organize.ts`) | Radio + Button | = | = | G:organize S:organize E:disk-organize |
| DSK-037 | Rules sắp xếp theo đuôi file: thêm, sửa, xoá, lưu (hiện "đã lưu") | `DK/organize/OrganizeRules.vue:63,66,67,71,72` | `disk::organize` | Input + Button | = | = | G:organize E:disk-organize-rules |
| DSK-038 | Junk: quét file rác, tick, xoá | `DK/organize/OrganizeJunk.vue:28,31,35,41` | `ui-api::disk` (`disk_organize`) | ListRow + Checkbox | = | = | E:disk-organize-junk |
| DSK-039 | History organize: danh sách lần dọn, hoàn tác từng lần, báo kết quả hoàn tác | `DK/organize/OrganizeHistory.vue:23,31,47` | `ui-api::disk` | ListRow | = | = | E:disk-organize-undo |
| DSK-040 | Tab File trùng: bắt đầu, tạm dừng, tiếp tục, huỷ; tiến độ; lỗi | `DK/dupes/DiskDupes.vue:60,64,65,66,72,87,92` | `disk::dupes` (`DK/dupes/model.ts`, 142 dòng) | Button + Loading | = | = | G:dupes S:disk-dupes E:disk-dupes |
| DSK-041 | DupeList: nhóm trùng, mở rộng nhóm, chọn file giữ lại (radio), mở file | `DK/dupes/DupeList.vue:85,93,96,98,114,126` | `disk::dupes` | ListRow + Radio | = | = | G:dupes E:disk-dupes-keep |
| DSK-042 | Xoá các bản trùng không giữ: luôn xác nhận native, Thùng rác | `DK/dupes/DupeList.vue` + `DK/DiskActions.vue:30` | `ui-api::disk` | Dialog sm | = | = | E:disk-dupes-delete; docs §11at |
| DSK-043 | Tab Apps: danh sách ứng dụng đã cài kèm dung lượng, tải lại, mở Settings | `DK/apps/DiskApps.vue:42,45,50,72`, `DK/../lib/diskApps.ts` | `disk::apps`; `ui-api::disk` (`disk_apps` 5 kênh) | ListRow | Registry + Program Files | `/Applications` + `~/Applications` | G:diskApps S:disk-apps E:disk-apps |
| DSK-044 | AppRow: xem phần còn sót (leftovers), gỡ app | `DK/apps/AppRow.vue:36,47` | `ui-api::disk` | ListRow + Button | gỡ qua uninstaller | kéo vào Thùng rác | E:disk-apps-row |
| DSK-045 | AppLeftovers: tick file còn sót, mở thư mục, xoá, lỗi từng file | `DK/apps/AppLeftovers.vue:21,29,35,42,49,50,52` | `ui-api::disk` | Dialog md + Checkbox | = | = | E:disk-apps-leftovers; xác nhận native |
| DSK-046 | Tab RAM: tiến độ giải phóng, thông báo, lỗi | `DK/ram/DiskRam.vue:62,76,89`, `DK/../stores/diskRam.ts` | `ui-api::disk` (`disk_ram` 2 kênh) | Loading + Banner | `EmptyWorkingSet` (chưa kiểm) | `purge` bị hạn chế, chưa kiểm (Q11.3) | E:disk-ram |
| DSK-047 | Tab Move: chọn thư mục, danh sách ứng viên, mở thư mục, chế độ (radiogroup), phục hồi / hoàn tất lần di chuyển dở | `DK/move/DiskMove.vue:44,49,55,58,77,85,97` | `disk::move` (`DK/../lib/diskMove.ts`); `ui-api::disk` (`disk_move` 10 kênh) | Button + Radio | symlink / junction | symlink | G:diskMove S:disk-move E:disk-move |
| DSK-048 | Move giữa ổ: cầu nối (junction / symlink) để app cũ không vỡ; phục hồi khi mất điện giữa chừng | `DK/move/DiskMove.vue:55,58` (`recover`) | `disk::move` | Banner | junction cần quyền | symlink | E:disk-move-recover |
| DSK-049 | Dung lượng thư mục dự án hiện cạnh tên project trong Workspace (`useProjectDisk`) | `features/disk/composables/useDiskSizes.ts:177`, `features/disk/index.ts` | `disk::sizes` | Chip | = | = | E:disk-project-size |
| DSK-050 | Mọi tab nhớ trạng thái bộ lọc khi chuyển tab; không scan lại khi quay lại | `DK/../stores/disk.ts` (43 dòng), `stores/diskMap.ts` (485 dòng) | `disk::view` | none | = | = | U:state keep |

### c. Disk: treemap, sunburst (port native, C9)

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| DSK-060 | Treemap: ô theo dung lượng, màu theo nhóm (token theme); bấm mở thư mục, Ctrl/Cmd+click chọn, nạp thêm khi cần | `DK/DiskTreemap.vue:81,101`, `DK/../lib/treemap.ts` (89 dòng) | `core-vm::disk::treemap` (layout squarified từ `disk::top_slices`, cắt max 2 000 mục) | Chart native `DiskTreemap` (canvas + hit-test, C9) | = | = | S:disk-treemap E:disk-treemap-click G:treemap |
| DSK-061 | Sunburst: vòng theo cấp thư mục, bấm đào sâu, tâm là thư mục hiện tại | `DK/DiskSunburst.vue:82,119`, `DK/../lib/sunburst.ts` (65 dòng) | `core-vm::disk::sunburst` (góc + bán kính từ `disk::top_slices`) | Chart native `DiskSunburst` (canvas + hit-test, C9) | = | = | S:disk-sunburst E:disk-sunburst-click G:sunburst |
| DSK-062 | Dữ liệu vào từ `core-vm::disk` (không còn `ccm:embed-props-changed` / `embed-intent`); chọn, mở thư mục, nạp thêm đi thẳng vào state Disk | `DK/DiskTreemap.vue`, `DK/DiskSunburst.vue` | `disk::top_slices` + `disk::view` | Chart native | = | = | E:disk-treemap-data |
| DSK-063 | Đổi theme / locale vẽ lại ngay từ token theme (22 theme), không qua `ccm:prefs-changed` | token theme (SPEC-04) | prefs | Chart native | = | = | E:disk-treemap-theme |
| DSK-064 | Ẩn view Disk rồi mở lại không mất vị trí (giữ chọn, đường dẫn, mức đào sâu trong state Rust; không có vòng đời webview) | `stores/diskMap.ts` | `disk::view` | Chart native | = | = | E:disk-treemap-lifecycle |
| DSK-065 | Chuyển giữa danh sách native và treemap / sunburst giữ nguyên chọn, đường dẫn hiện tại | `DK/DiskView.vue` + `stores/diskMap.ts` | `disk::view` | Segmented | = | = | E:disk-view-switch |

## P11.1d Usage

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| USG-001 | UsageView khung: chọn khoảng thời gian, chỉ số (chi phí, token), chip lọc project có nút bỏ | `USG/UsageView.vue:77,113` | `derive::usage::aggregate` (`USG/../stores/usage.ts:41-122`) | Segmented + Chip | = | = | G:usage S:usage E:usage-view |
| USG-002 | UsageHero: tổng chi phí / token kỳ chọn, so kỳ trước, menu chọn khoảng (`listbox`), bỏ chọn ngày | `USG/UsageHero.vue:82,114` | `derive::usage` | Menu + Chart nhỏ | = | = | S:usage-hero E:usage-hero |
| USG-003 | Bảng số liệu ẩn / hiện thay biểu đồ (a11y và so sánh) | `USG/UsageHero.vue:143` | UI only | Button + Table | = | = | E:usage-table |
| USG-004 | Bật / tắt từng series (model) trong biểu đồ | `USG/UsageHero.vue:151,159` | `derive::usage` | Chip toggle | = | = | E:usage-series |
| USG-005 | UsageDailyChart: cột theo ngày, `role=img` có nhãn, phím mũi tên đổi ngày, bấm chọn ngày | `USG/UsageDailyChart.vue:149,154,193,283` | `derive::usage` | Chart nhỏ (bar) | = | = | S:usage-daily E:usage-daily |
| USG-006 | Tooltip cột / hàng ngày (`role=status`), ngày chọn lọc các phần dưới | `USG/UsageDailyChart.vue:243` | `derive::usage` | Tooltip | = | = | E:usage-daily-tip |
| USG-007 | UsageModels: phân bổ theo model, màu theo model | `USG/UsageModels.vue` (51 dòng) | `derive::usage` (`cost` `packages/shared/src/pricing.ts`) | Chart nhỏ | = | = | G:usage S:usage-models |
| USG-008 | Không bịa số: model không có giá thì hiện "chưa có giá", không tính chi phí | `packages/shared/src/pricing.ts`, hard rule CLAUDE.md | `derive::usage::cost` -> `Option` | Badge | = | = | G:pricing |
| USG-009 | UsageProjects + UsageRankList: xếp hạng project, bật / tắt từng project | `USG/UsageProjects.vue`, `USG/UsageRankList.vue:19,48` | `derive::usage` | ListRow | = | = | E:usage-rank |
| USG-010 | ProjectTable: bảng project có sắp xếp cột, đổi độ rộng cột (kéo, đặt lại), tìm, phân trang, chọn dòng | `USG/ProjectTable.vue:295,321,348,354,389,433` | `derive::usage` | Table + Splitter | = | = | S:project-table E:usage-project-table |
| USG-011 | ProjectPickerDialog: chọn project cho bộ lọc, tìm, phóng to / thu nhỏ, bỏ chọn | `USG/ProjectPickerDialog.vue:154,160,176,186,194,204` | `derive::usage` | Dialog lg + Checkbox | = | = | S:project-picker E:dialog-project-picker |
| USG-012 | UsageLimits + PlanLimits: % hạn mức plan (Claude, Codex), thời điểm reset, popover chi tiết, cảnh báo gần hết | `USG/UsageLimits.vue`, `USG/PlanLimits.vue:164,191,240` | `derive::header` (`worst_limit`, `limit_risk`) | Chart nhỏ (gauge) + Popover | = | = | G:headerStatus S:plan-limits E:usage-limits |
| USG-013 | Hạn mức cũ (`limitsStale`) đánh dấu stale, không hiện số như thật | `core/lib/headerStatus.ts:74` | `derive::header` | Badge | = | = | G:headerStatus |
| USG-014 | UsageInfo: popover giải thích cách tính, Esc đóng | `USG/UsageInfo.vue:30,39` | UI only | Popover | = | = | E:usage-info |
| USG-015 | Trạng thái rỗng (chưa có dữ liệu), đang tải, lỗi | `USG/UsageView.vue:113` | UI only | Empty, Loading | = | = | E:usage-states |

## P11.1e History

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| HIS-001 | HistoryView: cuộn dọc các khối (stats, heatmap, timeline, tool stats, tìm prompt, danh sách session), nút Recap | `HI/HistoryView.vue:170,192` | `history::view` | Scroll + Accordion | = | = | S:history E:history-view |
| HIS-002 | Danh sách session gần đây, nút resume (mở pane `--resume`) | `HI/HistoryView.vue:254`, `HI/../lib/resumeAction.ts` | `history::resume_action` | ListRow + Button | = | = | G:resumeAction E:history-resume |
| HIS-003 | ResumeNote: ghi chú resume có busy | `HI/ResumeNote.vue:14,15` | `history` | Button | = | = | E:history-resume-note |
| HIS-004 | HistoryStats: số tổng (session, giờ, tool) gập / mở | `HI/HistoryStats.vue:39` | `history::stats` | Accordion + Badge | = | = | S:history-stats |
| HIS-005 | HeatmapChart: lưới ngày x giờ, tooltip | `HI/HeatmapChart.vue:28`, `HI/../lib/heatmap.ts` (43 dòng) | `history::heatmap` | Chart nhỏ (heatmap) | = | = | G:heatmap S:heatmap |
| HIS-006 | TimelineChart: làn theo session, đoạn theo tool, bật giờ (`showHours`), hover đoạn, tooltip | `HI/TimelineChart.vue:146,172,214,230,237`, `HI/../lib/toolTimeline.ts` | `derive::recap::tool_timeline` | Chart nhỏ + Tooltip | = | = | G:toolTimeline S:timeline E:history-timeline |
| HIS-007 | ToolStatsCard: thống kê tool, tìm tool không dùng, mở Extensions để tắt, lỗi | `HI/ToolStatsCard.vue:93,141,151,157,158`, `HI/../lib/toolStats.ts` | `history::tool_stats` | Table + Button | = | = | G:toolStats S:tool-stats E:history-tool-stats |
| HIS-008 | PromptSearchCard: tìm prompt toàn lịch sử (gập dấu tiếng Việt), Esc huỷ tìm, kết quả `role=search`, resume từ kết quả, sao chép id | `HI/PromptSearchCard.vue:111,123,128,139,173,187,195`, `HI/../stores/promptSearch.ts` | `search::fold` + stream `connection.promptSearch` | SearchInput + ListRow | = | = | G:promptSearch S:prompt-search E:history-prompt-search |
| HIS-009 | Tìm prompt: lỗi, chưa có kết quả, đang tìm (có huỷ) | `HI/PromptSearchCard.vue:128,139,195` | UI only | Empty, Loading, Error | = | = | E:history-prompt-search-states |
| HIS-010 | AwaySummary: tóm tắt khi quay lại sau một lúc (session xong, session cần bạn), mở từng cái, bỏ qua | `HI/AwaySummary.vue:82,97`, `HI/../stores/away.ts` (119 dòng) | `history::away` | Banner + ListRow | = | = | G:away S:away E:history-away |
| HIS-011 | RecapDialog: recap ngày / tuần, chọn khoảng, sao chép, lưu CSV, lưu Markdown | `HI/RecapDialog.vue:184,188,198,257,267,274`, `HI/../lib/recap.ts` (170 dòng) | `derive::recap::recap` | Dialog lg + Segmented | `HostUi` save | `NSSavePanel` | G:recap S:recap E:dialog-recap |
| HIS-012 | Recap CSV đúng định dạng (UTF-8 BOM nếu bản web có; chưa kiểm), Markdown khớp bản web | `HI/RecapDialog.vue:267,274` | `derive::recap` | Button | = | = | G:recap (file so sánh byte) |
| HIS-013 | Recap không dựng số token khi không có dữ liệu thật | `HI/../lib/recap.ts` | `derive::recap` | none | = | = | G:recap |
| HIS-014 | Trạng thái rỗng khi chưa có lịch sử | `HI/HistoryView.vue` (template, chưa kiểm dòng) | UI only | Empty | = | = | E:history-empty |

## P11.1f Resources, DevTools, Diagnostics, port conflict, quota

| id | Mô tả hành vi | Nguồn web | Logic Rust | Widget | Win | mac | Kiểm |
|---|---|---|---|---|---|---|---|
| RES-001 | ResourcesButton trên header mở dialog, hiện số tóm tắt | `RS/ResourcesButton.vue:32` | `resources::summary` (`RS/../lib/resources.ts`) | Button + Badge | = | = | S:resources-button |
| RES-002 | ResourcesDialog: CPU / RAM / port theo session, chế độ xem (radio), làm mới theo `sys_sample` | `RS/ResourcesDialog.vue:198,214,219,231` | `resources::view`; `ui-api` `sys_sample` + `resources` | Dialog xl + Table + Segmented | `GetProcessMemoryInfo` | `proc_pid_rusage` | S:resources E:dialog-resources |
| RES-003 | Mục Port: chuyển nhanh tới port, bỏ qua xung đột (`dismissConflict`) | `RS/ResourcesDialog.vue:243,244` | `resources::ports` | ListRow + Button | = | = | E:dialog-resources-ports |
| RES-004 | Dừng các tiến trình bị bỏ quên (forgotten), có xác nhận | `RS/ResourcesDialog.vue:261` | `ui-api::resources` | Button (danger) + Dialog sm | `CCM_E2E_CONFIRM` | = | E:dialog-resources-stop |
| RES-005 | PortConflictBar: thanh báo 2 server cùng port, mở Resources tại port đó, bỏ qua | `RS/PortConflictBar.vue:24,27,28` | `resources::ports` | Banner | = | = | S:port-conflict E:resources-port-bar |
| RES-006 | Dev server detector: nhận ra Vite, Next, Flutter, Gradle... theo port và lệnh | `RS/../lib/devServer.ts` (120 dòng) | `resources::dev_server` | Chip | = | = | G:devServer |
| RES-007 | MCP `free_port`, `list_servers` dùng chung nguồn dữ liệu | MCP `mcp__orrery__free_port`, `list_servers` | host-core | none | = | = | E:mcp-ports |
| RES-008 | DevToolsDialog: 6 công cụ `jwt, base64, url, time, count, uuid` dạng tab, mũi tên đổi tab | `RS/DevToolsDialog.vue:94,107,112,121,126`; `core/lib/uiTypes.ts:27` | `resources::dev_tools` (`RS/../lib/devTools.ts`, 185 dòng) | Dialog lg + Tabs + Textarea | = | = | G:devTools S:devtools E:dialog-devtools |
| RES-009 | JWT: giải mã không gửi đi đâu, hiện cảnh báo hết hạn; base64 / url mã hoá hai chiều; time (epoch <-> ngày, múi giờ); count (ký tự, từ, dòng, byte); uuid (v4, v7, số lượng) | `RS/../lib/devTools.ts` | `resources::dev_tools` | Input + Button | = | = | G:devTools |
| RES-010 | DiagnosticsDialog: phiên bản, hệ điều hành, tình trạng kết nối serve, log lỗi che secret; làm mới, lưu file, sao chép | `RS/DiagnosticsDialog.vue:94,98,110,118,143,147,157`, `RS/../composables/useDiagnosticsReport.ts` | `core-vm::secret` + `ui-api` | Dialog lg + Button | `HostUi` save | `NSSavePanel` | S:diagnostics E:dialog-diagnostics; không lộ secret |
| RES-011 | Diagnostics native bổ sung: bảng `web.stats` (slot, route, RAM webview) theo SPEC-07 mục 6.3 | SPEC-07 mục 6.3 | `WebPool::stats` | Table | = | = | E:diagnostics-web-stats |
| RES-012 | Memory doctor (bộ chẩn đoán RAM của agent) nối từ Context sources (P8) | `RNL/memoryDoctor.ts` | `agent_tools::ctx` | Button | = | = | xem CSD-004 |
| QTA-001 | Dự báo thời điểm đầy quota: mẫu mỗi 60 s, giữ 2 giờ, cửa sổ 30 phút, cần >= 15 phút dữ liệu và tốc độ >= 0,5 %/phút mới dự báo | `QT/forecast.ts:6-10,13,27` | `core-vm::quota::forecast_full_at` | Chip + Tooltip | = | = | G:quotaForecast |
| QTA-002 | Memo dự báo theo khoá (`createForecastMemo`) để không tính lại mỗi frame | `QT/forecast.ts:43,51` | `quota::memo` | none | = | = | G:quotaForecast U:memo |
| QTA-003 | Store dự báo nối với hạn mức plan; hiện trên NextQuotaBar và PlanLimits | `QT/quotaForecast.ts:10`, `USG/PlanLimits.vue` | `quota` + `derive::header` | Chip | = | = | S:quota-bar E:quota-forecast |
| QTA-004 | Không dự báo khi dữ liệu stale hoặc thiếu mẫu; không bịa số | `QT/forecast.ts:27` (trả `null`) | `quota` | none | = | = | G:quotaForecast |

## P11.2 Thứ tự làm

1. **Rust chung**: `core-vm::{disk, history, quota, resources}` + dùng `derive::usage`, `derive::recap`, `derive::header` đã làm ở P4; golden từ ~20 file vitest (`usage`, `recap`, `toolTimeline`, `toolStats`, `heatmap`, `resumeAction`, `away`, `diskMap`, `diskClean`, `diskApps`, `diskMove`, `diskSnap`, `organize`, `buildClean`, `dupes model`, `treemap`, `sunburst`, `devTools`, `devServer`, `forecast`); type hoá 66 kênh (WP-02.17e: disk + agent data).
2. **Usage + History + Recap** (chỉ đọc, ít rủi ro, nền để tinh chỉnh widget chart nhỏ cho Disk), song song **Resources, DevTools, Diagnostics, PortConflictBar, quota**.
3. **Disk lõi** (tree, scan bar, search, results, actions, snapshot, badge): đây là phần rủi ro nhất vì xoá file; làm có `CCM_E2E_CONFIRM` ngay từ đầu.
4. **Disk công cụ**: clean + build clean, organize, dupes, apps + leftovers, RAM, move.
5. **Treemap / sunburst native** (chart canvas, logic `core-vm::disk::{treemap,sunburst}`), làm sau cùng vì cần danh sách native ổn định.
6. Nghiệm thu G11 cộng soak tổng 250 MB.

Chia nửa Win / mac: lệnh hệ điều hành đã đi qua `HostUi` / shell Rust (SPEC-01) nên 2 nửa khác ở dựng widget, Recycle Bin / Trash, RAM purge, junction / symlink, uninstall app, quyền Full Disk Access (mac).

## P11.3 Route webview tắt khi xong

| Route (SPEC-07 mục 4.6) | Tắt khi |
|---|---|
| view `usage`, `history` | G11 (WP-08.P11.8, WP-08.P11.9) |
| view `disk` (phần native) | G11 (WP-08.P11.3 đến P11.6) |
| widget `disk-treemap`, `disk-sunburst` | G11 (WP-08.P11.7), thêm vào `NATIVE_ROUTES`; không còn `keep_web` (C9) |
| dialog `BuildClean`, `Recap`, `Resources`, `Diagnostics`, `DevTools` | từng dialog khi WP qua cổng |
| Settings > Disk (`SettingsDisk`, `SettingsDiskMap`) | cùng trang `data` (P10) |

## P11.4 E2E, snapshot, QA tay

E2E (`group disk`, `group usage`, `group history`). Fixture: `fixtures/disk-tree` (chỉ mục giả 200 000 mục, có file trùng, thư mục rác, app giả), `demo-fixture.mjs` cho usage / history.

| Id | Nội dung |
|---|---|
| `disk.scan` | scan nhanh, đầy đủ, tạm dừng, huỷ trên chỉ mục giả |
| `disk.search` | tìm tên + lọc kích thước; 200 000 mục không giật (đo p95 khung) |
| `disk.actions` | chọn nhiều, xoá vào Thùng rác (`CCM_E2E_CONFIRM=ok`), huỷ xác nhận thì không xoá file nào |
| `disk.clean`, `disk.organize`, `disk.dupes`, `disk.apps`, `disk.ram`, `disk.move` | luồng chính của từng tab; move có kịch bản ngắt giữa chừng rồi recover |
| `disk.badge` | popover ổ đĩa, ngưỡng đầy |
| `disk.treemap` | mở, bấm ô mở thư mục, đóng; sunburst đào sâu; chọn giữ nguyên khi đổi view |
| `usage.*` | đổi khoảng, bật / tắt series, chọn ngày, bảng project sắp xếp + phân trang, picker |
| `history.*` | heatmap, timeline hover, tool stats, tìm prompt "dang"/"đăng", resume, away, recap CSV / MD |
| `dialog.resources`, `dialog.devtools`, `dialog.diagnostics` | mở, dữ liệu, xuất, không lộ secret |
| `mcp.disk` | `disk_search`, `disk_usage` chỉ đọc; `disk_propose_delete` luôn có dialog |

Snapshot (L4): `disk-view`, `disk-tree`, `disk-clean`, `disk-dupes`, `disk-apps`, `disk-move`, `build-clean`, `disk-treemap`, `disk-sunburst`, `usage` (hero, daily, models, project-table, plan-limits), `history` (heatmap, timeline, tool-stats, prompt-search, away), `recap`, `resources`, `devtools`, `diagnostics`, `port-conflict` **x đủ 22 theme x vi / en** (điều kiện G11: toàn bộ ảnh theme đủ).

QA tay `qa/disk-usage-history.md`:

| ID | Việc kiểm | Kỳ vọng |
|---|---|---|
| QA8B-DSK-01 | Scan ổ thật của chủ nhân | số khớp bản 4.1.x (sai lệch < 1%) |
| QA8B-DSK-02 | Xoá 1 file thử vào Thùng rác | vào Thùng rác, khôi phục được; có xác nhận |
| QA8B-DSK-03 | Hủy xác nhận xoá | không file nào bị xoá |
| QA8B-DSK-04 | Dọn 1 chạm | chỉ nhóm được tick bị dọn |
| QA8B-DSK-05 | File trùng giữ 1 bản | bản được chọn giữ còn nguyên |
| QA8B-DSK-06 | Move thư mục sang ổ khác rồi rút nguồn giữa chừng | recover đúng, không mất file |
| QA8B-DSK-07 | Gỡ app + leftovers | đúng quyền; không xoá ngoài danh sách |
| QA8B-DSK-08 | Treemap trên thư mục 100 000 file | mở < 2 s, cắt 2 000 mục, bấm đúng |
| QA8B-DSK-09 | Search 1 triệu mục | không treo UI |
| QA8B-USG-01 | Usage 90 ngày | số khớp bản web; model không có giá hiện "chưa có giá" |
| QA8B-USG-02 | Plan limits stale | đánh dấu stale rõ |
| QA8B-HIS-01 | Tìm prompt "dang" / "đăng" | cùng kết quả |
| QA8B-HIS-02 | Recap tuần CSV + MD | mở bằng Excel / editor đúng |
| QA8B-HIS-03 | Away summary sau khi khoá máy 10 phút | đúng danh sách |
| QA8B-RES-01 | Resources 6 pane terminal | CPU / RAM đúng với Task Manager / Activity Monitor |
| QA8B-RES-02 | 2 server cùng port | PortConflictBar hiện, dừng được qua dialog xác nhận |
| QA8B-RES-03 | DevTools JWT, uuid | đúng; JWT không gửi mạng |
| QA8B-DSKALL-01 | VoiceOver / Narrator trên Disk, Usage | đọc được tên hàng + dung lượng; biểu đồ có bảng thay thế |
| QA8B-DSKALL-02 | 22 theme x 2 locale | không tràn, đủ tương phản |

## P11.5 Ngân sách RAM

Nhóm "Disk + Usage + History (gồm treemap / sunburst native)" = **15 MB** (SPEC-09 mục 6.6). Đo `perf/budget.mjs --group disk`: mở Disk với chỉ mục 200 000 mục, tab Dupes 5 000 nhóm, Usage 365 ngày x 20 project, History 2 000 session; chờ 2 phút; fail nếu > 18 MB. Quy tắc: chỉ mục giữ ở `core-disk` (process `orrery-core`, không tính vào 250); UI chỉ giữ cửa sổ hàng đang hiện (ảo hoá) + id; kết quả search phân trang từ Rust; treemap chỉ nhận `topSlices` max 2 000 mục; chart Usage tính lại theo khoảng chọn, không giữ bản sao đầy đủ. Treemap / sunburst vẽ native từ tối đa 2 000 ô, không có webview nên không ghi `webview_private_mb` (C9). **G11 cũng đo tổng**: mở lần lượt toàn bộ nhóm nặng nhất (6 pane terminal + editor 20k dòng + git + Disk + Usage) rồi soak 8 giờ, tổng UI <= 250 MB (C15).

## P11.6 Gói việc

Quy ước cột và "xong khi": như bảng WP đầu của file (R3 Z2, Z4; C31 agent tự build, C32 duyệt từng màn, C34 lệch tối đa 1 phase).

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| WP-08.P11.1 | P11 | any | `core-vm` disk, history, quota, resources + golden | `core-vm/src/{disk,history,quota,resources}/*.rs`, `scripts/golden-export.mjs` | port ~20 module; `top_slices` cắt 2 000 mục `build_clean.rs` thuộc WP-08.P9.6 (C33), không port ở đây. | `cargo test -p core-vm --test golden` | **Agent tự kiểm:** xanh; `golden.lock` khớp; `cargo test --locked -j 4 -p core-vm` và `cargo clippy -p core-vm` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G11 qua WP-08.P11.12 | WP-02.6, WP-02.10, WP-08.P4.4 | L |
| WP-08.P11.2 | P11 | any | Type hoá 66 kênh disk + agent data (15 desk + 51 shell) | `ui-api/src/{disk,agent_data,resources}/mod.rs`, tests contract | struct Req/Resp; ratchet `Legacy` giảm theo kênh còn `Legacy` của P11 | contract test | **Agent tự kiểm:** không còn `Legacy` cho P11; `cargo test --locked -j 4 -p ui-api` và `cargo clippy -p ui-api` sạch<br>**Cổng kiểm:** không có cổng riêng, tính vào G11 qua WP-08.P11.12 | WP-02.17e | L |
| WP-08.P11.3 | P11 | any | Disk lõi: tree, scan bar, search, results, actions, history, badge | `features/disk/{view,tree,scan,search,results,actions,badge}.rs`, `FeatureDisk/*.swift` | list ảo hoá, thanh thao tác, xác nhận native, Recycle Bin / Trash | `disk-scan`, `disk-search`, `disk-actions` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `disk-scan`, `disk-search`, `disk-actions`; DSK-001 đến DSK-018 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.1, WP-08.P11.2, WP-04.9, WP-04.10 | L |
| WP-08.P11.4 | P11 | any | Disk clean + one-tap (BuildClean dùng bản của WP-08.P9.6) | `features/disk/{clean,build_clean}.rs`, `FeatureDisk/{Clean,BuildClean}.swift` | tab, nhóm, hàng, dialog 1 chạm, dialog build Dialog BuildClean (DSK-035) dùng bản đã làm ở WP-08.P9.6 (C33); ở đây chỉ nối từ tab Clean. | `disk-clean`, `dialog-build-clean` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `disk-clean`, `dialog-build-clean`; DSK-030 đến DSK-035 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.3, WP-08.P9.6 | L |
| WP-08.P11.5 | P11 | any | Disk organize + dupes + move | `features/disk/{organize,dupes,move}.rs`, `FeatureDisk/{Organize,Dupes,Move}.swift` | rules, junk, history; list nhóm trùng; recover move | `disk-organize`, `disk-dupes`, `disk-move` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `disk-organize`, `disk-dupes`, `disk-move`; DSK-036 đến DSK-042, DSK-047, DSK-048 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.3 | L |
| WP-08.P11.6 | P11 | any | Disk apps + leftovers + RAM | `features/disk/{apps,ram}.rs`, `FeatureDisk/{Apps,Ram}.swift` | liệt kê app theo nền tảng, gỡ, leftovers, RAM purge | `disk-apps`, `disk-ram` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `disk-apps`, `disk-ram`; DSK-043 đến DSK-046, DSK-049, DSK-050 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.3 | M |
| WP-08.P11.7 | P11 | any | Treemap / sunburst port native (C9) | `core-vm/src/disk/{treemap,sunburst}.rs`, `features/disk/map/*.rs`, `FeatureDisk/Map/*.swift` | port `treemap.ts`, `sunburst.ts` sang Rust + golden; widget chart canvas với hit-test, tooltip DiskTip, màu theo token | golden `treemap`, `sunburst` + `disk-treemap-*` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `webview-disk-*`; DSK-060 đến DSK-065 đạt; cắt max 2 000 mục; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.3 | M |
| WP-08.P11.8 | P11 | any | Usage | `features/usage/*.rs`, `FeatureUsage/*.swift` | hero, chart ngày, models, project table, rank, plan limits, picker | `usage-*` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `usage-*`; USG-001 đến USG-015 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.1, WP-04.9, WP-04.10 | L |
| WP-08.P11.9 | P11 | any | History + Recap | `features/history/*.rs`, `FeatureHistory/*.swift` | heatmap, timeline, tool stats, prompt search, away, recap + CSV / MD | `history-*`, `dialog-recap` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `history-*`, `dialog-recap`; HIS-001 đến HIS-014 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.1, WP-04.9, WP-04.10 | L |
| WP-08.P11.10 | P11 | any | Resources, DevTools, Diagnostics, PortConflictBar | `features/resources/*.rs`, `FeatureResources/*.swift` | 3 dialog + bar | `dialog-resources`, `dialog-devtools`, `dialog-diagnostics` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `dialog-resources`, `dialog-devtools`, `dialog-diagnostics`; RES-001 đến RES-012 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.1, WP-08.P11.2 | M |
| WP-08.P11.11 | P11 | any | Quota forecast | `core-vm/src/quota/*.rs`, `features/quota/*.rs`, `FeatureQuota/*.swift` | chip dự báo, nối NextQuotaBar + PlanLimits | `quota-forecast` | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `apps/win` (máy Windows), nửa mac `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` (máy Mac), cùng xanh (C31, agent tự build)<br>**Cổng kiểm:** app mở được trên cả 2 nền tảng; `quota-forecast`; QTA-001 đến QTA-004 đạt; ảnh native duyệt từng màn khi xong (C32); tính vào G11 qua WP-08.P11.12 | WP-08.P11.1, WP-08.P4.8, WP-08.P4.13 | S |
| WP-08.P11.12 | P11 | any | Nghiệm thu G11 và soak tổng | `apps/e2e-native/{disk,usage,history}/*`, `qa/disk-usage-history.md`, `baseline/disk/*` | gom E2E, snapshot x 22 theme, QA, `budget.mjs --group disk`, soak tổng bằng WP-09.8b (2 lượt: Q chấm A1, R chấm A; x 2 nền tảng, SPEC-09 mục 6.4), cập nhật `NATIVE_ROUTES` | `node scripts/gate.mjs G11 --part fast`; `node scripts/e2e-coverage.mjs`; `node scripts/parity-ids-check.mjs`; `node apps/e2e-native/perf/budget.mjs --group disk` | **Agent tự kiểm:** `node scripts/gate.mjs G11 --part fast` OK; `budget.mjs --group disk` trong ngân sách nhóm (SPEC-09 mục 6.6)<br>**Cổng kiểm:** G11 theo SPEC-09: parity 100%, E2E xanh 2 nền tảng, ảnh theme đủ 22 theme; soak tổng 2 lượt do chủ nhân bật `--part night`: A1 <= 250 MB ở lượt Q, A <= 350 MB ở lượt R (R2A-17); kết quả lưu `docs/qa/native/gates/G11-<ngày>.md` | WP-08.P11.1 đến WP-08.P11.11, WP-09.8b | M |

---

## Rủi ro chung P8 đến P11

| Rủi ro | Mức | Cách giảm |
|---|---|---|
| Khối lượng: ~340 dòng parity, 50 WP, 2 UI song song | Cao | logic dồn `core-vm` + golden; mỗi WP có checklist parity chung 2 nửa; ưu tiên Kit widget trước (WP-04) |
| Widget thiếu trong gpui-component (Tree ảo hoá, Markdown view, Chart nhỏ, QR, Spotlight, KeyCapture, ImageCompare) | Cao | spike WP-04.8 ở rev pin; widget thiếu viết trong `kit/`; ghi rõ vào PROGRESS khi dùng bản tạm |
| Spotlight (tour) cần overlay chồng cả cửa sổ, kể cả vùng webview | TB | dùng quy tắc overlay SPEC-07 mục 3; fallback: bỏ spotlight giữ thẻ tip |
| Xoá file ở Disk (xoá nhầm) | Cao | luôn xác nhận native; Thùng rác mặc định; E2E "huỷ thì không xoá file nào"; MCP chỉ đề xuất |
| Ngân sách RAM quá sát: Settings + Telegram + Remote 5 MB, Run + Devices 10 MB | TB | đo ở từng cổng; nhượng từ "Dự phòng" 10 MB (SPEC-09 mục 6.6) |
| Remote: pairing mất sau đổi UI | Cao | host-core không đổi khoá; test migrate; `qa-remote.mjs` bắt buộc ở G10 |
| Ngoại lệ core principle chạy qua UI mới (Compact, click menu, Telegram, Remote); queue điền KHÔNG phải ngoại lệ (chỉ paste, không Enter, Q8.2 đã đóng) | Cao | E2E "chỉ gõ khi chủ nhân bấm"; WP-08.P8.12 và P10.14 chạy kịch bản ngoại lệ; E2E `agent.queue` kiểm 0 byte Enter |
| Localstorage còn sót trong `agent-tools` làm lệch dữ liệu giữa native và webview fallback | TB | F5: chuyển sang prefs trước khi port (WP-08.P8.1) |
| Layout preview native (phương án B) khó khớp pixel với bản web | TB | golden `layoutPreview` + snapshot; nếu trễ thì lùi về phương án A, vẫn qua G9 |
| mac RAM purge, Full Disk Access, uninstall app khác Windows nhiều | TB | cột Ghi chú mac của DSK-043 đến DSK-048; QA tay riêng; chấp nhận N/A có lý do |
| Tên file trong bảng đã kiểm số dòng nhưng nhiều chỗ ghi "chưa kiểm" (template dài, file có byte NUL) | Thấp | WP đầu tiên của mỗi nhóm đọc lại file và bổ sung dòng; không bịa |

## Câu hỏi mở cho chủ nhân

| # | Câu hỏi | Đề xuất |
|---|---|---|
| Q9.1 | **ĐÃ ĐÓNG (C3, R3).** Layout preview, Drawable preview, Flutter preview: port native | Chỉ còn WP-08.P9.7b; không webview |
| Q8.1 | Pane terminal native của P5 có chừa sẵn slot cho chip (clash, overlap, resume, phone, context meter) và popover của ô nhập không, hay P8 phải sửa lại P5? | P5 chừa slot trống theo bảng chip của rail / pane header; xác nhận khi viết SPEC-08a |
| Q8.2 | **ĐÃ ĐÓNG (R1, 09/12/2026).** Hàng đợi prompt tự điền mục kế khi lượt kết thúc: chỉ điền vào ô nhập, không bao giờ Enter. Bằng chứng: `apps/web/src/features/workspace/composables/term/useTermQueue.ts:22` ("Prefills the next queued prompt (never Enter)") và `:29` (`h.term.paste(item.text)`) | Giữ đúng bản web; native không thêm ngoại lệ core principle; E2E `agent.queue` kiểm không có byte Enter |
| Q8.3 | Settings > Prompts và Settings > DeepSeek làm ở P8 nhưng khung Settings ở P10: nhúng tạm bằng cửa sổ riêng, hay để qua `forceWeb` tới G10? | Cửa sổ native riêng tạm cho 2 trang đó, gộp vào khung Settings ở P10 |
| Q8.4 | `diffComments` và `shareMode` (có trong PLAN P8, không có trong giao việc) do ai nhận? | SPEC-08a P7 nhận `diffComments`; `shareMode` thuộc P4 (SPEC-08a SVC-021, SHR-001 đến SHR-006); giữ đúng hành vi 4.1.x (chỉ che tooltip, QR, nội dung notification), C24 (R3) chốt giữ như 4.1.x ở G4 |
| Q8.5 | Palette Mist chỉ có 5 tab; classic có thêm `settings` | Không port `settings`; tìm Settings đi qua ô tìm trong Settings (SET-004) và lệnh "Mở Settings" |
| Q10.1 | Số trang Settings: 10 (`SETTINGS_PAGES`) hay giữ 12 như inventory? | 10, theo code; alias cũ vẫn hoạt động |
| Q10.2 | Settings native là dialog trong cửa sổ chính, cửa sổ riêng, hay (mac) scene `Settings` Cmd+, ? | Mac scene Cmd+, ; Win dialog trong cửa sổ chính; nội dung dùng chung |
| Q10.3 | Bỏ hẳn `uiGeneration` và `office` khỏi Settings và prefs, hay giữ key để migrate không mất? | Giữ key trong prefs (không đọc), không hiện UI |
| Q10.4 | Remote: có điện thoại hoặc headless mobile để chạy E2E đầy đủ không? | Nếu không: E2E dùng host giả + `qa-remote.mjs`; ghép thật chỉ ở QA tay |
| Q11.1 | RAM Disk (`disk_ram`): macOS không có API tương đương `EmptyWorkingSet`; giữ tab RAM trên mac hay ẩn? | Ẩn trên mac nếu `purge` cần quyền root; ghi N/A có lý do |
| Q11.2 | Xoá vĩnh viễn (`run(true)`) ở DiskActions: giữ hay bỏ, chỉ giữ Thùng rác? | Giữ nhưng luôn xác nhận riêng, mặc định tắt; con chưa kiểm ngữ nghĩa `true` (`DK/DiskActions.vue:33`) |
| Q11.3 | **ĐÃ ĐÓNG (C9, R3).** Treemap / sunburst port native, không còn RAM webview cho Disk | Tính vào ngân sách 15 MB của nhóm Disk |
| Q11.4 | Quota forecast (`quota/forecast.ts`) hiện ở P4 (NextQuotaBar) hay P11? Con xếp P11 vì logic nhỏ, nhưng chip ở header phải có từ P4 | Làm `core-vm::quota` ở P4 cùng `derive::header`, UI chip ở P4; dòng QTA trong file này chỉ nghiệm thu lại |

## Lịch sử sửa

- R1, 09/12/2026: X24 (đổi 7 prefix trùng `ACC`, `ATT`, `CLS`, `EXT`, `KEY`, `LAY`, `STS` thành `ACCT`, `ATCH`, `CLSH`, `XTN`, `SKEY`, `LPRV`, `STAT`, kể cả tham chiếu ở WP, QA8B-ACCT-01, QA8B-XTN-01), X25 (SET-054a rule editor Sensitive, LPRV-014 `ccm:fwp-state`), X23 (bỏ `remoteSummary` / `derive::remote_summary` khỏi P10, REM-001, REM-023, TEL-005, TEL-006, TEL-011, SET-056 trỏ về P4.0 SPEC-08a), X3 (RUN-021 chạy ở host-core từ P4.0), Q8.2 đóng (QUE-008, E2E `agent.queue`, QA8B-AGT-05, rủi ro ngoại lệ), X26 (22 theme, 190 key); R1C T1, T4, T6, S4, S7. Chi tiết: `reviews/R1-applied-C.md`.
- R2, 09/12/2026: áp Y5 (bỏ `embed=pane`, `embed=dialog`: vùng pane web trong route `panes`, route `dialog:<id>`), Y11 (`AgentChoice` về P5 trỏ SPEC-08a, ACH-001 thành dòng trỏ; feature mac ở `Sources/Feature<X>`, Win ở `features/<x>`; SET-021 dùng LaunchAgent; id QA tay đổi tiền tố `QA8B-`, `QA-ALL-01/02` tách `QA8B-SETALL-*`, `QA8B-DSKALL-*`; Q8.4 share mode giữ 4.1.x), Y14 (cột Kiểm ghi tên kịch bản `E:<nhóm>-<tên>`: 312 mã đổi từ dạng test id có dấu chấm, 65 chỗ trong bảng WP), Y17 (không có dòng 08b thuộc danh sách; REM-027, REM-028, TEL-005, TEL-006 thêm `E:remote-host-real`, `E:telegram-*`); R2A-14, R2A-16, R2A-20, R2B-09, R2B-15, R2B-17. Chi tiết: `reviews/R2-applied-C.md`.
- R3, 09/12/2026: áp Z2 ("Xong khi" tách Agent tự kiểm / Cổng kiểm), Z4 (đủ cột chuẩn, phụ thuộc chỉ còn id WP), Z5 ("8 palette" thành 7 palette next + 15 theme cũ = 22 theme, 4 alias), Z6 (WP-08.P9.6 không chờ P11: BuildClean dùng chung dời lên P9.6 theo mặc định **[chờ chủ nhân: buildCleanPhase]**, WP-08.P11.4 chỉ nối; WP-08.P8.9, P10.6 bỏ phụ thuộc lùi phase), Z9 (WP-08.P8.8, P10.14, P11.12 theo SPEC-09 G11: A1 <= 250 lượt Q, A <= 350 lượt R, soak 2 lượt qua WP-09.8b), Z10 (**[chờ chủ nhân: buildCleanPhase]**, **[chờ chủ nhân: preview]** cho nhánh preview a / b của P9). Chi tiết: `reviews/R3-applied-C.md`.
- Áp trả lời R3, 09/12/2026: C3 (P9 chỉ còn phương án B, bỏ gói preview giữ webview, P9.2 thành mục chốt, LPRV chỉ widget native, RAM bỏ webview preview), C9 (P11 treemap / sunburst port native: DSK-060 đến DSK-064, WP-08.P11.7, ngân sách RAM, E2E, route), C26 (WP-08.P10.11 chỉ nghiệm thu chip), C24, C31, C32, C33, C34 (bỏ nhãn chờ), C1 (SET-028 22 theme). Chi tiết: `reviews/ANSWERS-applied-C.md`.
