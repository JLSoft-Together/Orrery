# R-desktop: nghiên cứu UX / tính năng cho Desktop (2026-12-14)

Phương pháp: đọc CLAUDE.md, `.code_index/features.md`, `lookup.md`, đo bằng `rg` trên `apps/web/src`. Không mở ảnh `docs/qa/*` (hook giới hạn Read ảnh), nên bằng chứng là `file:line` và số đo. Đã loại các ý trùng `nf-data.js`, `nf-data-g.js`, `site/public/data/proposals.json` (clash 2 agent sửa 1 file, Changes theo session), `ui.json` (rail, quota, tab strip, màn trống) và tính năng đã có trong `features.md` (prompt queue, spawn queue, review queue, PlanBoard, worktree tự setup, checkpoints, Ctrl+R, prompt search, tray waiting, Review with Codex).

## Audit: 7 điểm đau

### A1 Terminal scrollback max 3000 dòng, mất output agent dài
- Bằng chứng: `apps/web/src/features/workspace/lib/termBuffer.ts:1` `TERM_SCROLLBACK = 3000`, dùng ở `TermPane.vue:198` và `DropTerminal.vue:203`. Một lượt Claude Code với `cargo test` / diff dài vượt 3000 dòng là đoạn đầu rơi khỏi buffer; `shellMarks.ts:140` đã tự ghi nhận "marker fell out of the scrollback".
- Hệ quả: mốc terminal / Ctrl+R / bookmark chết im lặng. Hướng sửa nằm ở D6 (khôi phục + lưu log).

### A2 Pane Overview chỉ cho 3 dòng cuối mỗi pane
- Bằng chứng: `features/workspace/lib/paneOverview.ts:4` `OVERVIEW_LINES = 3`, `usePaneOverview.ts:60` lấy `tailLines(snapshotOf(...))`. Với 10+ pane, 3 dòng thường chỉ là spinner / prompt, không nói agent đang làm gì hay đang chờ gì.
- Hệ quả: chủ nhân phải vào từng pane. Gợi ý: dòng "tóm tắt trạng thái" từ transcript đã có (tool đang chạy, file đang sửa), không cần LLM (xem D1).

### A3 File lớn, rủi ro hiệu năng cảm nhận và dễ regress
- Bằng chứng: `features/workspace/stores/workspace.ts` 2091 dòng, `features/files/components/FilePane.vue` 1958, `features/telegram/components/TelegramSettings.vue` 1556, `features/map/components/AgentMap.vue` 1500, `features/git/components/ChangesPane.vue` 1215, `features/palette/components/CommandPalette.vue` 1114, `features/rail/components/WorkspaceSidebar.vue` 1068. Rule repo là file max ~400 dòng. Store workspace 2091 dòng giữ mọi pane / tab / split nên mọi thay đổi chạm 1 module hot path.
- Gợi ý: tách theo trách nhiệm, đo thời gian mount FilePane / ChangesPane trước và sau.

### A4 Nút chỉ có `title`, không có `aria-label` (a11y)
- Bằng chứng: 72 `<button ... title=` không có `aria-label` (đo bằng `rg`), ví dụ `features/devices/components/DeviceEmulators.vue:110`, `DeviceFilesDialog.vue:368`, `DeviceCaptureDialog.vue:490`. Tổng 1365 `<button>` / 1881 `aria-label|role`, nên phần lớn đã tốt, nhưng cụm Devices là điểm hở.
- `title` không đọc ổn định qua screen reader và không hiện khi dùng bàn phím. Độ phủ `prefers-reduced-motion` mới 12 file (`rg -l`), trong khi UI có nhiều motion (rail drag, glass, sao nền).

### A5 Focus ring bị tắt ở nhiều chỗ
- Bằng chứng: 143 chỗ `outline-none` so với 215 `focus-visible` (đo bằng `rg`); `features/usage/components/ProjectTable.vue:361` tay kéo cột `outline-none` không có thay thế; các dialog `ccm-sheet outline-none` (`DeviceFilesDialog.vue:303`, `DevicePerfDialog.vue:211`, `run/components/StringsDialog.vue:238`) nhận focus nhưng không có dấu hiệu nhìn thấy.
- Hệ quả: người dùng bàn phím (và chủ nhân khi Ctrl+Tab nhiều) mất dấu focus.

