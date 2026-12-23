# MAC-A2b: sửa sau review (báo cáo)

Mỗi lỗi có test tái hiện, đỏ trước khi sửa (7 test), xanh sau khi sửa.

| # | Lỗi | Sửa | Test |
|---|---|---|---|
| 1 | Không có route mà vẫn báo đã gửi tin thử | `TelegramModel.sendTest` không gọi core khi route rỗng, note `m4.tele.noRoute`; `TeleSheetModel.finish` bỏ qua; `doneBody` hiện câu đúng | `testWithNoReportGroupNothingIsSentAndItIsNotClaimed` |
| 2 | Lỗi mạng bị báo là token sai | chỉ `bad` khi core trả `token`; mã khác giữ `failure`, nút Thử lại, focus sau check lại | `testNetworkFailureIsNotABadTokenAndIsCheckedAgain` |
| 3 | Mất nút Hoàn tác | `CrossUndoStore.shared` (khoá dir + path), sửa `m8.wt.undoHint` | `testUndoSurvivesClosingTheComparisonAndTheDialog` |
| 4 | Desk bận thì báo không có APK | chờ `SetupDesk.whenIdle()` rồi tự tải | `testBusyDeskKeepsTheShimmerAndLoadsTheApkWhenFree` |
| 5 | Quay lại tab tự mở mã mới | chỉ `startCode` khi phase `idle` | `testGoingBackFromNoAppAfterPairingOpensNoNewCode` |
| 6 | Đúng là có: trang đổi dưới sheet làm mã bị huỷ | `leaveSetup` chừa phần sheet đang mở, đóng sheet mới leave | 2 test `testClosingTheSheetAfterThePageLeftUnderIt...` |

Thêm: hint `m4.tele.route.hint` nói project chưa chọn nhóm thì gửi vào chat riêng, core thật ra trả `no-topic` (`report.rs:50`), đã sửa câu.

## Kiểm

- `swift test -j 4`: `SceneSnapshotTests` 99, `FeatureNotifyTests` 253, `FeatureGitTests` 209 (1 skip), `AppShellTests` 295: 856 test, 0 fail.
- `lint-ui-strings`, `lint-feedback`, `native-arch-check`: 0 (đã tách `CrossUndo.swift` vì model vượt 300 dòng, chạy lại `WorktreeCrossTests` 13/13). Không baseline nào đổi.
- Lúc viết test, 1 lệnh `awk` làm rỗng `WorktreeCrossTests.swift`; đã ghi lại từ `HEAD` (file chưa có thay đổi nào trước đó), diff chỉ còn 27 dòng thêm.
- CHƯA KIỂM: app thật.

## Commit message đề xuất

`fix(mac): honest Telegram test result, retryable token check, keep worktree undo and open sheets`
