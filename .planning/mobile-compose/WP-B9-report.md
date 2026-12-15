# WP MC-B9 report: feature/prompts (saved prompts: strip, sheet, save / delete, scope, lỗi)

Worktree `.claude/worktrees/mc-b9`, nhánh `wp/mc-b9`. Chưa commit.
`./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh: 890 test toàn app, 0 fail (WP này thêm 44 test: 12 domain + 16 ViewModel + 10 Robolectric + 3 kit chip + 3 ảnh prompts).

## File mới (dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/prompts/`)

- `domain/PromptModel.kt`: `SavedPrompt` (id, title, body, scope, text, missing, local, `kind` tuỳ chọn, `extra` = mọi field lạ giữ nguyên), `PromptDraft` (+ `of(prompt)` giữ `kind`), `PromptList` (take 200, hidden, more), `draftError`, `scopeTarget`, hằng giới hạn (title 80, body 4000, composer 2000).
- `domain/PromptInsert.kt`: `insertAtCursor` (port 1:1: glue 1 dấu cách nếu trước con trỏ không phải khoảng trắng, thay vùng chọn, null nếu vượt 2000).
- `domain/PromptFailure.kt`: `PromptFailure(code, command?)`, `promptFailureText` (secret / invalid-title / invalid-body / too-many / not-found / denied / còn lại `prompts_err_io`; lỗi transport qua `commandMessage` của B1).
- `data/PromptsSource.kt` (feed + commands + events của máy, như `ChatSource`), `data/PromptsApi.kt` (`prompts.list {paneKey}`, `prompts.save`, `prompts.delete {promptId}`; đọc reply `cancelled` / `confirm` / `data` / `data.ok=false` y hệt `ViewerApi.call`).
- `ui/PromptsViewModel.kt` (~110 dòng): `PromptsUi(available, status, list, canWrite)`, load theo cap, reload khi event `prompts` / `hello`, generation chống ghi đè, `save` / `delete` / `requireWrite`, `runner` (toast).
- `ui/PromptStrip.kt`: `PromptStripContent` (stateless, dùng cho ảnh), `PromptStrip` (nối VM + sheet).
- `ui/PromptSheets.kt`: `PromptActionsSheet` (Edit / Delete), `PromptDeleteDialog`, `PromptEditorSheet` + `PromptEditorBody` (title, body, chip scope, lỗi inline, nút Save).
- `api/PromptsEntry.kt` (`Strip(machineId, paneKey, root, enabled, onInsert, onToast)`), `api/PromptInsert.kt` (`insertPromptText`, `PromptInsertion`: chat dùng để chèn tại con trỏ).
- `di/PromptsModule.kt` (implements `PromptsEntry`, tạo VM key `prompts-<machine>-<pane>`).

Test: `feature/prompts/{PromptsFixtures, PromptModelTest, PromptsViewModelTest, PromptsStripUiTest, PromptsScreenshotTest}.kt`, `core/kit/KitChipScreenshotTest.kt`.
Ảnh: `prompts_{light,dark}_en.png`, `prompts_light_vi.png` (strip + editor trong một ảnh), `kit_chip_{light,dark}_en.png`.
Chuỗi: không thêm gì, dùng lại toàn bộ key `prompts_*` / `err_denied` / `role_need_full` có sẵn trong `strings_arb.xml`.

## Hành vi

- Strip nằm trên ô nhập của chat composer (trước chip gợi ý). Ẩn hẳn và KHÔNG gửi lệnh nào khi hello thiếu cap `prompts`; cap tới muộn thì load lần đầu lúc đó. Đang loading thì không vẽ (không giật layout).
- Chip: tên prompt (max 220dp, cắt ba chấm), viền accent nếu `local`. Chạm = chèn `text ?: body` tại con trỏ (không bao giờ gửi). Quá 2000 ký tự thì giữ nguyên nháp + toast `prompts_too_long`. Có `missing` thì chèn như đã viết + toast `prompts_missing`. Ghi chú "N on the computer only" / "N more on the computer" cuối strip.
- Load lỗi: chip Retry, nút "New prompt" mờ.
- Long press chip -> sheet Edit / Delete; Edit mở editor với body thô (chưa điền biến) và cùng `promptId`; Delete hỏi xác nhận rồi `prompts.delete`.
- Editor: title max 80, body max 4000 (cắt khi gõ), chip scope "All projects" / "This project" chỉ hiện khi có root (`tab.project ?: pane.cwd`) hoặc prompt đã có scope riêng. Kiểm hợp lệ trước khi gửi; lỗi desktop (secret, too-many...) hiện inline trong sheet, sheet không đóng. Save thành công: đóng sheet, toast `prompts_saved`; reload danh sách.
- Payload đúng Flutter: save `{promptId?, title(trim), body, scope}`, delete `{promptId}`, list `{paneKey}`. `kind` chỉ thêm vào payload khi prompt đang sửa đã có `kind` (G4); mặc định không có.
- Role: composer chat vẫn là role `chat`; chip chèn cần `canChat`. Add / Edit / Delete cần role `full` (cùng luật desktop trong `remote-integration.md` §4): bấm bị chặn bằng toast `role_need_full` và VM chặn lần nữa (`save` trả `role_need_full` cho sheet). Không gửi lệnh nào khi bị chặn.