### A6 Trạng thái nền tải ngầm bằng timer rời rạc
- Bằng chứng: 10 file tự `setInterval` (`git/stores/ci.ts:32`, `workspace/composables/term/usePtySession.ts:76`, `resources/components/DiagnosticsDialog.vue:75` poll 5s, `remote/composables/useRemoteRelay.ts`, `agent-tools/composables/useCompact.ts`, `usePaneAttachments.ts`...). Mỗi nơi tự lo pause khi cửa sổ ẩn hay không là tuỳ.
- Gợi ý: 1 ticker dùng chung biết `document.hidden` và `visibilitychange` (rule "mỗi cooldown một timer"), đo CPU idle khi app thu nhỏ.

### A7 Không có chỗ xem "toàn bộ việc các agent đã làm" theo thời gian thực dạng dòng
- Bằng chứng: Monitor có History heatmap / timeline (`features/history/lib/heatmap.ts`) và Away summary, nhưng timeline là theo ngày, còn card session (`SessionCard.vue`) là snapshot. Không có luồng sự kiện xuyên session ("14:03 agent A sửa X, 14:05 agent B chờ bạn"). Khi chạy 6+ agent, chủ nhân phải tự ghép trong đầu.
- Hướng sửa: D1.

---

## D1 Activity feed xuyên session
- Loại: Tính năng
- Vấn đề: 6+ agent chạy song song, thông tin rải ở card, toast, tray; `OVERVIEW_LINES = 3` (`paneOverview.ts:4`) không đủ nói "đang làm gì". Không có luồng thời gian chung.
- Đề xuất: panel "Hoạt động" (dock phải hoặc tab trong Inbox): dòng thời gian gộp sự kiện từ mọi session (bắt đầu lượt, tool.span sửa file, chờ trả lời, xong, lỗi, stuck), lọc theo project / agent, bấm dòng nhảy vào pane và đúng lượt.
- Flow: 1) mở panel bằng Ctrl+K "Hoạt động" 2) thấy dòng mới nhất ở trên, nhóm theo phút 3) lọc "chỉ Chờ bạn / Lỗi" 4) bấm dòng, pane focus + chat view cuộn đúng lượt 5) ghim dòng thành việc cần làm.
- Dữ liệu có sẵn: event `tool.span` (path + access) `packages/shared/src/types.ts`; `core-toast/src/toaster/observe.rs`; `core-monitor/src/monitor/reconcile.rs`; chat view `features/chat`.
- Công sức: M ; Rủi ro: tuân thủ Observe / Broadcast / Render, zero token. Cần ring buffer trong store (max 500 dòng) để không phình RAM; không ghi nội dung prompt, chỉ nhãn đã mask.
- Gợi ý mockup: cột phải dark 360px, dòng thời gian dọc có icon trạng thái + chip tên agent, thanh lọc trên cùng, 1 dòng "Chờ bạn" đang nhấp nháy viền.

## D2 So sánh nhiều agent làm cùng 1 việc (race mode)
- Loại: Tính năng
- Vấn đề: dev hay chạy Claude và Codex cùng 1 task trong 2 worktree rồi chọn kết quả; hiện chỉ có Review with Codex (v117) và worktree riêng lẻ, không có màn so cạnh nhau.
- Đề xuất: chọn 2-3 pane đã có worktree, mở "Compare": diff stat từng bên (file, +/-), chạy lại lệnh test do chủ nhân đặt, bảng so (thời gian, token, chi phí, số file chạm), nút "Lấy kết quả này" gọi merge / cherry-pick sẵn có.
- Flow: 1) chọn 2 session trên rail, Compare 2) thấy diff stat song song 3) bấm "Chạy test ở cả hai" (lệnh shell của owner) 4) xem bảng 5) "Giữ bên A", worktree B đóng theo hộp xác nhận.
- Dữ liệu có sẵn: `apps/shell/src/worktree/`, `features/git/components/ChangesPane.vue`, `features/git/stores/checkpoints.ts`, cost `features/usage/stores/usage.ts`, `core-desk/src/preview/` (checklist, diff).
- Công sức: L ; Rủi ro: không gửi prompt mới (người mở 2 pane vẫn do chủ nhân). Chạy lệnh test là hành động tay owner bấm, như Run pane, không vi phạm nguyên tắc; không cần ngoại lệ mới.
- Gợi ý mockup: 2 cột diff stat, giữa là bảng so số liệu có ô xanh bên thắng, thanh dưới 2 nút "Giữ A" / "Giữ B".

