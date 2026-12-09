# Spike S3 IME (WP-03.S3)

Phần mac xong (tự động); phần Windows chưa đo. Cổng G0: chủ nhân QA tay (mục 4) + ghi "duyệt" ở cuối file.

## 1. Bảng kịch bản (SPEC-03 mục 6 S3)

| # | Kịch bản | Windows | macOS (tự động, mô phỏng NSTextInputClient) | macOS QA tay + video |
|---|---|---|---|---|
| 1 | Unikey Telex / VNI (2 chế độ gửi phím), EVKey Telex | chưa đo | không áp dụng | không áp dụng |
| 2 | Microsoft IME Nhật / Trung, candidate sát con trỏ, mất focus thì chốt chữ | chưa đo | `firstRect` trả rect có kích thước khi đang composing (test `testFirstRectNearCaretWhileComposing`); mất focus: terminal chốt chữ bằng `installFocusGuard` (đạt), NSTextView / NSTextField giữ chữ (đạt) | chờ chủ nhân |
| 3 | Telex / VNI hệ thống trên SwiftTerm, TextField, editor | chưa đo | ĐẠT: câu mẫu x20 + 200 từ + 17 fixture, 3 đích, khớp 100% (mục 2) | chờ chủ nhân (mục 4) |
| 4 | Gõ 10 ký tự/s khi pane stream output | chưa đo | ĐẠT: xen 4000 byte output giữa mỗi bước, 29 bước trong 3,03 s (9,6 bước/s), chuỗi gửi PTY khớp, mỗi lần `send()` là UTF-8 nguyên | chờ chủ nhân |
| 5 | Fixture `ime.replay` | chưa đo (cần ghi `VK_BACK` + `KEYEVENTF_UNICODE`) | ĐẠT: 17 fixture `fixtures/*.ime.json`, phát lại qua `ImeReplay.play` | không áp dụng |

Phạm vi đã chạy: SwiftTerm 1.2.x `TerminalView` (stock và bản vá), `NSTextView` TextKit 2 (`usingTextLayoutManager: true`, cùng cấu hình lõi với editor S7), `NSTextField` (field editor, cùng lõi với `TextField` SwiftUI). `TextField` SwiftUI chỉ mở được trong app QA (`s3-ime-app`), test tự động không điều khiển được focus SwiftUI headless. Editor đầy đủ (EditorKit S7) không dùng lại: S7 đã có mô phỏng Telex / VNI 200 từ khớp 100% (S7 REPORT dòng 4), không đổi.

## 2. Phương pháp và số liệu

- `VietEngine` (spike, mô phỏng bộ gõ hệ thống): Telex (aa ee oo dd w, s f r x j z) và VNI (6 7 8 9, 1 đến 5, 0), đặt dấu kiểu cũ ("hoà", "khoẻ"), đổi dấu giữa từ, gõ lặp phím dấu ra chữ thô, backspace tính lại từ chuỗi phím. Test `testCorpusRoundTripAllVariants`: 200+ từ x {Telex, VNI} x {dấu cuối từ, dấu ngay sau nguyên âm} khớp văn bản gốc.
- Chuỗi sự kiện mô phỏng macOS: mỗi phím chữ `setMarkedText(từ đang gõ)`; Space / dấu câu `insertText(từ)` rồi `insertText(" ")`; Backspace khi composing `setMarkedText(ngắn hơn)` (hết thì chuỗi rỗng); Backspace khi không composing `doCommand(deleteBackward:)`; Enter `insertText(từ)` + `insertNewline:` (IME chuyển Enter xuống) hoặc chỉ `insertText` (IME nuốt Enter); đổi bộ gõ giữa chừng `insertText(từ)` hoặc `unmarkText`; mất focus.
- Kiểm: terminal so byte gửi PTY (UTF-8, `\r`, `0x7f`), NSTextView so `string`, NSTextField so `stringValue`; cuối mỗi fixture không còn marked text.
- Kết quả `swift test`: 21 test, 20 chạy, 0 lỗi (1 test skip là bộ ghi fixture, chỉ chạy khi `S3_WRITE_FIXTURES=1`). NSTextView / NSTextField chậm 3,9 ms mỗi lần gọi (chi phí input context hệ thống, khớp S7): 17 fixture + 20 lần câu mẫu mất 11 đến 23 s mỗi đích. Terminal: 17 fixture trong 0,8 s.

