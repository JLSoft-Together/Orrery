# web-pipeline: bảng Pipeline và gói việc (G8)

Đường vào: `apps/web/src/features/pipeline/index.ts` (`usePipelineBoardStore`). Mở bằng Ctrl+K "Bảng Pipeline" (`CommandPalette.vue`), dialog mount lazy ở `App.vue` (`lazyOverlay`).

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/pipeline/lib/pipelineBoard.ts::buildBoard` | thuần: `parsePipeline` (schema `~/.claude/jin/scripts/pipeline.mjs`, > 64 KB bỏ, mask + cắt 200, field lạ bỏ), `parseReportStatus`, `wpFilesOf`, `wpOfPane` (cwd `<repo>.wp/<n>-<slug>` hoặc nhánh `wp/<n>-*`), `mergeCommand` |
| `apps/web/src/features/pipeline/stores/pipelineBoard.ts` | đọc qua `readFile` / `listDir` / `logRefs` / `wtCompare` khi mở + nút làm mới + khi bộ pane đổi (debounce 800ms); thẻ tính lại từ pane / terminal / `agentStatus` sống |
| `apps/web/src/features/pipeline/components/PipelineBoard.vue` | 4 cột waiting / running / todo / done, waiting đứng đầu kèm lý do, vạch tiến độ, diff stat |
| `apps/web/src/features/pipeline/i18n/pipeline-g8.ts` | chuỗi `pipelineG8.*` |

## Bất biến

- Chỉ đọc. "Merge gói n" gọi `workspace.runScript(root, cmd, { typeOnly: true })`: shell mới, lệnh điền sẵn, chủ nhân tự Enter. `mergeCommand` từ chối `"`, `` ` ``, `$`, `!`.
- Cột: pha `done` -> done; `failed` -> waiting; pha hiện tại khi pipeline `waiting` / `stopped` -> waiting; `running` -> running. WP: report `DONE` hoặc nhánh đã merge -> done; `PARTIAL` / `BLOCKED` hoặc agent chờ -> waiting; có pane -> running; chỉ có spec -> todo.
- Chỉ liệt kê `.planning/wp/` phẳng (`WP-n.md`, `WP-n-report.md`); thư mục con theo đợt không đọc.
- Điện thoại chưa có (cần lệnh đọc trong `apps/core/crates/host-core/src/remote/role.rs` NEEDS quyền view); không polling, không event giao thức mới.

## Liên kết

- `web-monitor.md` (G9), `web-agent-tools.md` (PlanBoard cùng cách đọc `.planning`). Spec: `.planning/proposal-1412/chot-dot2-2026-12-15.md` mục G8.