## Sẵn cho MC-G4

`SavedPrompt.kind` + `extra` (field lạ/tuỳ chọn giữ nguyên, kể cả `pinned`, `vars`...) và `PromptDraft.kind` giữ `kind` khi sửa. Chưa có UI G4. G4 nên thêm lọc `kind == "command"` ở domain (hiện strip hiện mọi prompt như Flutter).

## Khác Flutter

- Role gate mới: Flutter để desktop từ chối `prompts.save/delete` của phone không `full` và hiện `err_denied`. Kotlin chặn trước bằng `RoleGate` (toast `role_need_full`).
- Không lọc / sắp xếp phía client: desktop đã lọc theo `paneKey` (counter `hidden`) và trả thứ tự đúng; Flutter cũng vậy. Test "scope filter" thành test `scopeTarget` (chip scope), không có "sort".
- Terminal input bar: Flutter KHÔNG có saved prompts ở terminal, chỉ ở chat composer, nên không đụng `feature/terminal/**`.
- Ô nhập composer chuyển sang `TextFieldValue` (cần con trỏ để chèn); hành vi cũ không đổi (cắt 2000, xoá khi gửi, `rememberSaveable`).
- Sheet editor không có đếm ký tự (Flutter `maxLength` hiện bộ đếm); chỉ cắt cứng.
- Ảnh prompts ghép strip + editor body trong một khung (editor thật là `ModalBottomSheet`, Roborazzi không chụp được cửa sổ modal). Chưa xem ảnh bằng mắt (hook giới hạn ảnh), chỉ `verifyRoborazziDebug`.

## Hunk ở file dùng chung / file của feature khác

- `core/di/AppGraph.kt` (2 hunk): import `feature.prompts.di.PromptsModule`; thêm `val prompts: PromptsModule by lazy { PromptsModule(host, machines) }` sau `queue`.
- `core/nav/AppNav.kt`, `remote/command/**`: KHÔNG sửa.
- `core/kit/OrreryFilterChip.kt`: thêm tham số `enabled = true`, `onLongClick = null` (`combinedClickable`), alpha 0.5 khi tắt, label `maxLines = 1` + ellipsis. Mặc định không đổi hình, `verifyRoborazziDebug` toàn app xanh (ảnh monitor / workspace không đổi).
- `core/kit/OrreryTextField.kt`: thêm overload nhận `TextFieldValue` (cùng style, không có leading / trailing).
- `feature/chat/ui/ChatComposer.kt` (5 hunk): `ComposerSlots.prompts: (@Composable (onInsert: (String) -> Boolean) -> Unit)? = null`; state ô nhập thành `TextFieldValue` (`rememberSaveable` + `TextFieldValue.Saver`); gọi `slots.prompts` ngay sau `slots.strip`, onInsert dùng `insertPromptText` + đặt con trỏ; `onValueChange` cắt ở `COMPOSER_MAX`; xoá nháp so `field.text`; thêm 3 import.
- `feature/chat/ui/ChatSendScreen.kt` (3 hunk): class `PromptSlotArgs(root, enabled, onInsert, onToast)`; tham số mới `prompts: (@Composable (PromptSlotArgs) -> Unit)? = null` của `ChatFullScreen`; trong `ComposerSlots(...)` thêm `prompts = composerSlots.prompts ?: prompts?.let {...}` (enabled = `role.canChat`, toast = `vm.runner::toast`).
- `feature/chat/ui/ChatUi.kt` (2 hunk): `ChatContent.root: String? = null` (default nên test cũ không đổi), builder điền `tab.project ?: pane.cwd`.
- `feature/chat/di/ChatEntries.kt` (1 hunk): `ChatFullScreen(..., prompts = { a -> graph.prompts.Strip(...) })`.
- Không để lại chỗ trống cho B8: `ComposerSlots.leading/trailing/strip` giữ nguyên; B8 chỉ cần merge thêm field vào cùng class (hunk 1 của `ChatComposer.kt` và `ChatSendScreen.kt` có thể chạm nhau).

## Emulator

Không verify được trên emulator: `fake_gateway` (`apps/mobile/rust/tests/common`, `examples`) không có `caps` (không có cap `prompts`) và không có `chat` trong hello, nên chat screen và strip không bao giờ hiện (strip đúng spec là ẩn). Không có thiết bị `adb` đang chạy; không khởi động emulator vì chỉ chứng minh được app khởi động (B4b đã làm). Dựa vào 10 test Robolectric (chèn vào composer thật, sheet edit / delete / add, lỗi desk, role) + 16 test VM. Cần máy thật / gateway có `chat:1` + cap `prompts` để xem tay. Không có gateway, reverse, `.jin/qa/adhoc` hay ảnh tạm cần dọn.
