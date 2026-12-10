# Spike S3 IME (WP-03.S3)

Phần mac xong (tự động); phần Windows: tự động xong (mục 6), chờ QA tay (mục 9). Cổng G0: chủ nhân QA tay (mục 4 mac, mục 9 Windows) + ghi "duyệt" ở cuối file.

## 1. Bảng kịch bản (SPEC-03 mục 6 S3)

| # | Kịch bản | Windows | macOS (tự động, mô phỏng NSTextInputClient) | macOS QA tay + video |
|---|---|---|---|---|
| 1 | Unikey Telex / VNI (2 chế độ gửi phím), EVKey Telex | tự động ĐẠT (mô phỏng, mục 6): 15 fixture clipboard + 17 fixture sendkeys khớp byte. Unikey / EVKey thật: chờ QA tay (mục 9) | không áp dụng | không áp dụng |
| 2 | Microsoft IME Nhật / Trung, candidate sát con trỏ, mất focus thì chốt chữ | tự động ĐẠT cho composition mô phỏng qua handler (marked, commit, mất focus chốt chữ). IME thật + vị trí candidate: chờ QA tay (mục 9) | `firstRect` trả rect có kích thước khi đang composing (test `testFirstRectNearCaretWhileComposing`); mất focus: terminal chốt chữ bằng `installFocusGuard` (đạt), NSTextView / NSTextField giữ chữ (đạt) | chờ chủ nhân |
| 3 | Telex / VNI hệ thống trên SwiftTerm, TextField, editor | không áp dụng | ĐẠT: câu mẫu x20 + 200 từ + 17 fixture, 3 đích, khớp 100% (mục 2) | chờ chủ nhân (mục 4) |
| 4 | Gõ 10 ký tự/s khi pane stream output | tự động ĐẠT: 98 byte đúng thứ tự trong 9,9 s, pane nhận 7,8 MB output lúc gõ. Gõ tay: chờ QA tay (mục 9) | ĐẠT: xen 4000 byte output giữa mỗi bước, 29 bước trong 3,03 s (9,6 bước/s), chuỗi gửi PTY khớp, mỗi lần `send()` là UTF-8 nguyên | chờ chủ nhân |
| 5 | Fixture `ime.replay` | tự động ĐẠT: 33 fixture Windows + 17 fixture mac phát lại khớp. Fixture Windows suy ra từ fixture mac (chưa ghi từ Unikey thật); bộ ghi `--ime-record` sẵn cho QA tay (mục 9) | ĐẠT: 17 fixture `fixtures/*.ime.json`, phát lại qua `ImeReplay.play` | không áp dụng |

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

## 6. Phần Windows (tự động xong, QA tay chờ ở mục 9)

### 6.1 Chọn cách dựng

Thêm IME vào ô gõ terminal của S1 (`spikes/native/s1-term-win`), không dựng `s3-ime/win/` riêng. Lý do: S1 là crate bin (không dep lại được); PTY WS thật, grid `alacritty_terminal`, vẽ, focus đã có sẵn; module riêng phải chép lại khoảng 2300 dòng. Chi phí: S1 và S3 cùng một cây mã, nhưng phần IME nằm trong file riêng.

File mới (`spikes/native/s1-term-win/src/`):

| File | Việc |
|---|---|
| `ime.rs` | trạng thái preedit thuần (`ImeState`), đổi UTF-16, độ rộng ô, `line_edit`; 5 unit test |
| `ime_view.rs` | `impl EntityInputHandler for TermView`, vẽ preedit tại ô con trỏ, `bounds_for_range` cho candidate, commit khi mất focus |
| `ime_replay.rs` | đọc fixture `*.ime.json`, phát lại, so byte vào PTY + text, ghi CSV |
| `ime_gen.rs` | sinh fixture Windows (Unikey sendkeys / clipboard) từ fixture mac |
| `ime_rec.rs` | `--ime-record <file>`: ghi chuỗi sự kiện thật thành fixture |

