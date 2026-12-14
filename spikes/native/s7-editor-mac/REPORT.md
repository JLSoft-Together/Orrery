# S7 Editor macOS (TextKit 2 tự viết), kết quả spike

Spec: SPEC-06 mục 7.3, WP-06.S7. Chốt C9: chỉ đo TextKit 2 tự viết (`NSTextView` + `NSTextLayoutManager`), không STTextView.
Máy: mac Apple Silicon, Xcode 27.2, macOS SDK 27.2, Swift 6 strict concurrency (0 lỗi). Corpus: ghép file `apps/web/src/**/*.ts` thành 20 000 dòng (dòng dài nhất 286 ký tự).

## Lệnh

```
cd spikes/native/s7-editor-mac && xcodegen generate
xcodebuild test -scheme S7 -configuration Debug -destination 'platform=macOS' -jobs $JIN_MAX_THREADS
xcodebuild test -scheme S7 -configuration QA -destination 'platform=macOS' -jobs $JIN_MAX_THREADS -only-testing:S7Tests/BenchTests
xcodebuild build -scheme S7 -configuration Debug -destination 'platform=macOS'   # app QA tay: S7Editor.app, mở file: S7Editor <path>
```

Số đo ghi `s7-bench.csv` (cột config Debug / QA). Debug = không tối ưu code của spike; QA = `-O`, đại diện cho app thật. `os_signpost` subsystem `dev.ccm.spike.s7` (open, edit.highlight, apply, bench scroll) xem được bằng Instruments. Máy đang có agent khác build song song, số có nhiễu vài ms.

## Kết quả 7 kịch bản (cấu hình QA)

| # | Kịch bản | Đạt theo spec | Số đo (QA) | Số đo (Debug) | Kết luận |
|---|---|---|---|---|---|
| 1 | Mở TS 20 000 dòng | text < 300 ms; highlight vùng nhìn < 100 ms sau đó | tới chữ hiện median 9.1 ms (max 15.8); highlight sau đó median 13.7 ms (max 23.3) | 68 / 34 ms | ĐẠT. Đo gồm `string` set + layout viewport + display; engine dựng line index 20k dòng + state pass nền |
| 2 | Gõ giữa file, highlight lại tăng dần | p95 < 16 ms | gõ thường p95 5.8 ms (max 7.7); có xuống dòng p95 3.2 ms; mở / đóng `/* */` (đổi state các dòng sau) p95 7.3 ms (max 11.4). Chia ra: insertText p95 3.0 ms, layout + draw p95 2.8 ms | 11.4 / 17.1 / 8.2 ms | ĐẠT ở QA. Debug có 1 mẫu p95 17 ms (xuống dòng) do code spike chưa tối ưu |
| 3 | Cuộn nhanh cả file | không frame > 33 ms | bước 1200 px/frame, 245 frame: p50 5.9, p95 10.1, p99 12.5, max 13.8 ms, 0 frame > 16.7 ms, 0 frame > 33 ms. Cuộn mượt 60 px/frame: p95 12.0, max 20.5 ms | max 14.2 / 18.9 ms | ĐẠT. Điều kiện: width container cố định (xem "Phát hiện 1") |
| 4 | Gõ Telex / VNI | không mất / lặp ký tự | Mô phỏng `NSTextInputClient` (`setMarkedText` từng bước rồi `insertText`): "việt", "toán", 200 từ x ~7 lần gọi: chuỗi cuối khớp 100%, buffer engine khớp `textStorage` 100%. Giữa tài liệu cũng đúng. ~3.9 ms mỗi lần gọi trong test (chi phí input context hệ thống, không phải code spike) | tương đương | ĐẠT phần tự động. **Cổng G0 còn: QA tay IME Telex / VNI** bằng `S7Editor.app` (chưa làm, agent không gõ IME thật) |
| 5 | Undo / redo 500 bước, tìm / thay regex, nhiều con trỏ | đúng | undo 500 bước 220 ms (0.44 ms/bước), redo 224 ms, buffer khớp. Regex tìm 2 826 khớp trên 20k dòng 5.2 ms; thay tất cả 27.7 ms (1 undo group), undo lần thay 11.4 ms. Nhiều con trỏ: 50 con trỏ gõ 1 lần 1.7 ms; undo đúng | undo 500: 818 ms; thay 116 ms | ĐẠT. Nhiều con trỏ phải tự làm (xem dưới) |
| 6 | Gutter: số dòng, marker diff, bookmark | vẽ đúng sau gõ / cuộn | vẽ gutter p50 0.58 ms, p95 0.60 ms (48 dòng nhìn thấy). Marker diff / bookmark dịch đúng theo thêm / xoá dòng (test `testBookmarkAndDiffMarkersFollowEdits`, `testMarkersShiftOnEdit`) | 0.67 / 0.75 ms | ĐẠT. Gutter là `NSRulerView` tự viết, lấy dòng từ layout fragment |
| 7 | RAM 10 file x 5 000 dòng (~2 MB nguồn) | ghi số | Mô hình tab (10 `EditorView` đã nạp, 1 window): +2.9 MB mỗi file, +29 MB cả 10; giải phóng hết (+0.3 MB còn lại, `EditorView` dealloc đúng). Cực đoan 10 window riêng: +34 MB mỗi editor, phần lớn là backing store window | Debug +7 MB mỗi file | GHI SỐ. 10 file ≈ 29 MB, trong ngân sách A1 ≤ 250 MB (SPEC-06 7.5). Số đo cô lập: `-only-testing:S7Tests/BenchTests/testS7RamTenFiles`; chạy cả bộ thì baseline nhiễu (footprint tiến trình test lớn hơn) |

