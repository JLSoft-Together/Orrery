# lookup-web: việc -> chỗ bắt đầu (web)

Tách từ `lookup.md`. Đường dẫn web tính từ `apps/web/src/`.

## Web

| Việc | Bắt đầu ở |
|---|---|
| State pane / tab / split | `features/workspace/stores/workspace.ts::useWorkspaceStore` |
| Terminal pane (xterm) | `features/workspace/components/TermPane.vue`, `composables/term/usePtySession.ts`, `lib/ptyClient.ts` |
| Footer chip, checklist cài đặt | `features/workspace/lib/footerChips.ts::planFooterChips`, `features/settings/lib/setupChecklist.ts` |
| Header pane, tín hiệu tab | `features/workspace/lib/paneHeadActions.ts`, `lib/tabSignals.ts` |
| Stage (danh sách agent, 1-2 pane) | `features/workspace/stores/stage.ts`, `lib/stage.ts`, `lib/stageList.ts`, `components/stage/StageList.vue` |
| Launcher, mẫu khởi chạy | `features/workspace/lib/launchTemplates.ts`, `components/LaunchPicker.vue` |
| Pick phần tử preview | `core/lib/preview.ts`, `features/agent-tools/lib/elementCrop.ts` |
| Gửi đoạn code đang chọn cho agent | `features/files/lib/sendSelection.ts`, `components/CodeEditor.vue` |
| Rail lọc session, menu Nhóm | `features/next/components/rail/LiveRail.vue`, `features/next/lib/railLive.ts` |
| Empty state | `core/components/EmptyState.vue` |
| Kết nối WS, event, Settings | `app/stores/connection.ts::useConnectionStore`, `core/stores/settings.ts`, `features/settings/components/index.ts` |
| Theme, token màu / shape | `core/lib/themes.ts::startTheme`, `style.css`, `themes.css` |
| Chuỗi i18n | `i18n/en.ts`, `i18n/vi.ts` (hoặc `i18n/` của feature) |
| Menu Claude / Codex trên terminal | `features/click-menu/lib/termMenu.ts::parseTermMenu` |
| Ctrl+K, Agent Map, UI next | `features/palette/components/CommandPalette.vue`, `features/map/components/AgentMap.vue`, `features/next/components/NextShell.vue` |
| Timeline subagent (G9), bảng Pipeline (G8) | `features/map/lib/subTimeline.ts`, `features/pipeline/lib/pipelineBoard.ts` |
| Dời file web, sửa import | `scripts/web-move.mjs`; luật tầng `importRules.test.ts` |