Sửa file S1: `view.rs` (đăng ký `window.handle_input` trong paint pane đang focus, `on_blur` + `observe_window_activation` để chốt chữ, `paste_text`), `keys.rs` (phím in được không còn gửi `key_char`, xem W2), `win.rs` (`Hwnd::vk`, `Hwnd::chr`), `pane.rs` (`tap` ghi byte vào kênh WS), `main.rs` (cờ mới, sửa W5).

### 6.2 Đường đi của chữ trong GPUI Windows (đọc `gpui-pre-windows` 0.3.16 `events.rs`)

- Unikey kiểu `KEYEVENTF_UNICODE` gửi `VK_PACKET`: `handle_key_event` trả `None`, chữ đến qua `WM_CHAR` rồi `InputHandler::replace_text_in_range(None, chữ)`.
- Phím thường: `WM_KEYDOWN` (`KeyDownEvent` có `key_char`) và `WM_CHAR` đều tới. Terminal gửi cả hai thì lặp ký tự.
- IME có composition: `WM_IME_COMPOSITION` gọi `replace_and_mark_text_in_range` (chuỗi đang soạn) và `replace_text_in_range` (kết quả chốt). `lparam == 0` (IME Nhật huỷ composition) gọi `replace_text_in_range(None, "")`: bỏ preedit, không gửi.
- Candidate: `WM_IME_STARTCOMPOSITION` gọi `bounds_for_range(selected_text_range)` rồi `ImmSetCompositionWindow` + `ImmSetCandidateWindow` (`CFS_CANDIDATEPOS`) tại góc trên trái ô con trỏ cộng nửa chiều cao dòng.

### 6.3 Quy ước của handler

- Terminal không có document: coi "document" là chuỗi preedit. `selected_text_range` = vị trí caret trong preedit, `marked_text_range` = cả preedit, `bounds_for_range` = ô con trỏ PTY cộng độ rộng ô của chữ trước caret.
- Preedit chỉ là overlay (nền xanh + gạch chân tại ô con trỏ), không vào PTY cho tới khi chốt (cùng nguyên tắc F1 bên mac).
- Chốt chữ (gửi UTF-8 vào PTY) khi: `replace_text_in_range` có chữ, `unmark_text`, mất focus GPUI, cửa sổ inactive, trước mọi phím có tên (Enter, Tab, Backspace, mũi tên) và trước Ctrl+V.
- `Pane::input` là điểm kiểm: ngay trước kênh gửi WS.

### 6.4 Phát lại fixture (tự động, kiểm bằng byte, không chụp ảnh)

```
cd spikes/native/s1-term-win
$env:CARGO_TARGET_DIR='F:\work\.cargo-target\orrery-gpui'; cargo build --release -j 4
$exe = 'F:\work\.cargo-target\orrery-gpui\release\s1-term-win.exe'
& $exe --ime-replay ..\s3-ime\fixtures        --csv ..\s3-ime\win\ime-replay-mac-fixtures-<ngày>.csv
& $exe --ime-replay ..\s3-ime\fixtures\win    --csv ..\s3-ime\win\ime-replay-win-fixtures-<ngày>.csv
& $exe --pane cmd --ime-pre 'for /l %i in (1,1,300000) do @echo line %i abcdefghijklmnopqrstuvwxyz0123456789' --ime-pace-ms 100 --ime-replay ..\s3-ime\fixtures\win\win-sendkeys-telex-sentence.ime.json --csv ..\s3-ime\win\ime-stream-10cps-<ngày>.csv
```

Cửa sổ "Orrery S1 term" mở vài giây rồi tự đóng (exit code 0 khi mọi fixture khớp). Tay rời bàn phím và không để agent khác chạy `SendInput` trong lúc chạy (xem W4).

Đường phát lại: op `setMarked` / `insert` / `unmark` / `command` / `blur` / `paste` gọi thẳng `EntityInputHandler` của `TermView` (qua `update_in`, cùng hàm GPUI gọi). Op `key` (VK_BACK, Enter) và `char` (một đơn vị UTF-16, mô phỏng `KEYEVENTF_UNICODE`) được `PostMessageW` vào HWND thật, đi qua wndproc GPUI. Op `keytext` đẩy `WM_KEYDOWN` phím in được và chờ `TranslateMessage` sinh `WM_CHAR`.

