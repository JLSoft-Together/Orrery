# COMMITS chờ (v111, nhánh feat/new_feat_2311)

## 1. Bug hide / restore (chưa commit: classifier chặn, chờ chủ nhân)
Files: apps/shell/src/window.rs, apps/shell/e2e/window-restore.cjs, apps/shell/e2e/run.cjs, scripts/qa-fast.mjs (kèm E2E_MAP v111 của WP-111q), docs/qa/bug-hide-restore/, .planning/wp/WP-bug-hide-restore-report.md (.code_index đã vào 2c0de5db)

```
fix(shell): refit the main webview after restoring a minimized window

Keeping the webview at its last size while minimized skewed tauri's child
webview autoresize ratio, so after the second minimize the restored webview
grew to about 12844x38926 and covered the window. The first Resized after a
restore now sets the webview bounds back to the client area. Adds the
window-restore E2E.
```