Test tự động: 26 test (Debug) xanh: 7 lexer / engine / markers + 12 hành vi view + 7 bench. Debug và QA bench đều xanh với ngưỡng p95 < 16 ms (QA) / < 40 ms (Debug).

## Kiến trúc spike (Sources/EditorKit)

- `EditorEngine`: buffer `[UInt16]`, `lineStarts`, trạng thái lexer theo dòng (`normal / blockComment / template`), khoá `Mutex`, sửa gia tăng (`applyEdit`), state lazy + dừng lan truyền khi state cuối dòng không đổi. Logic thuần, có unit test, không phụ thuộc AppKit: đây là phần nên chuyển sang Rust `core-syntax` (X19).
- `TSLexer`: lexer TS viết tay theo dòng (keyword, string, template, comment, number, type, function). Thay tree-sitter trong spike (chưa có crate `core-syntax` / binding); số highlight ở bảng là của lexer tay, tree-sitter thật sẽ chậm hơn, cần đo lại khi có `core-syntax`.
- `EditorView`: ghép `NSTextContentStorage` + `NSTextLayoutManager` + `EditorTextView` (NSTextView), highlight bằng `addRenderingAttribute` theo viewport (không sửa storage), tính nền trên queue riêng, áp lại trên main có version token chống kết quả cũ. Sửa 1 dòng thì highlight đồng bộ trong main (rẻ), đổi state các dòng sau thì tính lại viewport ở nền.
- `GutterRuler`, `LineMarkers`, `MultiCursor` (`CursorSet`, `CaretOverlay`), find / replace regex qua `NSRegularExpression` + `shouldChangeText(inRanges:)`.

## Phát hiện bắt buộc cho SPEC-08a P6

1. **Chi phí sửa chữ O(số dòng) nếu container width khác view width.** Với `NSTextView` TextKit 2 mở 20 000 dòng, mỗi lần gõ tốn 20 đến 27 ms (cả Debug lẫn QA) khi `NSTextContainer.size.width` khác chiều rộng frame của text view (kiểu no-wrap thường làm: `isHorizontallyResizable = true`, container 1e6). Cùng tài liệu: 0.4 đến 0.8 ms khi 2 giá trị bằng nhau. Bảng đo cô lập (storage thuần và content storage + layout manager đều rẻ, nên lỗi nằm ở đường layout của NSTextView): wrap theo view 0.6 ms; container 1000 / view 800: 20 ms; container 1e6 + hresizable: 21 ms; wrapper doc view với text view cố định = container: 0.4 ms. Cách sửa đã áp trong spike: text view đặt trong `FlippedDocumentView` (wrapper), `autoresizingMask = []`, `isHorizontallyResizable = false`, `frame.width == container.width`, scroll ngang chạy vì wrapper rộng hơn clip view.
2. **Không đổi width container / frame sau khi đã layout.** Đổi giữa phiên (để dòng dài mới vừa) làm mỗi lần gõ tốn 13 ms từ đó trở đi (đã thử: thứ tự set, `invalidateLayout`, gỡ / gắn lại container: không cứu). Đổi width trước layout (lúc `load`) thì rẻ. Cách dùng: chọn width lúc mở file = max(3 000 px, (dòng dài nhất + 300 ký tự) x advance), cap 20 000 px; dòng gõ vượt width thì tự wrap (đã đo: gõ 800 ký tự vẫn 1 ms). Muốn đổi width giữa phiên phải nạp lại text (chưa đo cách này).
3. **Chiều cao tài liệu là ước lượng.** Trước khi layout, `frame.height` ước 575 592 px; layout xong ra 294 223 px (đúng 15 px / dòng). Thanh cuộn nhảy khi kéo thả tới giữa file chưa duyệt. `scrollRangeToVisible` đến dòng xa không đáng tin trong cấu hình wrapper: spike tự cuộn theo `layoutFragmentFrame` (`EditorView.scrollTo(line:)`). Cần ghi vào thiết kế "goto line", thanh cuộn.
4. **NSTextView không có nhiều con trỏ.** `setSelectedRanges` với nhiều range không rời nhau chỉ giữ 1 range (test `testNativeNSTextViewKeepsOnlyOneSelection`). Phải tự làm danh sách con trỏ (`CursorSet`), gõ / xoá lùi áp cho mọi con trỏ trong 1 undo group (đã làm, có test), overlay vẽ caret phụ, Cmd+click thêm con trỏ, Esc về 1 con trỏ. Chưa làm: chọn cùng từ kế tiếp (Cmd+D), selection nhiều đoạn, di chuyển phím mũi tên cho mọi con trỏ, dán nhiều con trỏ.
5. **Rendering attributes thay cho sửa storage.** `NSTextLayoutManager.addRenderingAttribute` cho màu highlight, không đụng `NSTextStorage`, không làm undo / IME hỏng. Chi phí áp ~48 dòng nhìn thấy nằm trong p95 gõ đã đo.

