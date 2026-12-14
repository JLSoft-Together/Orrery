# web-monitor: Monitor, Agent Map, Board, History, Usage

Đường vào: `apps/web/src/features/monitor/index.ts` (`ContextGauge`, `useAgentStatusStore`, `useSnoozeStore`, `useSensitiveStore`, `useSessionActions`, `sortSessions`), `apps/web/src/features/map/index.ts` (`mapTree`, `buildNav`). App nạp lazy `MonitorView`, `CompactView`.

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/monitor/components/MonitorView.vue` | màn Monitor: Board khi `ui.sessionTab` null (hoặc Office khi bật), có sessionTab thì SessionCard + AgentMap kèm nút Quay lại (Esc) |
| `apps/web/src/features/monitor/components/SessionCard.vue` | thẻ session |
| `apps/web/src/features/monitor/lib/monitorRows.ts` | sắp xếp / nhóm dòng session |
| `apps/web/src/features/monitor/composables/useSessionActions.ts` | focus, mở, snooze, dọn |
| `apps/web/src/features/map/components/AgentMap.vue` | Agent Map (Vue Flow): main -> sub-agent, peer edge |
| `apps/web/src/features/monitor/components/ModeBar.vue` | tab Board / Office (chỉ khi `officeEnabled`), nhóm + lọc project của Board |
| `apps/web/src/features/map/components/BoardCard.vue` | thẻ Board; chip subagent mở cây agent (`openSessionTab`) |
| `apps/web/src/features/monitor/composables/useBoardFocusReturn.ts` | quay từ cây agent về Board: focus `[data-board-card=<id>]` cũ, mất thì thẻ đầu, không có thì vùng Board (`boardFocusTarget` trong `map/lib/boardV95.ts`) |
| `apps/web/src/features/map/lib/mapText.ts` | chữ cho Agent Map |
| `apps/web/src/features/map/components/AgentTimeline.vue`, `lib/subTimeline.ts::buildTimeline` | G9: nút Cây / Thời gian ở thanh Quay lại của `MonitorView.vue`; mỗi main agent một làn, subagent là thanh (icon + chữ trạng thái, hover: thời lượng, số tool, file từ `tool.span`); bấm thanh -> `TimelineChatDialog.vue` tới lượt qua `chat/turnAt.ts::findTurnAt` (duyệt `page` ngược tới prompt `at` <= lúc subagent bắt đầu); cull khi > 200 thanh; không hiện token |
| `apps/web/src/features/history/components/HistoryView.vue` | heatmap, timeline, tool stats, tìm prompt |
| `apps/web/src/features/history/stores/history.ts` | dữ liệu History, Away summary |
| `apps/web/src/features/usage/components/UsageView.vue` | chi phí / token theo ngày, model, project, limit plan |
| `apps/web/src/features/usage/stores/usage.ts` | store usage (từ event `usage.*`) |
| `apps/web/src/features/quota/forecast.ts` | dự báo quota |

## Bất biến

- `MonitorMode` = `board` | `office` (lưu `sky` cũ về `board`); Alt+1 / Alt+2, Alt+2 chỉ khi bật Office. Tab Quỹ đạo và WaitingStrip đã bỏ (v115).

- Agent Map cập nhật node tăng dần, không dựng lại cả đồ thị mỗi event; activity list có giới hạn (~200-500).
- Không hiện token count khi không có dữ liệu tin cậy.
- map và monitor import sâu lẫn nhau (chưa qua index vì sẽ tạo vòng).
- Test Office đọc `AgentMap.vue?raw` (`apps/web/src/features/office/components/officeView.test.ts`).

## Liên kết

- Phía core: `core-monitor.md`, `protocol.md`. i18n: `apps/web/src/features/monitor/i18n/`, `features/map/i18n/`. Office: `office.md`. E2E: `agent-map`, `v76`, `v79-shots`.