## D3 Ngân sách chi phí theo project / ngày, cảnh báo sớm
- Loại: Tính năng
- Vấn đề: usage chỉ cho số và forecast 5 giờ (`features/quota/quotaForecast.ts`, `usage.ts`), không có ngưỡng chủ nhân đặt cho từng project; `rg budget` trong `features/` không có tính năng nào.
- Đề xuất: đặt ngân sách "USD / ngày" hoặc "token / ngày" theo project, thanh tiến độ trên header rail và toast ở 80% / 100%; không tự dừng agent, chỉ báo.
- Flow: 1) Settings, Usage, chọn project 2) đặt mức 3) rail hiện thanh nhỏ 4) toast khi chạm 80% 5) bấm toast mở bảng Usage đã lọc project đó.
- Dữ liệu có sẵn: `estimateCost` trong `usage.ts:91-105` (đã đánh dấu `unpriced`), `core-monitor/src/usage.rs`, `core-toast/.../observe.rs`.
- Công sức: S-M ; Rủi ro: tuân thủ Hard rule "không đoán token", chỉ dùng số đáng tin, `unpriced` hiện rõ chứ không tính 0. Không cần ngoại lệ.
- Gợi ý mockup: dialog Usage có hàng project với thanh tiến độ 3 màu (xanh / vàng / đỏ) và ô nhập ngưỡng, toast "ProjectX đã dùng 80% ngân sách ngày".

## D4 Tìm xuyên session trong câu trả lời và kết quả tool
- Loại: Tính năng
- Vấn đề: prompt search (`core-sources/src/prompt_search/searcher.rs`) chỉ tìm prompt của owner. Muốn tìm "agent nào đã chạy lệnh X" / "lỗi Y xuất hiện ở session nào" phải mở từng chat.
- Đề xuất: mở rộng Ctrl+K: chế độ "Trong transcript", tìm assistant text và tên tool / file chạm, kết quả nhóm theo session, đã mask secret, snippet 2 dòng, bấm mở đúng lượt.
- Flow: 1) Ctrl+K gõ `>t lỗi 401` 2) thấy kết quả nhóm theo project / session 3) mũi tên chọn, Enter mở chat view tới lượt đó 4) Shift+Enter mở pane resume.
- Dữ liệu có sẵn: `searcher.rs` (list_transcripts, PromptSearcher.start, NFC), `core-transcript/src/mask.rs`, `features/palette/components/CommandPalette.vue`.
- Công sức: M ; Rủi ro: đọc transcript là Observe nhưng phạm vi mở rộng so với prompt; phải qua `mask.rs`, không đưa nội dung thô ra log hoặc frontend (Hard rule). Giữ giới hạn thời gian + stream kết quả để không đứng UI (hiệu năng top).
- Gợi ý mockup: Ctrl+K dark, ô gõ có chip "Trong transcript", danh sách nhóm theo session, đoạn khớp tô vàng nhẹ.

## D5 Hộp công cụ "Dọn pane thừa" khi quá tải
- Loại: Tính năng
- Vấn đề: nhiều pane = nhiều PTY + xterm với scrollback 3000 (`termBuffer.ts:1`), `features/resources` đo CPU / RAM nhưng không đề xuất hành động cho pane.
- Đề xuất: khi RAM / số PTY vượt ngưỡng, chip footer "Nặng" mở danh sách pane xếp theo RAM + thời gian nhàn rỗi, chọn "Đóng", "Ngủ" (giải phóng xterm, giữ PTY và snapshot), "Giảm scrollback" từng pane; pane ngủ tự thức khi có output hoặc bấm vào.
- Flow: 1) chip "Nặng 4.1 GB" ở footer 2) danh sách pane + RAM + idle 3) tick các pane nhàn rỗi 4) "Ngủ" 5) pane hiện thẻ mờ có nút Thức.
- Dữ liệu có sẵn: `features/resources`, `core-procs/src/lib.rs`, `core-pty/src/hub`, `features/workspace/lib/paneSnapshots.ts`, footer chip `features/workspace/lib/footerChips.ts::planFooterChips`.
- Công sức: M-L ; Rủi ro: ưu tiên hiệu năng nhưng phức tạp ở ngủ / thức xterm, phải giữ snapshot đúng; không đụng nguyên tắc cốt lõi.
- Gợi ý mockup: popover footer với bảng pane (icon agent, RAM, idle), thanh trên "Giải phóng ước 1.3 GB", nút Ngủ.