## Phần TextKit 2 thiếu, phải tự làm, ước lượng công cho SPEC-08a P6

| Phần | Trạng thái spike | Ước lượng thêm (người-ngày) |
|---|---|---|
| Gutter (số dòng, diff, bookmark, fold) | số dòng + diff + bookmark xong; thiếu fold, click chọn dòng, kéo chọn nhiều dòng | 2 |
| Nhiều con trỏ đầy đủ | gõ / xoá / caret phụ xong; thiếu di chuyển, Cmd+D, selection nhiều đoạn, undo nhóm theo con trỏ | 4 |
| Tìm / thay | regex find / replace all xong, 1 undo group; thiếu thanh UI, highlight kết quả, tìm kế / trước, tìm trong selection (nên dùng engine Rust chung với Windows) | 3 |
| Highlight thật bằng tree-sitter (`core-syntax`) | lexer tay thay thế; cần span màu từ Rust qua FFI, chuyển offset UTF-8 / UTF-16 | 3 |
| Cuộn / goto line / minimap / thanh cuộn chính xác | cuộn theo fragment xong; thiếu xử lý ước lượng chiều cao, minimap | 3 |
| Wrap bật / tắt đổi giữa phiên | chưa làm: đổi width giữa phiên chậm (phát hiện 2), cần nạp lại text | 1 |
| Auto-indent, ngoặc cặp, comment toggle, tab / space | chưa làm | 3 |
| IME QA thực tế, accessibility, drag and drop, spell off | chưa làm | 3 |
| Tổng | | khoảng 22 người-ngày cho editor mức Monaco tối thiểu |

## Kịch bản chưa đạt / chưa kiểm

- Kịch bản 4 phần QA tay IME Telex / VNI (cổng G0): chưa làm, cần chủ nhân hoặc máy có bàn phím; mở `S7Editor.app` (Debug build trong DerivedData) gõ thử `viet` + `ee` + `j`, `toans`, đổi dấu giữa từ, gõ giữa file, hoàn tác sau gõ. Nếu hỏng: cách sửa ghi tại đây, không đổi sang thư viện ngoài (C9).
- Highlight bằng tree-sitter thật chưa đo (chưa có `core-syntax`); số highlight hiện là lexer tay.
- Cuộn bằng sự kiện trackpad thật (momentum) chưa đo; số cuộn đo bằng cuộn lập trình ở 60 px và 1200 px mỗi frame, có `layoutSubtreeIfNeeded` + `displayIfNeeded`, không đo GPU compositing. 60 fps thật trên màn hình cần Instruments (`os_signpost` đã gắn) ở vòng QA.
- `NSTextView` cửa sổ không hiển thị (window đặt ngoài màn hình): số vẽ là chi phí CPU đồng bộ, không gồm WindowServer.
- Soak 8 giờ, rò RAM lâu dài: ngoài phạm vi.

## Ghi chú bất biến

- Engine và `NSTextStorage` phải khớp từng ký tự sau mọi sửa (kể cả marked text, undo, thay hàng loạt): test `testRandomEditsKeepEngineInSyncWithString`, `testTelexSimulation...`, `testUndoRedo500Steps`.
- Sửa thay nhiều đoạn dùng `shouldChangeText(inRanges:replacementStrings:)` 1 lần để thành 1 undo group.
- `GutterRuler.clientView` đặt là text view (documentView là wrapper).
