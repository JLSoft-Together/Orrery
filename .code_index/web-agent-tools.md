# web-agent-tools: công cụ quanh agent

Đường vào: `apps/web/src/features/agent-tools/index.ts` (`useCompact`, `usePromptsStore`, `useTurnEditsStore`, `useAgentTouchesStore`, `useAttachmentsStore`, `SessionFilterBar`, `hasPermAdvisor`, `hasCtxSources`). `components/workspace/*` còn import sâu `features/agent-tools/...`.

Nội dung: prompt library + queue + attachments, turn review / cards, clash + overlap chip, handoff / compact, permission advisor, plan board, notes, context meter / sources, limit resume, session tools sheet, bộ lọc session.

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/agent-tools/stores/turnEdits.ts` | file agent sửa theo turn (turn review, hoàn tác) |
| `apps/web/src/features/agent-tools/stores/agentTouches.ts` | agent nào chạm file nào (clash / overlap) |
| `apps/web/src/features/agent-tools/components/PromptPicker.vue` | thư viện prompt |
| `apps/web/src/features/agent-tools/components/TurnReview.vue` | xem lại thay đổi theo turn |
| `apps/web/src/features/agent-tools/composables/usePaneAttachments.ts` | đính kèm vào prompt |

## G3 Chuyển phiên bằng handoff, G10 đụng file xuyên project (15/12)

- G3: nút "Chuyển phiên" trong popover `workspace/components/term/SessionLoadChip.vue` và mục "Làm tiếp từ handoff, <giờ>" ở menu project rail (`rail/lib/railMenu.ts::handoffAgo`, `LiveRail.vue::showProjectMenu`) mở `components/HandoffMoveDialog.vue` (host `stores/handoffMove.ts`, gắn ở `WorkspaceOverlays.vue`). Core: `core-desk/src/handoff.rs` (`ccm:handoff-list` 5 file `.planning/HANDOFF*.md` mới nhất theo mtime, không symlink; `ccm:handoff-preview` 15 dòng đầu qua `mask_hook_text`, 32 KB, tên file bị chặn `/ \\ ..`). Mở pane Claude cùng thư mục bằng `workspace.launch` rồi CHỈ gán `pane.prefill` (dòng `handoffPrompt`), không submit, không ngoại lệ mới. Pane cũ gán `Pane.handedOffAt` (runtime, không persist): chip `HandedOffChip.vue` "Đã chuyển" 1 giờ, sau đó chip "có thể đóng" + nút X chạy `workspace.requestClose(keys, () => true)` (luôn qua hộp xác nhận có sẵn, không bao giờ tự đóng). Logic thuần: `lib/handoffMove.ts`, bridge `lib/handoffBridge.ts` (type cục bộ như cmdHistory).
- G10: `lib/crossTouch.ts` (`buildCrossClashes`: pane B sửa file mà pane A sửa trong 10 phút, theo realpath, chỉ access `edit`, bất kể turn; `crossEditorsOf` cho MCP) trộn vào `stores/agentTouches.ts::allClashes` qua `mergeClashes` (Clash có `cross`, `crossProject`) nên toast, `ClashChip` (đỏ khi cross, nút Nhắn = `useClashActions.messagePeer` chỉ `insertInto`, không gửi), Inbox, summary điện thoại dùng lại. Realpath: `ccm:real-paths` (`handoff.rs::real_paths`, batch 200, chỉ trả path khác gốc), cache 4000 mục, miss ghi null (file chưa tồn tại lúc hỏi thì không đoán lại). MCP `who_is_editing` có `crossProject[]` (name, agent, project = tên thư mục, editedAt; không path tuyệt đối): `useMcpCalls.who` -> `agentTouches.crossEditors`, shared `mcpCall.ts::CrossEditor`, Rust `mcp/parse_page.rs::cross_editor`, `t_files.rs::cross_lines`. Chưa có push điện thoại riêng: điện thoại thấy qua Inbox (reason clash); thêm kind push cần sửa `apps/core/crates/host-core/src/remote/push*.rs`.
- i18n: `i18n/handoff-clash-v122.ts` (`handoffMoveV122.*`, `v122.cross.*`). Test: `lib/{crossTouch,handoffMove,crossProjectParse}.test.ts`, Rust `handoff::tests`.

## Bất biến

- Compact (v51): chỉ submit 1 prompt handoff vào pane idle chủ nhân chọn; `/compact` và dòng resume tự gõ khi switch bật, dừng nếu gõ tay / huỷ / chờ 10 phút (docs §11x, `docs/core-principle.md`).
- `hand_back` từ DeepSeek submit đúng 1 prompt cố định (docs §11am).
- Không gửi prompt từ monitor; chỉ hành động do chủ nhân bấm.

## Liên kết

- i18n: `apps/web/src/features/agent-tools/i18n/`. Plan: `.planning/PLAN-v51-*.md`, `PLAN-v72-*.md`, `PLAN-v73-*.md`. E2E: `v51-compact`, `v89-session-tools`, `v104-turn-changes`, `v104-clash`.