## D6 Khôi phục phiên sau crash / reboot (bản chụp workspace + log lượt cuối)
- Loại: Tính năng
- Vấn đề: scrollback max 3000 và state pane lưu runtime; khi app crash hoặc reboot, chủ nhân mất ngữ cảnh pane nào chạy session nào. Có `useStartLayouts.restoreLast` (`workspace/composables/view/useStartLayouts.ts:114`) nhưng chỉ khôi phục layout, không biết session nào đang dở.
- Đề xuất: màn "Phiên trước" lúc mở app: danh sách pane đã đóng ngoài ý muốn (layout + project + session id đã resume được), chọn tất cả hoặc từng cái, mở lại bằng `claude --resume` / `codex resume` do chủ nhân bấm; kèm 20 dòng cuối đã lưu từng pane.
- Flow: 1) mở app sau crash 2) banner "6 pane bị ngắt" 3) bấm xem danh sách 4) chọn pane, "Mở lại" 5) pane tự sinh lệnh resume, owner Enter.
- Dữ liệu có sẵn: `useStartLayouts.ts`, `workspace.ts` persist (`persistNow` ~dòng 636), transcript session id trong `core-monitor`, `core-pty/src/hub/spawn.rs`.
- Công sức: M ; Rủi ro: lệnh resume gõ vào terminal chỉ khi owner bấm "Mở lại" (hành động của owner, giống Launcher), không tự submit. Cần cờ clean-shutdown để biết crash hay thoát thường, bump version key persist.
- Gợi ý mockup: màn chào dark với thẻ "Phiên trước" liệt kê 6 pane cùng layout glyph, checkbox, nút "Mở lại 4".

## D7 Gắn "mục đích / issue" vào mỗi session, tóm theo việc
- Loại: Tính năng
- Vấn đề: rail nhóm theo project (`rail/lib/projectGroups.ts`), nhưng 3 agent cùng 1 project làm 3 việc khác nhau không phân biệt được; `todo_*` MCP có checklist trước merge (v111 G3) chứ không gắn vào session.
- Đề xuất: mỗi pane có nhãn việc (vd "login bug", link issue / PR), rail nhóm "Theo việc"; Done tray và Away summary nhóm theo việc, bấm nhãn mở PR / issue / worktree tương ứng.
- Flow: 1) chuột phải pane, "Gắn việc" 2) gõ tên hoặc dán link PR / issue 3) rail hiện cụm "login bug" gom 2 pane 4) xong cụm này thì toast "Việc login bug: 2/2 xong".
- Dữ liệu có sẵn: `features/rail/lib/projectGroups.ts`, `features/git/stores/ci.ts` (PR / CI theo branch), `workspace.ts` pane meta, `core-desk-preview` checklist theo worktree.
- Công sức: M ; Rủi ro: chỉ metadata local, không prompt; phải giữ "một trạng thái một nguồn" (nhãn lưu trong store workspace, không nhân bản).
- Gợi ý mockup: rail dark nhóm "login bug / refactor DB" với chip PR #812 trạng thái CI, mỗi nhóm có đếm Chờ bạn.

## D8 UX: khung focus và nhãn a11y đồng nhất cho nút icon
- Loại: UX
- Vấn đề: 72 nút chỉ `title` (`DeviceEmulators.vue:110`, `DeviceFilesDialog.vue:368`, `DeviceCaptureDialog.vue:490`), 143 `outline-none` vs 215 `focus-visible`, tay kéo `ProjectTable.vue:361` mất focus ring; reduced-motion mới 12 file.
- Đề xuất: utility `ccm-focus` (ring theo token, không branch theme), mọi nút icon dùng thành phần / directive tự sinh `aria-label` từ `title`, lint đơn giản trong `importRules.test.ts` hoặc test snapshot chặn nút chỉ có `title`; 1 composable `useReducedMotion` dùng chung.
- Flow: 1) sửa token + utility 2) codemod cụm Devices trước (nhiều nhất) 3) thêm test chặn mới 4) kiểm bằng Tab qua dialog 5) QA reduce-motion.
- Dữ liệu có sẵn: `apps/web/src/style.css` / `themes.css` token, `apps/web/src/importRules.test.ts`.
- Công sức: S-M ; Rủi ro: thấp; không đổi hành vi, chỉ thêm ring (kiểm không làm vỡ layout tab strip).
- Gợi ý mockup: dialog Devices ở trạng thái Tab-focus, ring xanh 2px quanh nút icon, tooltip hiện cạnh.

---

## Thứ tự gợi ý (hiệu năng và ổn định trước)
1. D8 (S-M, an toàn), A6 ticker dùng chung (S), A3 tách workspace.ts (không phải tính năng mới).
2. D5 (giải phóng RAM), D6 (khôi phục), D3 (ngân sách).
3. D1, D4, D7.
4. D2 (L, giá trị cao nhưng nặng).

Không mục nào cần ngoại lệ mới của nguyên tắc cốt lõi; D6 và D2 chỉ dùng hành động do owner bấm (như Launcher / Run pane).
