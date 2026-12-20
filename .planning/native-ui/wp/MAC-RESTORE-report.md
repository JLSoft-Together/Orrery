# MAC-RESTORE report: khôi phục workspace lần trước trên mac (LAY-009 / LAY-010)

Không đổi Rust, không đổi ffi, không sinh lại binding. Logic quyết định viết lại bằng Swift thuần theo `core_vm::workspace::restore` (win không bị đụng).

## Đã làm

| Việc | Kết quả |
|---|---|
| Pref 3 chế độ | `RestoreMode` ask / auto / off, mặc định ask (như win). Key `ccm.workspace.restoreMode` là key pref chung đã có sẵn trong Settings (`PrefDefs` "restore", picker 3 chế độ `wsRestore.*` en + vi đã có). Bool `AppModel.restoreOnStart` chỉ là biến trong RAM, chưa từng persist nên không có gì để migrate; đã xoá, thay bằng `AppModel.restoreMode` đọc từ pref. |
| Nguồn "lần trước" | Tái dùng `SavedLayout`: `RestoreStore` lưu snapshot vào `ccm.mac.restore.last.v1`. Ghi khi layout đổi (gọi từ `pushCoreContexts`, chạy theo `refresh`, không timer mới, chỉ ghi khi groups / tree đổi, layout rỗng không ghi đè) và lúc thoát (`AppModel.stop()` gọi `finish`). |
| RunInfo | `ccm.mac.restore.clean.v1`: `finish` ghi cờ lúc terminate, `RestoreStore.init` đọc rồi xoá. `unclean` = có snapshot cũ mà không có cờ. `first` luôn true (mỗi lần mở app là một lần chạy). |
| Quyết định | `RestoreDecision.decide` y như `startup_plan`: off thì không; auto thì khôi phục thẳng; ask thì hiện picker; chỉ khi chưa có pane nào và không có overlay. `scheduleStartLayout` vẫn ưu tiên `layouts.startLayout` (layout người dùng đặt làm start), không có mới tới "lần trước". Vẫn chờ terminals từ monitor tối đa `startDeadline` 5 s như cũ. |
| Dialog | `RestorePickerDialog` (`DialogCard` size `.lg` 520, id `restore-picker`): mỗi project 1 dòng có checkbox + tên thư mục + số tab, tag "thư mục không còn" cho cwd đã mất (kiểm ngoài main thread), note "Lần trước app không tắt sạch" khi unclean, nút Tất cả / bỏ hết, Bỏ qua (esc), Khôi phục N tab / Chỉ khôi phục layout (Enter). 1 project thì không hiện checkbox. |
| Lọc theo project | `SavedLayout.filtered(choice, gone:)`: bỏ tab shell / session của project không chọn, bỏ shell của thư mục đã mất; layoutOnly bỏ shell; changes / files / log luôn giữ; số group giữ nguyên để `WorkspaceLayout.restore` tự remap tree. Tab session chỉ gắn lại nếu session còn sống (đã có sẵn trong `restore`). |
| Không submit prompt | Khôi phục chỉ dựng lại layout (`openLayout`): shell mở ở cwd cũ, không resume agent, không gửi prompt. Win cũng chỉ lưu `SavedTab::Session { id }` và `Shell { cwd }`, không lệnh resume, nên mac giống win. |

## Khác win (có chủ ý)

- Picker mac mặc định tick mọi project còn thư mục. Win chỉ tick sẵn khi unclean (`RestorePicker::set_unclean`), còn lại để trống.
- Crash lần trước thì win KHÔNG ép hỏi khi mode auto (`startup_plan`: `auto_restore` thắng, `unclean_flag = !auto && unclean`), nên mac cũng không ép; unclean chỉ hiện note trong picker ở mode ask.

## File

- Mới: `apps/mac/Sources/FeatureWorkspace/Model/RestorePlan.swift` (134 dòng), `RestoreStore.swift` (41), `RestorePickerModel.swift` (22), `Views/RestorePickerDialog.swift` (62), `Sources/Router/AppModel+Restore.swift` (46).
- Sửa: `Router/AppModel.swift` (294 dòng: case overlay `.restore`, `restore` store, `stop()` gọi `finish`), `Router/AppModel+Start.swift` (`scheduleStartLayout`), `Router/AppModel+Core.swift` (`restore.note`), `Router/RootView.swift` (case `.restore`), `OrreryUI/Resources/Localizable.xcstrings` (9 key `restore.*`, en + vi), `Package.swift` (SceneSnapshotTests thêm dep FeatureWorkspace).
- Test: `Tests/FeatureWorkspaceTests/RestoreTests.swift` (10 test), `Tests/SceneSnapshotTests/RestoreSceneTests.swift`.
- Index: `.code_index/mac-orca-workspace.md` (mục MAC-RESTORE), `mac-launch-tabs.md`, `_meta.md` (3 dòng cũ nhất chuyển sang `archive/_meta-2026-12-16.md` vì `_meta.md` vượt 8 KB).

## Chờ chủ nhân duyệt

Baseline snapshot mới (6 ảnh, vi + en x orrery-light / orrery-dark / galaxy, 900 px): `Tests/SceneSnapshotTests/baseline/restore-picker--*--900.png`.

## Kiểm

- `node scripts/mac-arch-check.mjs`: 25 violations (max 25).
- `npm run qa -- --no-native --no-cargo`: 6/6 pass. `node scripts/index-check.mjs`: 0 lỗi.
- `swift build --build-tests` scratch riêng: ok. `RestoreTests`: 10/10 pass. Full suite: xem dòng cuối bên dưới.
- Chưa chạy app thật, chưa đụng `~/Library/Application Support/ccm`, không commit.

## Việc sau (không bắt buộc)

- Chuyển nguồn sang `LastWorkspace` của core (ffi) nếu muốn dùng chung dữ liệu với win: cần export hàm thuần `last_projects` / `layout_for` (win đang giữ ở `apps/win/src/app/root_restore.rs`, chưa ở core-vm).
- Full suite: chưa chạy được ở lần cuối vì `OrreryUI/Kit/Icon.swift:112` (gói song song MAC-MCP-HEAD thêm `mcpMissing`) trùng raw value `puzzlepiece.extension` với `integrations` (dòng 117). 10 test RestoreTests và 6 baseline scene đã pass / ghi trước lúc đó. Cần chạy lại full suite sau khi gói kia sửa.