## 3. Phát hiện (SwiftTerm 1.2.x) và bản vá

| # | Hiện tượng | Test | Bản vá |
|---|---|---|---|
| F1 | `unmarkText()` (AppKit gọi khi đổi bộ gõ giữa từ) làm mất chữ: marked text của SwiftTerm chỉ là overlay, không vào PTY, `unmarkText` chỉ xoá overlay | `testStockSwiftTermDropsMarkedTextOnUnmark` (khẳng định hành vi stock) | `ImeTerminalView.unmarkText` (override được vì `open`): đọc chuỗi marked, gọi `super`, rồi `insertText` chuỗi đó. Đề xuất PR upstream cho SwiftTerm |
| F2 | Mất focus khi đang composing: preedit và overlay còn treo, chữ không bao giờ gửi (`resignFirstResponder` chỉ `public`, không override được) | `testStockBlurLeavesPreeditHanging` | `ImeTerminalView.installFocusGuard()` KVO `NSWindow.firstResponder`, chốt chữ bằng `unmarkText` + `inputContext.discardMarkedText()`. Test `testFocusGuardCommitsOnBlurAndSecondBlurIsNoop` |
| F3 | `insertNewline:` tới khi vẫn còn preedit (IME không tự commit) thì CR đi trước chữ. `doCommand(by:)` chỉ `public`, và hàng đợi `inputSender` của SwiftTerm xếp gửi lồng sau lần gửi hiện tại | `testEnterKeyWhileComposingCommitsPreeditBeforeCR` | `ImeTerminalView.attach(_:)` bọc delegate bằng `SendGate`: gặp CR khi còn preedit thì `unmarkText()` rồi gửi lại CR (chữ vào hàng đợi trước CR) |
| F4 | Mất focus ở NSTextView: `hasMarkedText()` vẫn true nhưng chữ còn nguyên trong `string` | `testReplayTextView` (fixture `telex-blur-while-composing`) | không cần; dòng hiện trạng, QA tay xem gạch chân có tự mất không |

Bản vá nằm ở `mac/Sources/ImeKit/ImeTerminalView.swift`, port sang `apps/mac/Sources/FeatureTerminal/OrreryTerminalView.swift` ở WP-03.10M-a / b. Không sửa file SwiftTerm.

Giả định chưa kiểm được trên máy thật (mô phỏng): hành vi chính xác của bộ gõ hệ thống khi Space (commit từ rồi chèn dấu cách) và khi Enter (nuốt hay chuyển xuống). Mô phỏng phủ cả hai nhánh Enter và cả hai kiểu đổi bộ gõ; QA tay quyết định nhánh thật, ghi vào mục 5.

## 4. QA tay cho chủ nhân (cổng G0, quay video mỗi bước)

Chuẩn bị: System Settings > Keyboard > Input Sources > thêm "Vietnamese" (Telex), "Vietnamese" (VNI) (và OpenKey / EVKey mac nếu có). Mở app:

```
cd spikes/native/s3-ime/mac
swift build -j 4
.build/debug/s3-ime-app
```

Cửa sổ có 4 đích: terminal SwiftTerm có bản vá (trái trên), SwiftTerm nguyên bản (phải trên), NSTextView TextKit 2 (trái dưới), SwiftUI TextField (phải). Thanh dưới hiện byte đã gửi vào PTY. Terminal tự echo (không có shell), đủ để thấy chữ và byte. Đổi bộ gõ: Ctrl+Space (hoặc phím tắt đã đặt). Mỗi bước làm trên cả 4 đích, trước hết 2 terminal.

