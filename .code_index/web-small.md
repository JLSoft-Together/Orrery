# web-small: feature nhỏ (click-menu, palette, resources, chat, shortcuts...)

| Feature | Đường vào | File chính | Ghi chú |
|---|---|---|---|
| click-menu | `apps/web/src/features/click-menu/index.ts` | `lib/termMenu.ts::parseTermMenu`, `composables/useTermMenu.ts`, `stores/menuQueue.ts`, `stores/inbox.ts` (đều dưới `apps/web/src/features/click-menu/`) | trả lời menu Claude / Codex bằng chuột + Inbox "Chờ trả lời" (v100); G1 Hàng chờ chủ nhân: `lib/waitQueue.ts` (xếp hàng, cộng thời gian chờ theo project / ngày, key `ccm.waitDays.v1` giữ 14 ngày, `ccm.waitQueue.open.v1`), `stores/waitQueue.ts` (dùng lại `useInboxStore().items`, 1 timer chung `now`, cộng mỗi 10s), `components/WaitQueuePanel.vue` (panel phải, mount lazy ở `App.vue`, bật từ nút trong InboxPanel hoặc Ctrl+K), phím `wsOldestWait` = Cmd+J (mac) / Ctrl+Alt+J (Ctrl+J trần là xuống dòng trong terminal) xử lý ở `useInboxGlobal.ts` |
| palette | `apps/web/src/features/palette/index.ts` | `components/CommandPalette.vue`, `lib/paletteSearch.ts`, `lib/paletteKey.ts`, `lib/transcriptSearch.ts`, `composables/useTranscriptSearch.ts`, `components/TranscriptResults.vue`, `components/TranscriptChatDialog.vue` | Ctrl+K, tiền tố `>` `@` `#` `:`; `>t ` tìm trong transcript (WS `transcriptSearch.*`, Enter mở chat tới lượt = offset dòng prompt, Shift+Enter shell gõ sẵn lệnh resume không Enter) |
| resources | `apps/web/src/features/resources/index.ts` | `stores/resources.ts`, `lib/resources.ts`, `lib/devTools.ts` | CPU / RAM / port theo session, DevTools (JWT, base64...), Diagnostics |
| chat | `apps/web/src/features/chat/ChatView.vue` | `feed.ts` (`seek`), `model.ts`, `markdown.ts`, `commitSessions.ts::useCommitSessions`, `CommitChips.vue`, `ChatDialog.vue` | chat view của session (v109); chip commit -> session + mở chat đúng lượt (v111 G4) |
| shortcuts | `apps/web/src/features/shortcuts/useShortcuts.ts` | `bindings.ts`, `defaults.ts`, `MruSwitcher.vue` | phím tắt tuỳ biến, MRU |
| secretGuard | `apps/web/src/features/secretGuard/secretGuard.ts` | `SecretGuardDialog.vue` | chặn commit / push có token (v109 C1) |
| shellDone | `apps/web/src/features/shellDone/shellDone.ts` | `useShellDone.ts` | toast lệnh shell xong (OSC 633) |
| termSearch | `apps/web/src/features/termSearch/search.ts` | `TermSearchPanel.vue`, `registry.ts` | tìm trong terminal |
| diffComments | `apps/web/src/features/diffComments/diffComments.ts` | `store.ts`, `DiffCommentBar.vue` | bình luận trên diff |
| shareMode | `apps/web/src/features/shareMode/useShareModeKey.ts` | `ShareBar.vue`, `ShareModeChip.vue` | che nội dung khi chia sẻ màn hình |
| footerSys | `apps/web/src/features/footerSys/store.ts` | `FooterSysChip.vue`, `format.ts`, `slots.ts` | chip CPU / RAM + slot agent ở footer (G7): vàng >= 70%, đỏ >= 90% (`sysLevel`); `slotCap(threads, totalBytes)` lặp công thức `limits.mjs` (min(6, threads90%/2, RAM90%/2 GB)); số agent working do cha truyền qua `workspace/composables/useAgentSlots.ts` (`railStateOf` working / subagents, nhóm theo project) vào props `slotsUsed` / `slotProjects`, tooltip chia theo project; chỉ hiển thị, không polling mới, chưa có `/load` Telegram |
| notify | `apps/web/src/features/notify/badge.ts` | `grouping.ts`, `useTaskbarBadge.ts`, `projectLevel.ts`, `stores/projectNotify.ts`, `trayWaiting.ts`, `useTrayWaiting.ts` | badge taskbar, gộp thông báo, mức thông báo theo project (all / waiting / off), list tray chờ bạn |
| deepseek | `apps/web/src/features/deepseek/index.ts` | `store.ts`, `gate.ts`, `SettingsDeepSeek.vue` | tạm dừng, bật bằng `CCM_DEEPSEEK_FEATURE=1` |
| usage Nhịp, chi phí ngày | `apps/web/src/features/usage/components/UsageRhythm.vue`, `usage/lib/rhythm.ts::rhythmGrid`, `UsageDayCost.vue` | tab Nhịp 7x24 theo giờ máy, công tắc ẩn dưới 2 phút (`SHORT_SESSION_MS`) | lưới đếm session theo `startedAt`; ô là nút, có số, không chỉ màu |
| nhãn Máy / Của tôi | `apps/core/crates/core-store/src/persist/origin.rs::classify`, `apps/web/src/core/lib/sessionOrigin.ts`, `core/stores/originFilter.ts`, `core/components/OriginChips.vue` | `SessionRecord.origin` (core điền khi `list()` và `record_of`); History mặc định `mine`, Usage mặc định `all` | Usage chỉ có cwd nên dùng `isMachineCwd` (khớp `temp_cwd` bên Rust); "Ẩn Máy cũ" chỉ đặt `purgedBefore` (7 ngày), không xoá file |
| chip context / chi phí pane | `apps/web/src/features/workspace/components/term/SessionLoadChip.vue`, `workspace/lib/sessionChip.ts::chipState` | vàng ở 70% ngưỡng, đỏ ở 100%; context = `ccm.contextWarn`, chi phí = `ccm.costWarn` | chỉ hiện số đo thật (`contextTokens`, `costUsd` của status line); chưa có số ước lượng từ kích thước transcript; nút Chuyển phiên (G3) chưa thêm |

## Bất biến

- click-menu: app không tự trả lời menu; mọi phím gõ vào pane đi sau một thao tác của chủ nhân (docs §11as). Fixture `apps/web/src/features/click-menu/lib/__fixtures__/term-menu` do E2E `v100-menu-*.cjs` đọc.
- secretGuard / shareMode: che trước khi hiển thị, không lưu giá trị gốc.
- chat `focusTurn`: op `seek` trả trang kết thúc ở lượt đó, `pinned` thì không poll; "Mới nhất" bỏ log cũ rồi tải trang live. Lượt = offset dòng prompt, trùng `seq` của item `me` (`u:<offset>`).
- Nhãn Máy chỉ phân loại: ghi cả 3 luật (cwd tạm, tên `e2e*` / `WP-n`, nhánh `wp/*`) trong `origin.rs`; tên mặc định `<project>-<hex>` KHÔNG tính là Máy (sẽ ẩn nhầm session thật).
- Feature nhỏ không import feature khác trừ qua `index.ts`.

## Liên kết

- Phía core: `core-toast-bridge.md` (toast menu), `core-desk-preview.md` (secrets). E2E: `v100-menu-*`, `v109-*`.
