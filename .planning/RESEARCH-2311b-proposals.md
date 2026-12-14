# RESEARCH 23/11 đợt 2: 10 đề xuất (UI/UX, chức năng đã có, chức năng mới)

Ngày 23/11/2026, nhánh `feat/new_feat_2311`. Trang chọn: `.planning/wireframes/v111b-proposals.html` (offline, nút Làm / Để sau / Bỏ + Chép lựa chọn).
Đã loại trùng với: v109 (12 mục), đợt 1 23/11 (G1-G4, W1, W2, S1), v104, `PROPOSALS-2026-11-20-ux.md`, `IDEAS-*`. Office tạm dừng, không đề xuất màu / theme. Theo yêu cầu chủ nhân, đợt này nặng UI/UX: 6/10 mục sửa UI đang có (A1-A6).

Đã kiểm là **có sẵn** nên không đề xuất: compact window (`tray.rs` `open_compact`), keep awake theo agent đang chạy (`core-desk/src/power/mod.rs`), lọc Run log theo level / tag / text (`features/run/components/RunLog.vue:54`), chia đều pane (`useNextLayout.ts` `evenOut`), ngân sách ngày trong Usage (`costTodayTitle`), focus agent chờ đầu tiên (`WaitingStrip.vue`), snooze thông báo (`useNotifications.ts`), ghim session (`monitor/lib/cardMenu.ts:55`), mở lại pane đã đóng, âm báo (`ccm.sound`), link `file:line` trong terminal (`TermPane.vue:1185`), kéo thả file vào pane (`drop_paths.rs`), amend (`preview/commit.rs:97`), logcat parse (`run/parse.rs:112`).

Nguyên tắc: bớt hơn thêm, mượt trước; không gọi LLM, không gửi prompt, mọi thứ local, không polling dày. Mục nào đưa chữ sang agent chỉ **điền sẵn**, chủ nhân tự bấm Enter.

Công sức: S dưới 1 ngày, M 1-3 ngày, L trên 3 ngày.

## Nhóm A: UI/UX

### A1 Header pane terminal gọn: 10 nút xuống còn 4 (M)
- Vấn đề: header 1 pane agent có tới 10 nút / chip: worktree (`TermPane.vue:1421`), đính kèm (`:1436`), chat (`:1456`), công cụ session (`:1472`), compact (`:1487`), peer (`:1562`), ẩn (`:1597`), zoom (`:1612`), split (`:1630`), đóng (`:1650`), cộng `PaneMore` (`:1595`) và `AgentStatusChip` (`:1592`). Pane hẹp đã phải có `@max-[300px]` để co lại. Đúng loại "ngộp" chủ nhân chê.
- Đề xuất: mặc định chỉ hiện trạng thái, tên, Zoom, "..." và Đóng. Đính kèm, Chat, Compact, Split, Ẩn, công cụ session đưa vào "..." (`PaneMore`, đã nhận `entries`). Chip Compact tự hiện khi context vượt ngưỡng cảnh báo. Hover header hiện đủ nút (giữ lối tắt cho người quen), có switch "Header đầy đủ" trong Settings.
- Rủi ro: chủ nhân quen vị trí nút; nút Chat / Attach thêm 1 cú bấm. Giảm: Ctrl+K vẫn gọi được, phím tắt giữ nguyên, nhớ 3 nút dùng nhiều nhất (tự động theo đếm bấm) hiện lại ngoài header.
- File: `features/workspace/components/TermPane.vue` (`moreEntries`, vùng header 1415-1655), `PaneMore.vue`, `core/stores/settings.ts`, i18n, test `TermPane` header.
- Nguồn: Zed agent panel, Warp vertical tabs (header tối giản, hiện khi hover), VS Code agent sessions.

