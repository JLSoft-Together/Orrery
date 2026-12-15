# WP MC-F4 report (xong 2026-12-16)

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh. 1707 test, 0 fail, 0 skip. Roborazzi verify pass, không có ảnh đỏ nên không record lại ảnh nào. Chưa commit.

## Kết quả soát

- Số key: 948 name mỗi bên (en = vi), gồm string, plurals và `_zero`. Chỉ có `strings_arb.xml` (generated) là chứa plurals: 17 plurals mỗi bên.
- Key thiếu ở 1 bên: 0.
- Placeholder lệch theo key: 0.
- Plurals thiếu `other` ở en hoặc vi: 0.
- Glossary check trên `values-vi/*.xml`: không có từ cấm thực sự. Các hit là khớp chuỗi con (`phát triển`, `giao thức`, `ô nhập`, `bước xác nhận`), giữ nguyên. Không có `trần`, em dash `—`, chấm giữa `·` trong vi.
- Vi giống hệt en ở 52 chuỗi (tên kỹ thuật / loanword: Inbox, Commit, Push, Explorer, Shell, Workspace, Mission Control...). Giữ nguyên, không đổi nghĩa. Cần chủ nhân quyết nếu muốn Việt hoá.

## Chỗ sửa

- Không sửa file strings nào (không có key thiếu, không có placeholder lệch).
- Test `apps/android/app/src/test/kotlin/dev/ccm/orrery/remote/core/i18n/StringsParityTest.kt` đã có sẵn 2 test (key parity, placeholder). Thêm test thứ 3 `everyPluralHasOtherInBothLocales` (parse XML bằng DOM, JVM, không Robolectric), kiểm plurals của cả `values` và `values-vi` đều có `other`.
- Lưu ý: `values*/strings_arb.xml` sinh từ `apps/mobile/lib/l10n/app_{en,vi}.arb` bằng `apps/android/tool/arb2xml.mjs`. Nếu sau này cần sửa chữ vi của nhóm này thì phải sửa ARB (ngoài phạm vi WP này), rồi chạy lại generator, không sửa XML tay.

## Số test

- `StringsParityTest`: 3 test, pass.
- Full: 1707 test, 0 fail.
