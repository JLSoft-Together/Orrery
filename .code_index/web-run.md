# web-run: Run pane, preview XML / Drawable / Flutter, công cụ dự án

Đường vào: `apps/web/src/features/run/index.ts` (`RunPane`, `RunBadge`, `useRunStore`, `runBadge`, `handoffPaneFor`, `inRoot`, `RunSdkSettings`, `XmlPreviewSettings`). Dialog nặng (Env, I18n, Release, Strings, LibUpdates) nạp lazy trong `WorkspaceView.vue`; preview nạp trong `FilePane.vue`.

## File chính

| File | Vai trò |
|---|---|
| `apps/web/src/features/run/components/RunPane.vue` | pane chạy app, log, crash / ANR |
| `apps/web/src/features/run/stores/run.ts` | state các lần chạy, config, thiết bị |
| `apps/web/src/features/run/lib/runUi.ts` | định dạng / lọc log |
| `apps/web/src/features/run/lib/runCrash.ts` | đọc crash / ANR từ log |
| `apps/web/src/features/run/lib/layoutPreview.ts` | client preview XML Layout |
| `apps/web/src/features/run/lib/drawablePreview.ts` | preview Drawable |

## Bất biến

- Daemon layout chỉ warmup khi có tín hiệu XML Android, không bật sẵn.
- Config lạ (`trust-config`) và cài lại (`reinstall`) cần xác nhận native; từ điện thoại xác nhận trên điện thoại.
- `apps/web/src/core/lib/desktop.ts` import type từ `lib/layoutPreview`, `lib/drawablePreview` (client IPC).
- Lịch sử chạy (v112 X6): `components/RunHistoryDialog.vue` (list, ghim mốc, so sánh), `RunHistoryLog.vue` (log ảo hoá, đọc theo trang 1000 dòng), `lib/runHistory.ts` (`normalizeLine`, `compareRuns`, max 500 dòng khác), nút `data-run-history-open` ở `RunPane.vue`, i18n `i18n/run-v112.ts`.

## Liên kết

- Phía desktop: `core-desk-run.md`, `shell-hosts.md` (`host_run.rs`). i18n: `apps/web/src/features/run/i18n/`. Plan: `.planning/PLAN-v31-*.md`, `PLAN-v32-*.md`. E2E: `run-pane`, `layout-speed`, `flutter-preview`, `drawable-preview`.

## Kiểm file build + so 2 bản (G15, G20)

- `components/RunBuildCheck.vue` (chip ok/warn/fail/unknown icon + chữ, nút "Bỏ qua lần này", tự kiểm khi session có `apk.path`), `BuildCheckDialog.vue` (bảng Mục kiểm / Kết quả / Chi tiết / Nguồn, file build, tab Kết quả | So sánh), `BuildCompare.vue` (2 select, bảng delta, dòng xấu đi in đậm + icon + chữ, bấm dòng xem diff manifest / file mới, chép tóm tắt).
- `lib/buildCheck.ts`: bridge `desktop.build*`, state `results` / `checking` / `buildUi`, `runBuildCheck`, `isBlocked`, `worseFirst`, `metricValue`, `metricDelta`. `lib/apkOffer.ts`: auto offer chờ kiểm, fail thì toast `buildCheck.blocked`. `RunApkOffer.vue` khoá nút Gửi khi `isBlocked`.
- `RunPane.vue`: kéo thả .apk/.aab vào pane mở dialog (`pathsForFiles`). Types `packages/shared/src/buildCheck.ts`. i18n `i18n/build-v120.ts`.

## Release (G14, G16, G22, G23)

- Nút `ReleaseToolsButton.vue` ở header RunPane (thêm nút Dừng khi có build release đang chạy), dialog lazy `ReleaseToolsDialog.vue` 3 tab; các panel tách riêng để G13 (bảng Release) gói lại: `ReleaseBuildPanel.vue`, `ReleaseSendPanel.vue`, `QaChecklistPanel.vue`, `ReviewChip.vue`.
- lib thuần có test `lib/releaseTools.test.ts`: `releaseBuild.ts` (bridge, `canBuild`, `parseStart`, `deltaText`, `liveRelease`), `releaseSend.ts` (`sendCaption`, `targetState`), `reviewStatus.ts` (cache `reviewCache`, `isOverdue` 3 ngày, `tagName` chỉ hiển thị), `qaChecklist.ts` (`counts`, `groupByScreen`, phiên lưu localStorage `ccm.qa.session:<root>`).
- Gửi điện thoại: mọi APK trong bảng Release qua `sendFile({to:'phone', version, changelog})` (`phoneVersion`, `phoneNotes` max 240), lỗi theo `releaseTools.send.phoneErrors.*`; core-desk chạy build check cached rồi host `remote.offerFile` (`apps/core/crates/host-core/src/remote/offer_apk.rs`, relay `apk_relay.rs`). Run pane vẫn `offerSession`. Types `packages/shared/src/releaseBuild.ts`, i18n `i18n/release-v120.ts`, `run.fail.timeout`.

Tab Bảng Release (G13, `ReleaseBoardPanel.vue`, `lib/releaseBoard.ts`): `release-board.md`.