### A2 Footer Workspace chỉ hiện chip cần chú ý (S)
- Vấn đề: footer dồn tối đa 8 mục: running (`WorkspaceFooter.vue:109`), waiting (`:121`), ports (`:133`), branch (`:146`), context (`:150`), tokens hôm nay (`:153`), focus mode (`:163`), `ShareModeChip` (`:176`), `FooterSysChip` (`:177`). Phần lớn là số chỉ để xem, không có việc phải làm.
- Đề xuất: luôn hiện **waiting** (có việc) và running; branch, ports, context, tokens, hệ thống gom vào 1 chip "Trạng thái" bấm mở popover (đã có kiểu `HeaderStatusPopover.vue`). Chip tự nổi ra ngoài khi bất thường: context quá ngưỡng, port bị chiếm, RAM cao. Bình thường footer chỉ còn 2-3 chip.
- Rủi ro: tìm branch / port mất 1 cú bấm. Giảm: popover nhớ trạng thái mở; Settings có "Footer đầy đủ".
- File: `features/workspace/components/WorkspaceFooter.vue`, `lib/footerStatus.ts`, `footerSys/FooterSysChip.vue`, `app/components/HeaderStatusPopover.vue` (tái dùng), i18n.
- Nguồn: VS Code status bar (ẩn mục không liên quan), Warp, Zed.

### A3 Empty state có việc tiếp theo, không chỉ câu chữ (S)
- Vấn đề: Inbox trống chỉ có 1 dòng chữ (`click-menu/components/InboxPanel.vue:217`), Board trống chỉ có hộp chữ nét đứt (`map/components/SessionBoard.vue:55`), Changes trống chỉ có 2 dòng (`git/components/ChangesPane.vue:943-944`). Người mở app lần đầu hoặc đầu ngày không biết bấm gì.
- Đề xuất: mỗi empty state 1 hành động chính: Board trống: "Mở session" (mở Launcher) + 3 session gần nhất để Resume; Inbox trống: "Không có gì chờ bạn" + số session đang chạy; Changes trống: "Xem Git Log" hoặc "Pull". Ít chữ, 1 nút nổi. Dùng 1 component `EmptyState` chung.
- Rủi ro: thêm component. Giảm: component nhỏ nhận `title`, `action`, không logic riêng.
- File: component mới `core/components/EmptyState.vue`, `InboxPanel.vue`, `SessionBoard.vue`, `ChangesPane.vue`, `CommitBox.vue`, `CheckpointsPanel.vue`, i18n.
- Nguồn: Conductor (màn trống có New workspace), Cursor 3 agents window, Apple HIG (empty states).

### A4 Launcher: Enter mở ngay việc gần nhất, resume lên đầu (S-M)
- Vấn đề: mở 1 session phải chọn agent (`LaunchPicker.vue:53` `selectAgent`), chọn thư mục trong danh sách recent (`:215-262`), rồi mới Enter; mục Resume tính sẵn (`:119` `resumables`) lại không nổi lên đầu. Trong khi 80% lần mở là cùng project cùng agent như lần trước.
- Đề xuất: mở Launcher, dòng đầu đã chọn sẵn "Tiếp tục: project X (Claude, 12 phút trước)", Enter = resume; mũi tên xuống đổi sang "Session mới cùng project", rồi mới tới danh sách. Agent nhớ theo project. Phím số 1-9 chọn dòng.
- Rủi ro: Enter mở nhầm session cũ. Giảm: dòng đầu ghi rõ project + agent + thời gian; chỉ resume khi session đó đã kết thúc (không nhân đôi pane đang chạy).
- File: `features/workspace/components/LaunchPicker.vue`, `lib/launchResumables` (nơi sinh `resumables`), `stores/workspace.ts` (`preset` theo project), test launcher.
- Nguồn: Conductor (New workspace 1 phím), Warp (command palette), VS Code agent sessions.