| Bộ | Fixture | Kết quả (10/12/2026) | CSV |
|---|---|---|---|
| mac (setMarked / insert / unmark / blur / command), phát vào handler Windows | 17 | 17/17 khớp byte + text (corpus 200 từ: 1166 byte, 78 ms) | `win/ime-replay-mac-fixtures-2026-12-10.csv` |
| Unikey sendkeys (BS + chữ Unicode) và clipboard (BS + paste) x Telex / VNI | 32 | 32/32 khớp (corpus 200 từ sendkeys: 2088 byte, 155 đến 170 ms) | `win/ime-replay-win-fixtures-2026-12-10.csv` |
| `win-keydown-translatemessage` (mỗi phím in được ra đúng 1 lần, không lặp `key_char` + `WM_CHAR`) | 1 | khớp | cùng CSV |
| Gõ 10 ký tự/s (`--ime-pace-ms 100`) trong pane `cmd` đang `for /l` ra output | 1 (98 byte) | khớp đúng thứ tự, 9,9 s, pane nhận 7 821 199 byte output trong lúc gõ | `win/ime-stream-10cps-2026-12-10.csv` |
| unit test `ime.rs` | 5 | 5/5 (`cargo test --release -j 4 ime`) | |

Cột `note` của CSV còn ghi "echo màn hình": chữ cuối của fixture có hiện trên grid `cmd` hay không (chứng minh byte tới shell qua WS thật). 45/49 fixture thấy; 4 không thấy là các fixture corpus (dòng dài hơn 120 cột bị ngắt dòng, so chuỗi không khớp). Lần stream không echo vì cmd đang chạy vòng lặp. Chỉ để tham khảo, tiêu chí đạt là byte vào kênh WS.

Fixture Windows trong `fixtures/win/` là phỏng theo cách Unikey làm: mỗi phím tính lại từ chuỗi phím, gửi `VK_BACK` x số ký tự bỏ đi rồi chữ mới (sendkeys) hoặc `VK_BACK` + dán chữ mới (clipboard). Chưa ghi từ Unikey thật: bước ghi thật là QA tay (mục 9, `--ime-record`). Tạo lại: `& $exe --gen-win-fixtures ..\s3-ime\fixtures ..\s3-ime\fixtures\win`. Khoá `windows` của fixture là mảng op: `key{vk}`, `char{text}`, `keytext{vk,text}`, `paste{text}` cộng các op mac (`setMarked{text,sel}`, `insert`, `unmark`, `blur`, `command`); `expect.terminal` là byte vào PTY, `expect.text` là chữ cuối sau khi áp `0x7f` như line editor.

### 6.5 Phát hiện Windows và việc đã sửa

| # | Hiện tượng | Xử lý |
|---|---|---|
| W1 | S1 chưa có input handler nên mất hết chữ do `WM_CHAR` (mọi chữ Unikey kiểu Unicode, mọi chữ có dấu) | handler `TermView` đăng ký ở paint pane đang focus |
| W2 | Phím in được tới 2 đường: `KeyDownEvent.key_char` và `WM_CHAR`. Gửi cả hai là lặp chữ | `keys.rs` chỉ gửi phím có tên, Ctrl, Alt; `on_key` bỏ qua khi `prefer_character_input` (AltGr). Fixture `win-keydown-translatemessage` giữ làm hồi quy |
| W3 | `WM_KEYDOWN` post vào HWND vẫn được `TranslateMessage` sinh `WM_CHAR` xếp cuối hàng đợi, làm đảo thứ tự khi phát lại | replay dùng `char` cho chữ; `keytext` chờ đủ byte mới đi tiếp. `Hwnd::key` của S1 giữ nguyên hành vi cũ (bench 3a không lặp) |
| W4 | GPUI đọc modifier từ trạng thái phím thật (`GetKeyState`), nên Ctrl đang bị giữ bởi người hoặc `SendInput` của agent khác làm `0x7f` thành `0x08` hoặc chèn `0x0b` | không sửa được trong replay; chạy lại. Gặp ở 3 trong 5 lượt chạy bộ Windows (sau khi sửa W3), lúc máy có agent khác chạy bench |
| W5 | S1 mở không `--scenario` (chế độ gõ tay trong REPORT S1) bị hỏng: `Core` và runtime bị drop khi closure `run` của GPUI kết thúc, `orrery-core` bị tắt, shell không nhận phím | `main.rs`: thread giữ `rt` + `ctx` đến khi thoát tiến trình. Đã chạy lại: echo tới shell đúng |
| W6 | GPUI Windows không xử lý `WM_KILLFOCUS`: mất focus giữa composition không có đường chốt chữ trong nền tảng | app tự chốt qua `on_blur` + `observe_window_activation` (đạt trong replay mac `telex-blur-while-composing`; 1 trong 6 lượt chạy bộ mac lỗi `got=''` khi cửa sổ chưa active). Chưa kiểm với IME thật |