| Bước | Thao tác | Đạt khi |
|---|---|---|
| 1 | Bộ gõ Telex, gõ `Tieesng Vieetj cos daaus, nguwowif owr dduwowcj` + Space | ra "Tiếng Việt có dấu, người ở được ", không mất / lặp ký tự; terminal: thanh byte khớp chữ, không đứt giữa ký tự |
| 2 | Lặp bước 1 hai mươi lần, quay video | không mất / lặp ký tự |
| 3 | Telex: gõ `toans` rồi `r` rồi `j` (đổi dấu giữa từ) | từ đổi theo toán, toản, toạn; sau Space chỉ còn "toạn " |
| 4 | Telex: gõ `vieetj`, Backspace 2 lần, gõ `t`, Space | ra "viêt " hoặc tương đương theo bộ gõ; không ký tự thừa; terminal không bị gửi sớm |
| 5 | Telex: gõ `xin` rồi Enter (đang gạch chân) | chữ "xin" ra trước, rồi mới xuống dòng; ghi lại: IME chuyển Enter xuống hay nuốt (cần 1 hay 2 lần Enter) vào mục 5 |
| 6 | Telex: gõ `vieetj` rồi đổi sang bộ gõ khác (Ctrl+Space) giữa chừng, gõ tiếp `nam` | "việt" được giữ (không mất), terminal bản vá nhận đủ, terminal nguyên bản có thể mất (F1) |
| 7 | Telex: gõ `vieetj` rồi click sang ô khác khi còn gạch chân | chữ "việt" được chốt ở ô cũ (terminal bản vá), không còn gạch chân treo |
| 8 | VNI: gõ `Tie61ng Vie65t co1 da61u, ngu7o7i2 o73 d9u7o7c5` + Space | khớp câu mẫu |
| 9 | Chạy terminal bản vá với `claude` thật hoặc `yes | head -100000` ở pane khác; gõ 10 ký tự/s vào terminal đang stream (tuỳ chọn, cần shell: không có trong app spike; ghi "chưa làm" nếu bỏ) | không lẫn thứ tự |
| 10 | Bộ gõ OpenKey / EVKey mac: lặp bước 1, 3, 5 | như trên |

Quay video mỗi bước, đặt tên `s3-mac-<bước>.mov` vào `spikes/native/s3-ime/video/` (không commit lớn, ghi đường dẫn bên dưới).

## 5. Kết quả QA tay mac (chủ nhân điền)

| Bước | Đạt / không | Ghi chú (Enter nuốt hay chuyển xuống, video) |
|---|---|---|
| 1 đến 10 | chưa làm | |

## 6. Phần Windows (chưa đo)

Cần: Unikey Telex / VNI (gửi phím và clipboard), EVKey Telex, Microsoft IME Nhật / Trung; ô nhập GPUI, editor gpui-component, PowerShell + Claude Code prompt; ghi chuỗi `VK_BACK` + `KEYEVENTF_UNICODE` thành fixture. Có thể dùng chung định dạng `*.ime.json` (thêm khoá `windows` cho chuỗi phím thô).

## 7. Định dạng fixture `*.ime.json` (cho `ime.replay`, SPEC-09 / R1B-16)

Khoá: `name`, `mode` (`telex`|`vni`), `note`, `keys` (token: ký tự phím, `<SP>`, `<CR>` Enter chuyển xuống, `<CRC>` Enter bị nuốt, `<BS>`, `<SWITCH>`, `<SWITCHU>`, `<BLUR>`), `steps` (`setMarked{text,sel}`, `insert{text}`, `unmark`, `blur`, `command{text: selector}`), `expect.text` (đích văn bản) và `expect.terminal` (byte PTY: `\r`, `\u007f`). `ImeReplay.play(steps, on: NSTextInputClient)` phát lại; test `testFixturesMatchEngine` giữ fixture khớp bộ mô phỏng. Sinh lại: `S3_WRITE_FIXTURES=1 swift test --filter testWriteFixtures` hoặc `.build/debug/s3-ime-app --gen-fixtures <dir>`. Dùng làm hồi quy mỗi lần nâng pin SwiftTerm và mỗi ô nhập mới.

## 8. Lệnh

```
cd spikes/native/s3-ime/mac
swift test -j 4
swift build -j 4 && .build/debug/s3-ime-app
```

G0 duyệt: (chưa)