### A5 Tray: danh sách "chờ bạn", bấm nhảy thẳng tới pane (S)
- Vấn đề: menu tray chỉ có Open, Compact, Open at login, Logs, Quit (`apps/shell/src/tray.rs:30-37`). Cửa sổ thu nhỏ vào tray thì không biết agent nào chờ, phải mở app rồi tìm.
- Đề xuất: thêm tối đa 5 dòng đầu menu "project: câu hỏi ngắn", bấm = hiện cửa sổ + focus đúng pane. Menu dựng lại khi số mục chờ đổi (đã có `refresh`), không timer. Không có mục chờ thì menu như cũ.
- Rủi ro: tray menu không cập nhật khi đang mở (giới hạn OS). Giảm: dựng lại mỗi lần đổi; tên project cắt 32 ký tự; không đưa nội dung câu hỏi khi bật chế độ chia sẻ màn hình.
- File: `apps/shell/src/tray.rs` (`menu`, `refresh`), `ccm.rs` (kênh `ccm:tray-waiting`), web `stores/inbox.ts`, `composables/useNotifications.ts`.
- Nguồn: Warp agent notifications, Nimbalyst.

### A6 Tắt thông báo theo project (S)
- Vấn đề: thông báo bật / tắt cho cả app, snooze theo thời gian (`composables/useNotifications.ts`). Project thử nghiệm chạy dài gây ồn, tắt hết thì lỡ project quan trọng. `rg "mutedProject|muteProject" apps/web/src` = 0. Menu project đã dài (`lib/rail/railMenu.ts:54-81`).
- Đề xuất: icon chuông trên dòng project của rail (hiện khi hover) bấm bật / tắt; project tắt hiện chuông gạch. Tắt toast, OS, push điện thoại; mục "chờ bạn" vẫn nằm trong Inbox. Tự bật lại sau 24 giờ trừ khi chọn "luôn tắt".
- Rủi ro: quên đã tắt rồi lỡ việc. Giảm: chuông gạch luôn thấy trên rail; hết 24 giờ tự bật.
- File: `composables/useNotifications.ts` (`notify`), `features/rail/components/RailClusterView.vue`, `core/stores/settings.ts`, `core-desk/src/phone/mod.rs` (đọc danh sách tắt), i18n.
- Nguồn: Warp (notification settings theo tab), VS Code agent sessions.

## Nhóm B: Chức năng đã có (nâng cấp)

### B1 Git: Stash và hoàn tác commit cuối (S-M)
- Vấn đề: UI chỉ khuyên "commit hoặc stash trước" (`i18n/vi.ts:331`, `vi.ts:365`) mà không có nút stash; chỉ có amend (`preview/commit.rs:97`). Đổi nhánh / merge worktree khi đang dở phải ra terminal.
- Đề xuất: Changes pane thêm "Stash" (tên tự đặt từ nhánh + giờ) và danh sách stash với Apply / Pop / Drop; Git Log menu commit cuối thêm "Hoàn tác commit (giữ file)" = `reset --soft HEAD~1`, chỉ khi commit chưa push. Native confirm trước khi Drop.
- Rủi ro: mất việc khi Drop; reset commit đã push. Giảm: confirm, ẩn "Hoàn tác" khi HEAD đã có trên remote, stash kèm file chưa track (`-u`) nhưng hỏi lần đầu.
- File: `core-desk/src/preview/commit.rs`, `preview/gitmisc.rs`, `ipc_git.rs`, web `features/git` (Changes, LogPane menu), i18n.
- Nguồn: Zed git panel, Conductor (checkpoint / archive).

