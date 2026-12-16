# MAC-04.12 report: A11y cơ bản + QA bàn phím (nửa mac)

## Đã làm

- `OrreryUI/Kit/A11y.swift` (mới): `A11yText` thuần + `.toneA11y`.
- Nhãn / value / action VoiceOver cho Kit: Chip, Tag, CountBadge, Meter, ProgressBar, StatusIcon (trước đó nhãn nằm trên view đã bị `KitIcon` ẩn: thêm `KitIcon(decorative:)`), StatusDot (On / Off), StatusDots, TimelineTrack, Banner, ToastView, CoreToastCard, InlineNote (nhãn tone, status không chỉ dựa vào màu; Banner / toast Error hoặc Waiting tự announce), ListRow (value expanded / collapsed, action Press + Expand / Collapse vì `.combine` nuốt nút fold), Card, PaneCard, CodeLines, LogList, DialogCard (nhãn = title + hint Esc), PromptBox, KitTable / KitOutline (nhãn vùng đã dịch qua `kit.region.<name>`).
- 15 khoá mới en + vi trong Localizable.xcstrings (chèn trước `kit.qr.label`, JSON hợp lệ).
- `.planning/native-ui/qa/a11y.md`: checklist VoiceOver 21 dòng, bàn phím 8, không chỉ-màu 3, giới hạn đã biết, mục Windows để trống cho gói win, bảng ký cổng.
- E2E `apps/e2e-native/scenarios/a11y/keyboard-only.e2e.mjs` (id `a11y-keyboard-only`, mac, G3): Cmd+K, Esc, Cmd+Shift+U / O đổi view, Cmd+Alt+L mở dialog, Tab, Esc, so focus trước / sau.
- Unit test `Tests/OrreryUITests/A11yKitTests.swift` (17 test).
- `.code_index/mac-focus.md` (mục A11y Kit) + 1 dòng `_meta.md`; `index-check`: ok 139 file, 0 lỗi.

## Test thật

- `swift test --filter A11yKitTests`: 17 test, 0 fail. Test AX dùng cây AX thật (không skip trên máy này).
- Đủ bộ `swift test`: 1 fail ngoài phạm vi, `AppShellTests.PaneCommandsTests.testPerformRoutesToWorkspaceModel` (PaneCommandsTests.swift:65, file chưa commit của agent Router / canvas). Mọi OrreryUITests khác xanh.
- `node --test apps/e2e-native/lib`: 25 pass. `run.mjs --stub --only a11y-keyboard-only`: scenario load được, skip trong stub.
- `parity-ids-check`: 0 error.

## Treo

- Kịch bản `a11y-keyboard-only` chưa chạy trên app thật (cần build QA có `ORRERY_E2E`, chủ nhân tự build). Nó tự skip nếu cây bridge không báo `focused` (AX focus); khi đó "trả focus" kiểm tay (QA-A11Y-30, 32). Bridge không thiếu op, chỉ thiếu bằng chứng `focused` có đủ tin cậy.
- Id `kit.segmented.usage-period`, `kit.dialog.dialog` (Layouts) lấy từ code, chưa xác nhận bằng chạy thật.
- VoiceOver tay + ký cổng G3 C11 là việc chủ nhân. Nửa Windows chưa làm.
- Kit chưa soát sâu (đã có nhãn từ trước): Select, Tabs, Tree, Wizard, ColorPicker, SideSheet, Popover, KeyCapture; chỉ kiểm qua đọc code, chưa kiểm VoiceOver tay.
- Không tạo snapshot mới, không đổi snapshot cũ (modifier a11y không đổi pixel). Chưa chạy lại `OrreryUISnapshotTests` riêng sau khi sửa; trong đủ bộ chúng xanh.

## File đã sửa / tạo (để stage)

Mới:
- apps/mac/Sources/OrreryUI/Kit/A11y.swift
- apps/mac/Tests/OrreryUITests/A11yKitTests.swift
- apps/e2e-native/scenarios/a11y/keyboard-only.e2e.mjs
- .planning/native-ui/qa/a11y.md
- .planning/native-ui/wp/MAC-04.12-report.md

Sửa:
- apps/mac/Sources/OrreryUI/Kit/{Banner,Cards,Chip,CodeLines,Confirm,CoreToastCard,Dialog,Icon,KitOutline,KitTable,ListRow,LogKit,Monitor,PaneKit,StatusBadge,TextField,Toast}.swift
- apps/mac/Sources/OrreryUI/Resources/Localizable.xcstrings
- .code_index/mac-focus.md
- .code_index/_meta.md (đã có staged một phần từ agent khác, dòng của gói này nằm cuối)
