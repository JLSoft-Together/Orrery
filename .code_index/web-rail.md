# web-rail: rail, sidebar Workspace (sidebar bị NextShell CSS ẩn, chỉ còn giữ cho StageList v118)

Đường vào: `apps/web/src/features/rail/index.ts` (`useRail`, `useRailDrag`, `useClusterDrag`, `railModel`, `railMenu`). `WorkspaceSidebar.vue` do `WorkspaceView` nạp trực tiếp.

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/rail/components/WorkspaceSidebar.vue` | sidebar danh sách session / project |
| `apps/web/src/features/rail/components/RailClusterView.vue` | cluster, row, group head |
| `apps/web/src/features/rail/lib/railModel.ts` | model dòng rail (nhóm theo project / status) |
| `apps/web/src/features/rail/lib/railMenu.ts` | menu chuột phải |
| `apps/web/src/features/rail/composables/useRail.ts` | chọn nhiều, kéo thả, sắp xếp |

## Bất biến

- Thứ tự kéo thả lưu theo người dùng; không đổi thứ tự khi đang trỏ chuột vào (đóng băng).
- Phụ thuộc vòng: workspace <-> rail (store, `usePaneInfo`, `splitLayout`); next -> rail (LiveRail).

## Liên kết

- i18n: `apps/web/src/features/rail/i18n/`. UI next: `web-next.md`. E2E: `rail`, `rail-reorder`, `v103-rail`.

## F8 nhóm "Đã xong" (2026-12-14)

- `lib/finishedRows.ts` (thuần): row `idle`/`done` có dir + branch mà `merged(dir, branch) === true` -> `splitFinished`. Chưa biết trạng thái merge (undefined) thì không cất; asked/failed/working/starting/ended/parked không bao giờ cất. Session chạy lại thì state đổi nên tự ra.
- `LiveRail.vue`: `shownRows` bỏ hàng đã xong, section `data-rail-finished` thu gọn ở cuối (đang lọc thì không gom). Probe `wtCompare` mỗi 2 phút cho row worktree. `LiveRow` thêm `dir`, `worktree`.
- Công tắc `settings.foldMerged` (`ccm.rail.foldMerged`, mặc định bật) trong Settings > Workspace; i18n `railV92.finished*`, `railV92.foldSetting*`.
- Nguồn merge: `features/git/stores/merged.ts` (xem `web-git.md`).

## F6 nhóm "Theo việc" (2026-12-15)

- `lib/jobGroups.ts` (thuần): `groupByJob` (key không phân biệt hoa thường, "Chưa gắn" cuối), `allDone` (việc >= 2 pane agent, bỏ shell), `newlyDone` (cạnh chuyển sang xong hết; lần đầu thấy không toast), `stateDone` (done | idle).
- `composables/useJobDone.ts` (gọi trong `LiveRail.vue`): toast `jobF6.toastDone` "<việc>: 2/2 xong" đúng 1 lần mỗi lần chuyển.
- `RailGroup` thêm `job` (`core/lib/uiGeneration.ts`, chỉ còn type / key UI next); `railLive.ts::layoutOf` mode `job` (section `j:<key>`, đếm `xong/tổng`); menu Nhóm có "Theo việc". Nhóm "Đã xong" tách theo việc khi có nhãn; `history/components/AwaySummary.vue` chia done / waiting theo việc. i18n `rail/i18n/job-f6.ts`.
