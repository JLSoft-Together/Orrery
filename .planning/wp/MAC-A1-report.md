# MAC-A1 report: Mở trong Orrery trên mac

## Đã làm
- Không sửa core. `ccm:session-adopt-event` trước đây bị `EventTap` bỏ vì thiếu trong `ChannelEventBridge.forwarded` (đã thêm). `MacUi.hasMain()` trả `true` nên core không trả `unavailable`.
- Model thuần: `OrreryBridge/Adopt.swift`.
- Nối app: `Router/AdoptController.swift` (đặt trên `paneRequests.adopt`), `Router/AppModel+Adopt.swift`.
- UI: rail (tag ngắn "Ngoài" / "External", tooltip + VoiceOver đủ "Ngoài Orrery"; nút icon khi hover hoặc session đang chờ), menu session, header pane, Inbox, banner, hộp xác nhận, thông báo "đang chờ".
- Index: `.code_index/mac-adopt.md`.

## Tiêu chí
| # | Kết quả | Ghi chú |
|---|---|---|
| 1 | đạt trong test | hover chưa có snapshot; `list` + `flows` chạy ở frame core đầu tiên, CHƯA KIỂM trên app thật |
| 2 | đạt | thông báo: chỉ loại "đang chờ" (không phải xin quyền, như Windows); thay ô trả lời bằng nút vì không có pane để gõ. CHƯA KIỂM bấm thông báo thật |
| 3 | đạt | 1 confirm, gửi `stamp` |
| 4 | đạt | |
| 5 | đạt | event + reply cùng `open` mở 1 pane; `fresh` không `--resume` |
| 6 | đạt | |

## Test
- Các bundle OrreryBridge, FeatureRail, FeatureWorkspace, FeatureInbox, FeatureNotify, AppShell, OrreryUI, OrreryUISnapshot, FeatureOrbit: 1341 pass, 1 fail (`PaneHeadTests.testSessionHeadKeepsEveryOldAction`, kỳ vọng chưa trừ slot `.adopt`); sửa xong chạy lại FeatureWorkspace 165 pass, 0 fail.
- SceneSnapshotTests: 84 pass, 0 fail.
- `lint-ui-strings`, `lint-feedback`, `native-arch-check`: 0 lỗi. `index-check`: còn `CLAUDE.md`, `_meta.md` vượt cỡ (không do gói này).
- Baseline mới 36 ảnh `adopt-*`, chờ chủ nhân duyệt.

## Reviewer nên soi
- Rail 280 px: hàng nào không đủ chỗ thì tag "Ngoài" bị ẩn (2 trong 3 hàng ở baseline), tên giữ nguyên. Hàng đó chỉ còn menu / hover để biết là session ngoài.
- `adoptFromNotice` tự đưa cửa sổ lên trước bằng `NSApp.windows.first { canBecomeMain }` (không sửa `AppShell`).

## Ngoài danh sách phạm vi
- `OrreryUI/Kit/Confirm.swift`: message max 4 dòng lên 12 dòng (câu `fresh` bị cắt).
- `OrreryUI/Resources/Localizable.xcstrings`: 34 key `adopt.*`.
- `.code_index/README.md`: thêm tên `mac-adopt.md`.
- Chưa thêm dòng vào `lookup-native-mac.md` (main giữ). Gợi ý: `| Mở trong Orrery mac (session ngoài) | OrreryBridge/Adopt.swift, Router/AppModel+Adopt.swift (mac-adopt.md) |`; file đang 8141 byte nên cần gọn trước.
