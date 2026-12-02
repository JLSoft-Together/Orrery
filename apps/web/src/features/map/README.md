# map

Agent Map (Vue Flow: MainNode, SubPill, PeerEdge, TreeEdge) và Board (SessionBoard, BoardCard, BoardDone).

- Đường vào: `@features/map` (`mapTree`, `buildNav`, `parseGroupBy`...). MonitorView nạp `AgentMap`, `SessionBoard` trực tiếp.
- File chính: `components/AgentMap.vue`, `components/BoardCard.vue`, `lib/mapText.ts`.
- `features/office/components/officeView.test.ts` đọc `components/AgentMap.vue?raw`.
- i18n: `i18n/{map-v47,peer-map-v54,peer-v54,peer-ws-v54,board-v95}.ts` import tĩnh trong `src/i18n/{en,vi}.ts`.
