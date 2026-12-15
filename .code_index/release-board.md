# Bảng Release (G13)

Một tab "Bảng" đầu tiên trong dialog Release: version + commit từ tag (feat / fix / khác), 4 bước Check, Bump patch, Build, Gửi, và trạng thái gom từ các nguồn đã có. Logic ở Rust (dùng lại cho GPUI), Vue chỉ vẽ.

Đường vào: `apps/core/crates/core-desk/src/release_board/mod.rs::register` (gọi từ `Desk::standard`), web `apps/web/src/features/run/components/ReleaseBoardPanel.vue`.

## File chính

| File | Nội dung |
|---|---|
| `apps/core/crates/core-desk/src/release_board/mod.rs` | 3 kênh `ccm:release-board`, `ccm:release-bump-plan`, `ccm:release-bump-apply`; `board` gọi kênh cũ qua `Caller` (`release-build-plan`, `build-history`, `release-review-list`, `qa-checklist-load`, `qa-scn-list`, `qa-case-list`, `qa-watch-state`), `latest_qa_run` đọc `.jin/qa/runs/<stamp>/QA.md` mới nhất |
| `apps/core/crates/core-desk/src/release_board/board.rs` | thuần: `compose(Sources)`, `steps` (check / bump / build / send: done, ready, wait, warn, fail), `version_label` (khớp `versionLabel` web cho review), `parse_qa_result` |
| `apps/core/crates/core-desk/src/release_board/bump.rs` | thuần: `next_name` (patch +1, chỉ số), `bump_pubspec`, `bump_gradle` (Groovy / KTS, chỉ giá trị viết thẳng), `plan_for` chọn nguồn giống `release_check::scan::scan_app`, `same_from` |
| `apps/core/crates/core-desk/src/release_board/commits.rs` | `read(dir)`: `git describe --tags --abbrev=0`, `log --no-merges` max 200, `rev-list --count`; `group`, `kind_of` (conventional commit) |
| `apps/core/crates/ui-api/src/release_board/{mod,types}.rs` | typed: `ReleaseBoardReq`, `ReleaseBumpReq`, `ReleaseBumpApplyReq`; Resp `ReleaseOutcome<ReleaseBoard>` / `ReleaseOutcome<ReleaseBump>` (`Board*`, `BumpLine`); TS ở `packages/shared/src/gen/` |
| `apps/core/crates/ui-api/tests/contract_release_board.rs` | so cũ / typed, fixture `tests/contract/ccm_release-b*.json`, `inline()` bảng đủ dữ liệu + apply thành công |
| `apps/core/crates/host-core/src/text/host_extra.rs::release_bump`, `apps/core/crates/host-core/src/hosts/extra.rs` | hộp xác nhận native `release.confirmBump` (diff + "không tạo commit") |
| `apps/web/src/features/run/lib/releaseBoard.ts` | bridge + tone thuần (`stepState`, `buildTone`, `qaTone`, `scnTone`, `caseTone`, `crashTone`, `versionText`, `commitGroups`), test `releaseBoard.test.ts` |
| `apps/web/src/features/run/components/ReleaseToolsDialog.vue` | tab `board` mặc định khi có `releaseBoard`; Check đóng dialog rồi mở `ReleaseCheckDialog` (`ui.releaseCheck`), Build / Gửi chuyển tab |

## Bất biến

- Bump ghi file chỉ sau `release.confirmBump` trả `true`; không host (dev serve) thì `cancelled`. Apply tính lại plan từ đĩa, `from` khác thì `changed`. Không bao giờ commit.
- Bump chỉ sửa đúng dòng version (giữ CRLF, comment); versionCode / versionName là biểu thức (`flutter.versionCode`, biến) thì `not-literal`, tên có hậu tố (`-beta`) thì `not-semver`.
- Nguồn nào không có / lỗi thì mục đó `null`, UI hiện "Chưa có"; không đoán số. Crash watch là toàn app (không lọc theo package).
- Review khớp `app = root` + `label` "name (code)" như `ReviewChip`; build gần nhất = entry `build-history` đầu tiên có `path` nằm trong `dir` của app.
- Số trong Resp là `f64` / `u32`: typed trả `38.0` cho code, JS đọc như 38.

## Liên kết

- Spec: `.planning/proposal-1412/chot-dot2-2026-12-15.md` mục G13. Panel con: `core-desk-run.md` (G14, G16, G22, G23), `web-run.md`, `ui-api-misc.md`.
- GPUI: chưa có màn Run (P9 trong `.planning/native-ui/PLAN-native-ui.md`), view Bảng Release thêm ở đó, đọc 3 kênh typed trên.
