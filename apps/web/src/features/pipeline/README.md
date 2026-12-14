# pipeline

Bảng Pipeline và gói việc (G8): Kanban waiting / running / todo / done từ `.planning/pipeline.json`, `.planning/wp/WP-n*.md` và worktree `wp/*` của project các pane đang mở.

- Đường vào: `@features/pipeline` (`usePipelineBoardStore`); `components/PipelineBoard.vue` mount lazy ở `App.vue`, mở bằng Ctrl+K "Bảng Pipeline".
- File chính: `lib/pipelineBoard.ts` (parse + dựng thẻ, thuần), `stores/pipelineBoard.ts` (đọc file qua `readFile` / `listDir` / `logRefs` / `wtCompare`).
- i18n: `i18n/pipeline-g8.ts`.