Chạy lại S1 kịch bản 3a (độ trễ gõ) sau khi sửa: 200 mẫu, 0 mất, p50 5,0 ms (S1 gốc 4,2), p95 34 ms (S1 gốc 18,6) khi máy đang bận build của agent khác. Không đủ sạch để kết luận có chậm đi; chạy lại bench S1 ở máy rảnh trước khi dùng số này.

### 6.6 Bản vá dự phòng cho `gpui-pre-windows` (chưa áp, chỉ áp nếu QA tay mục 9 thấy lỗi)

Không có bằng chứng lỗi nên không sửa `gpui-pre-windows` (file nằm trong cargo registry dùng chung). Nếu QA tay #2 thấy candidate lệch hoặc đứng yên, vá trong `src/events.rs`:

1. Candidate đứng yên khi chuỗi soạn dài ra: `update_ime_position` chỉ chạy ở `WM_IME_STARTCOMPOSITION`. Thêm vào cuối nhánh `GCS_COMPSTR` của `handle_ime_composition_inner`: `if let Some(p) = self.retrieve_caret_position() { self.update_ime_position(handle, p) }` (cần truyền `handle`).
2. Candidate che dòng đang gõ: `ImmSetCandidateWindow` dùng `CFS_CANDIDATEPOS` tại giữa dòng. Đổi sang `CFS_EXCLUDE` với `rcArea` là hình chữ nhật ô con trỏ (`retrieve_caret_position` trả rect thay vì điểm), để IME tự đặt candidate bên dưới.
3. Chốt chữ khi mất focus ở tầng nền tảng: thêm `WM_KILLFOCUS` gọi `ImmNotifyIME(ctx, NI_COMPOSITIONSTR, CPS_COMPLETE, 0)` (đã có mẫu trong `update_ime_enabled`).

## 7. Định dạng fixture `*.ime.json` (cho `ime.replay`, SPEC-09 / R1B-16)

Khoá: `name`, `mode` (`telex`|`vni`), `note`, `keys` (token: ký tự phím, `<SP>`, `<CR>` Enter chuyển xuống, `<CRC>` Enter bị nuốt, `<BS>`, `<SWITCH>`, `<SWITCHU>`, `<BLUR>`), `steps` (`setMarked{text,sel}`, `insert{text}`, `unmark`, `blur`, `command{text: selector}`), `expect.text` (đích văn bản) và `expect.terminal` (byte PTY: `\r`, `\u007f`). `ImeReplay.play(steps, on: NSTextInputClient)` phát lại; test `testFixturesMatchEngine` giữ fixture khớp bộ mô phỏng. Sinh lại: `S3_WRITE_FIXTURES=1 swift test --filter testWriteFixtures` hoặc `.build/debug/s3-ime-app --gen-fixtures <dir>`. Dùng làm hồi quy mỗi lần nâng pin SwiftTerm và mỗi ô nhập mới.

## 8. Lệnh

```
cd spikes/native/s3-ime/mac
swift test -j 4
swift build -j 4 && .build/debug/s3-ime-app
```

## 9. QA tay Windows (cổng G0, chủ nhân làm, con không cài bộ gõ và không đổi cài đặt ngôn ngữ)

