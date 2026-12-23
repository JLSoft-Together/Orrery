# MAC-B3: báo cáo

## Nguyên nhân (lỗi app, cầu AX đọc focus đúng)

1. Tab trong dialog: máy để Keyboard navigation tắt (`defaults read -g AppleKeyboardUIMode` không có key). Control kit dùng `.focusable(interactions: .activate)` nên không nhận focus; Tab từ NSTextField không có key view kế. Probe trên QA cũ: mở dialog có `textfield` focused, sau Tab không node nào focused. Thử cho control `.focusable(true)` thì SwiftUI kẹt ở item đầu qua 7 lần Tab, nên phải tự quản vòng Tab.
2. Đóng command palette (Cmd+K) làm mất focus dòng Search của rail: first responder rơi về `NSWindow`.
3. Đóng dialog: first responder rơi về `NSHostingView` cha (log tạm trong `FocusReturn`, đã gỡ).
4. Dòng rail được trả focus không có test id nên kịch bản không thấy.

## Đã đổi (`apps/mac/Sources`)

- `OrreryUI/Focus/DialogRing.swift` (mới): vòng stop theo thứ tự hàng, `dialogStop`, `dialogRegister`.
- `OrreryUI/Focus/DialogKeys.swift` (mới): Tab / Shift+Tab / Space / Esc cho dialog trên cùng; dialog không có ô nhập thì card giữ first responder (không vẽ ring).
- `OrreryUI/Focus/FocusReturn.swift` (mới): nhớ và trả focus.
- `OrreryUI/Focus/KitFocus.swift`: `kitFocusable` trong dialog thành stop; ngoài dialog như cũ.
- `OrreryUI/Kit/`: `Dialog.swift:46` gắn ring; `Button`, `SwitchKit`, `Toggles`, `CheckKit`, `Controls`, `Tabs`, `SecretField`, `TextField`, `KeyField`, `TextArea` đăng ký stop; `CommandPalette.swift:174` `.kitFocusReturn()`.
- `FeatureWorkspace/Views/LayoutsDialog.swift:51,68`: id `layouts-save`, `layouts-close`.
- Ngoài danh sách phạm vi của brief, mỗi file 1 dòng: `FeaturePalette/PaletteView.swift:41` (trả focus), `FeatureRail/Views/RailView.swift:222` (id `kit.row.rail-<icon>`).
- Test: `OrreryUITests/DialogFocusTests.swift` (mới, 6 test).
- `.code_index/mac-focus.md` cập nhật. Không sửa `_meta.md` theo `rules.md`.

## 3 test node đỏ

- `mcp-matrix.test.mjs`: test cũ. `af0ccb689` đổi key `open_session` sang `preset`, `cwd` (khớp `core-desk/src/mcp/open.rs`). Sửa assert.
- `shots.test.mjs` `git-log`: test cũ. `fd6f934b4` cố ý thêm `win` cho `git-log` (scene có trong `apps/win/tests/scene_support/orca.rs`). Thay bằng scene giả chỉ mac, phải bị loại khỏi win.
- `shots.test.mjs` `<= 400`: dữ liệu sai. Giới hạn từ `SPEC-09-testing-qa.md:480` (400 PNG mỗi nền tảng, repo 30 MB); cùng spec chỉ cho theme cũ chụp 5 scene tiêu biểu, nhưng `full` chụp mọi scene (win 605). Thêm `legacyScenes` vào `scenes.json`, lọc trong `shots.mjs`: win 381, mac 84. Giữ 400. 5 scene do con chọn, chủ nhân duyệt.

## Kiểm (số thật)

- Swift: `full-test.sh` 2516 test, 0 fail, 20/20 bundle (gồm `OrreryUITests`, `OrreryUISnapshotTests`). Không ảnh baseline nào đổi trong git. Lượt giữa chừng `FeatureNotifyTests` crash (weak ref tới window đang dealloc), đã sửa.
- `node --test`: 53 pass, 0 fail.
- Lint: `native-arch-check` 0, `lint-ui-strings` 0, `lint-feedback` 0. `index-check` 1 lỗi có sẵn: `CLAUDE.md` 7.7 KB vượt 7.5 KB (ngoài phạm vi).
- App QA build mới: BUILD SUCCEEDED.

## E2E (app QA, lượt cuối)

| Kết quả | Số | Kịch bản |
|---|---|---|
| đạt | 17 | gồm `a11y-keyboard-only`, `settings-pages`, `mcp-tools-matrix` |
| lỗi | 0 | |
| bỏ qua | 10 | `shots-sample`, `remote-host-real`, 3 `sample-*`, `telegram-paired-submit`, `telegram-send-button`, 3 `toast-reply*` |

Lượt đầu trong phiên: `settings-pages` lỗi timeout (scroll không cuộn) và `mcp-tools-matrix` bỏ qua ("needs the core handle"); lượt cuối cả hai đạt. Chập chờn, chưa sửa (`MAC-B1-report.md:28` cũng ghi `settings-pages` timeout lần đầu).

## CHƯA KIỂM

- Bàn phím thật, VoiceOver, và máy bật Keyboard navigation.
- Tay từng dialog ngoài Layouts; dialog trong `.sheet`; dialog chồng dialog.
- `Select` (menu theo chuột) chưa là stop; control SwiftUI thuần trong dialog (Button, Toggle, Picker tự viết) cũng bị Tab bỏ qua.
- Textarea sửa được: Tab chèn tab, Shift+Tab mới ra.
- Build Release, `apps/win`.
- Baseline mac trên đĩa đã khoảng 30 MB (win khoảng 26 MB), sát / vượt ngưỡng Q3 của spec.

## Commit message đề xuất

```
fix(mac): keyboard focus in dialogs and focus return after overlays; refresh three stale node checks

Dialog controls now form their own Tab / Shift+Tab / Space loop, independent of the system
keyboard navigation setting. Closing a dialog or palette returns focus to where it was.
The legacy themes in the full shot set are limited to representative scenes.
```