### B2 Mẫu khởi chạy agent: model, permission mode, effort, prompt đầu (M)
- Vấn đề: preset pane chỉ là tên `claude` / `codex` / `shell` (`stores/workspace.ts:604`), không mang tham số. Mở Claude ở `plan` mode hoặc model rẻ cho việc nhỏ phải gõ cờ tay mỗi lần; `rg "permission-mode" apps/web/src` = 0.
- Đề xuất: "Mẫu" trong launcher (nối A4): tên + agent + `--model` + `--permission-mode` + `--effort` (chỉ cờ có trong `claude --help` bản đang cài) + prompt đầu **điền sẵn** (không Enter). Lưu theo project trong `.orrery/launch.json`. Ví dụ: "Review" (plan, opus), "Việc nhỏ" (sonnet, low).
- Rủi ro: cờ đổi theo phiên bản. Giảm: đọc `--help` lúc mở launcher để ẩn cờ không có, không đoán cờ lạ, cờ lỗi bỏ qua và báo 1 dòng.
- File: `features/workspace/stores/workspace.ts` (spawn args), `core-pty` (nhận args), `LaunchPicker.vue`, `lib/projects.ts`, MCP `open_session` (tham số `template`).
- Nguồn: Claude Code CLI reference, claude-squad (profile), Vibe Kanban (agent profile).

## Nhóm C: Chức năng mới

### C1 Lịch sử lệnh shell toàn app, chạy lại 1 chạm (M)
- Vấn đề: lệnh dài kiểu `./gradlew :app:assembleRelease -Pflavor=...` gõ lại ở mỗi pane; shell mark đã bắt lệnh (`core-pty/src/marks.rs:129`, mark `E`) nhưng chỉ dùng để báo xong lệnh. `rg "commandHistory|shellHistory" apps/web/src` = 0.
- Đề xuất: Ctrl+K gõ ">" hiện lệnh gần đây theo project (loại trùng, kèm mã thoát, thời gian), chọn = **điền vào** shell pane đang focus, không Enter. Ghim lệnh hay dùng lên đầu. Lưu local max 200 lệnh / project, che dòng có token / mật khẩu.
- Rủi ro: lưu lệnh có secret. Giảm: bộ lọc `mask.rs`, bỏ lệnh bắt đầu bằng khoảng trắng, cho xoá từng dòng.
- File: `core-pty/src/marks.rs`, `features/workspace/composables/useShellMarks.ts`, `features/palette`, store mới `stores/shellHistory.ts`.
- Nguồn: Warp (command history, workflows), VS Code terminal shell integration.

### C2 Gửi đoạn code đang chọn cho agent (S)
- Vấn đề: muốn agent sửa 1 hàm phải tả bằng chữ hoặc chép path + số dòng. Editor chưa có lối gửi vào agent (`rg -i agent features/files/components/CodeEditor.vue` = 0).
- Đề xuất: chọn code, phím tắt hoặc menu chuột phải "Gửi cho agent": điền `@path:12-30` vào pane agent của project (1 agent thì vào luôn), chủ nhân gõ tiếp yêu cầu. Chỉ gửi path + dòng, không gửi nội dung code.
- Rủi ro: file ngoài root project, dòng lệch khi file đổi. Giảm: path tương đối so với cwd agent, ngoài root thì path tuyệt đối có confirm; dòng ghi lúc gửi.
- File: `features/files/components/CodeEditor.vue`, `FilePane.vue`, `stores/workspace.ts` (điền sẵn, dòng 797), `lib/workspaceKeys.ts`, i18n.
- Nguồn: Zed agent panel (add selection to thread), Cursor 3 (add to chat), JetBrains Air.

## Thứ tự đề xuất
A3, A6, A5, C2 (S, bớt thao tác ngay) → A2, A4, B1 → A1, C1, B2.

Nguồn web: [Nimbalyst: công cụ quản lý agent song song](https://nimbalyst.com/blog/best-agent-management-tools-2026/), [Nimbalyst so sánh Conductor / Vibe Kanban](https://nimbalyst.com/compare/nimbalyst-vs-conductor-vs-vibe-kanban/), [Warp agents](https://www.warp.dev/agents), [Warp agent notifications](https://docs.warp.dev/agents/capabilities/agent-notifications/), [Claude Code CLI reference](https://code.claude.com/docs/en/cli-reference), [Agent orchestrators mã nguồn mở](https://www.augmentcode.com/tools/open-source-agent-orchestrators), [Crystl: orchestration tools](https://crystl.dev/blog/best-ai-agent-orchestration-tools/).