Chuẩn bị (chủ nhân tự cài, ghi phiên bản vào bảng kết quả): Unikey (Telex, VNI; Mở rộng chọn kiểu gửi phím mặc định và kiểu Clipboard), EVKey Telex, Microsoft IME tiếng Nhật và tiếng Trung (Pinyin) nếu máy có sẵn. Mở ô gõ:

```
& 'F:\work\.cargo-target\orrery-gpui\release\s1-term-win.exe' --pane ps --ime-record F:\work\web\Orrery\spikes\native\s3-ime\fixtures\win\rec-<tên>.ime.json
```

`--pane claude` cho Claude Code prompt (cần `claude` đã đăng nhập trong `bench/data/claude-cfg`). Cờ `--ime-record` ghi chuỗi sự kiện thật (op `char`, `key`, `setMarked`, `insert`, `unmark`) và byte đã gửi vào PTY vào file, cập nhật sau mỗi sự kiện. Mỗi bước quay video, đặt tên `s3-win-<bước>.mp4` trong `spikes/native/s3-ime/video/` (không commit file lớn, ghi đường dẫn vào bảng).

| Bước | Thao tác | Đạt khi |
|---|---|---|
| W-1 | Unikey Telex, kiểu gửi phím mặc định, pane PowerShell: gõ `Tieesng Vieetj cos daaus, nguwowif owr dduwowcj` + Space | ra "Tiếng Việt có dấu, người ở được ", không mất / lặp ký tự |
| W-2 | Lặp W-1 hai mươi lần, quay video, rồi lặp trong pane Claude Code prompt | không mất / lặp ký tự (đếm trên file ghi: `expect.text`) |
| W-3 | Unikey Telex kiểu Clipboard: lặp W-1 | như W-1; ghi vào ghi chú nếu Ctrl+V được paste có bracketed hay không |
| W-4 | Unikey VNI (cả 2 kiểu): `Tie61ng Vie65t co1 da61u, ngu7o7i2 o73 d9u7o7c5` + Space | khớp câu mẫu |
| W-5 | EVKey Telex: lặp W-1 và W-3 | như trên |
| W-6 | Đổi dấu giữa từ: Telex `toans` `r` `j` + Space | chỉ còn "toạn " |
| W-7 | Backspace khi đang soạn: `vieetj`, Backspace 2 lần, `t`, Space | không ký tự thừa |
| W-8 | Microsoft IME Nhật: gõ `nihongo`, Space (chuyển đổi), Enter | preedit gạch chân tại con trỏ, candidate nằm sát con trỏ (không che dòng đang gõ, không lệch quá 1 dòng), Enter chốt "日本語" vào PTY |
| W-9 | Microsoft IME Trung Pinyin: gõ `nihao`, chọn candidate bằng số | như W-8 |
| W-10 | W-8 nhưng giữa lúc đang soạn click sang cửa sổ khác | chữ đang soạn được chốt (hiện trên shell), không mất, không còn gạch chân treo |
| W-11 | Gõ khoảng 10 ký tự/s câu `Tieesng Vieetj` lặp lại, trong lúc pane đang ra output nhanh (`1..200000 | % { "line $_" }` trong PowerShell thứ hai, hoặc `--pane cmd` rồi `for /l %i in (1,1,300000) do @echo line %i`) | file ghi có đúng chữ đã gõ, không lẫn thứ tự |
| W-12 | Phát lại file ghi: `s1-term-win.exe --pane cmd --ime-replay <file ghi>` | khớp (exit code 0) |

Còn thiếu so với SPEC-03 mục 6 S3 #1: ô nhập GPUI và editor gpui-component. Hai đích này không có trong spike S1; handler `ime_view.rs` là mẫu để gắn vào khi có ô nhập (R1B-16). Ghi "chưa làm" ở bảng dưới.

### 9.1 Kết quả QA tay Windows (chủ nhân điền)

| Bước | Bộ gõ + phiên bản | Đạt / không | Ghi chú (video, candidate lệch bao nhiêu, file ghi) |
|---|---|---|---|
| W-1 đến W-12 | | chờ QA tay | |
| ô nhập GPUI / editor gpui-component | | chưa làm | không có trong S1 |

G0 duyệt: (chưa)
