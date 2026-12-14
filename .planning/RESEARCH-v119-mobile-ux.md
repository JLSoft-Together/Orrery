# RESEARCH v119: UI/UX và chức năng app điện thoại Orrery Remote

Ngày 08/12/2026. Chỉ nghiên cứu, không sửa code. Trang xem nhanh: `docs/research/v119-mobile/index.html`.

Chốt: app đã đi đúng hướng từ v107 (Hộp thư chat, "Chờ bạn" lên đầu). Phần ngộp còn lại nằm ở **nút trùng nhau**, **chữ thừa trên mỗi dòng / header**, **cài đặt rải 3 chỗ**, và **thêm 1 bước** trước khi tới Hộp thư. Đề xuất ưu tiên bớt, không thêm màn mới.

## 1. Hiện trạng

### Cách đo
- Code: `apps/mobile/lib` (đếm bằng `rg` + `wc -l`, bỏ `src/rust`, `l10n/app_localizations*`).
- Ảnh máy thật: `docs/qa/v107/Q1/*.png` (A21s, 20/11/2026). Ảnh cũ hơn code hiện tại: sau đó v113 thêm mic, ảnh, Away card, Queue, widget, tile.
- Đếm nút = số tap target nhìn thấy, đọc từ code widget (`IconButton`, `_RoundButton`, chip).

| Số đo | Giá trị | Cách đo |
|---|---|---|
| Dòng Dart | 34.823 | `rg --files -g "*.dart" lib`, bỏ file sinh, `wc -l` |
| Page / Screen | 28 class | `rg "class \w+(Page\|Screen)"` |
| Route + sheet + dialog | 33 chỗ gọi | `rg -c "MaterialPageRoute\|showModalBottomSheet\|showOrrerySheet\|showDialog"` |
| Chuỗi vi | 656 key | `app_vi.arb` |

### Màn chính và chỗ ngộp

| Màn | File | Có gì | Chỗ ngộp |
|---|---|---|---|
| Máy của tôi (mở app) | `app/home_page.dart`, `machine_card.dart` | Tiêu đề lớn, icon khoá app (`tune`), icon spike (`speed`), thẻ máy (tên, "2 pane", chip LAN + ms, chip "2 rảnh", menu), mục "Bản trùng tên", thẻ Thông báo, FAB Ghép máy | Chủ nhân có 1 máy vẫn phải bấm thêm 1 lần mới tới Hộp thư. Icon spike (bench) vẫn hiện ở bản release (`main.dart:195` truyền `onOpenSpike` không điều kiện). Thẻ Thông báo hiện lỗi dài 3 dòng ngay trang đầu |
| Hộp thư | `ui/chat/chat_home_page.dart`, `chat_home_row.dart` | Pill máy + 4 icon (tìm, shell mới, "...", +), tiêu đề "Hộp thư" 30px, Away card, nhóm "Chờ bạn, N" + nút Queue, nhóm "Gần đây" | 5 tap target trên header. "Shell mới" có ở 3 chỗ (header, sheet "+ Session mới", sheet "+" trong chat). Dòng hiện project kể cả khi trùng tên session ("api ... api"). Câu cuối còn markdown thô (`**`) vì `rowLastText` không strip. Mọi session Rảnh cũ nằm chung "Gần đây" |
| Chat | `chat_header.dart`, `chat_composer.dart`, `chat_sheets.dart` | Header: back, nút terminal, tên + dòng trạng thái (trạng thái, project, Chậm N ms), vòng context, "..."; composer: +, ảnh, mic, ô nhập, gửi / dừng, dải prompt, chip gợi ý | Nút "Xem terminal" có ở 3 chỗ (header, sheet "+", sheet "..."). Vòng context hiện cả khi 0%. Composer max 5 nút trên 1 hàng ở 360dp. Tin user / path dài chiếm cả màn (ảnh `a04-chat.png`: 1 lệnh node chiếm khoảng 1/3 màn) |
| Workspace cũ (4 tab) | `ui/workspace/workspace_page.dart` | Workspace, Quỹ đạo, Inbox, Cài đặt | Chỉ dùng khi máy tính chưa có chat proto; nhưng Hộp thư vẫn mở được Workspace + Quỹ đạo qua "..." nên có 2 cách xem cùng 1 dữ liệu |
| Cài đặt | `settings_body.dart`, `security/lock_settings_page.dart`, `app/home_page.dart` (PushTile) | Giao diện, Thông báo, Bảo mật, Máy, Giới thiệu | Rải 3 nơi: icon `tune` ở Máy của tôi (chỉ khoá app), thẻ Thông báo ở Máy của tôi, Cài đặt trong "..." của Hộp thư |
| Queue "Trả lời từng cái" | `ui/queue/*` | Thẻ từng câu hỏi, vuốt bỏ qua / hoãn | Phải mở trang riêng; câu hỏi 1 lựa chọn đơn giản vẫn tốn 2 lần bấm |

### Việc thật trên điện thoại (đối chiếu code + docs)
1. Xem agent nào chờ mình: Hộp thư nhóm "Chờ bạn", widget, tile, push.
2. Trả lời menu / xin quyền: bong bóng có nút trong chat, Queue, nút trên thông báo (mở app rồi gõ, ngoại lệ 6).
3. Gõ prompt, nói, gửi ảnh: composer.
4. Xem tiến độ: dòng hộp thư (tool đang chạy), chat.
5. Ít dùng: file / git / run, terminal, Quỹ đạo, Workspace lưới, checklist, run log.

## 2. Pattern tham khảo (không số liệu, chỉ cách làm)

| App | Pattern dùng được |
|---|---|
| GitHub Mobile | Inbox triage: vuốt Done / Save, lọc sẵn "Cần bạn"; mở thẳng tab cuối dùng |
| Slack | Mục "Activity" gom việc cần mình; trả lời ngay trên thông báo (RemoteInput) |
| Linear mobile | Inbox 1 dòng / mục, hành động nhanh bằng vuốt; chi tiết mới hiện meta |
| Claude / ChatGPT app | Header chat chỉ tên + menu; nút mic thay nút gửi khi ô trống; tin dài thu gọn |
| Vercel / Railway | Màn đầu là project gần nhất, đổi project bằng pill trên header |
| Termius | Terminal là chế độ phụ, mở từ menu; phím phụ chỉ hiện khi gõ |
| Android / iOS | Bottom sheet cho hành động phụ; thông báo có nút; widget + Quick Settings tile (Orrery đã có) |

## 3. Đề xuất (xếp theo giá trị / công sức)

| # | Tên | Công sức | Giá trị |
|---|---|---|---|
| 1 | Mở thẳng Hộp thư | S | Cao |
| 2 | Trả lời ngay trên dòng "Chờ bạn" | M | Cao |
| 3 | Header Hộp thư còn 2 nút | S | Cao |
| 4 | Dòng hộp thư sạch | S | Cao |
| 5 | Header chat gọn | S | Trung bình |
| 6 | Composer 1 hàng gọn | S-M | Trung bình |
| 7 | Tin dài tự thu gọn | S-M | Trung bình |
| 8 | Một chỗ Cài đặt, dọn Máy của tôi | S | Trung bình |
| 9 | Session cũ tự thu vào "Cũ hơn" | S | Trung bình |
| 10 | Push "Trả lời" mở chat có sẵn bàn phím | M | Trung bình |
| 11 | Gộp Workspace + Quỹ đạo thành 1 mục "Xem dạng pane" | M | Thấp-trung bình |
| 12 | Vuốt dòng hộp thư | M | Thấp |

### 1. Mở thẳng Hộp thư
- Vấn đề: mở app luôn vào "Máy của tôi"; 1 máy vẫn phải bấm thêm 1 lần.
- Đề xuất: nhớ máy mở gần nhất, mở app vào thẳng Hộp thư của máy đó. Pill máy trên header mở sheet đổi máy + "Ghép máy" + "Quản lý máy". Chưa có máy nào thì vẫn vào màn ghép.
- File: `main.dart`, `app/home_page.dart`, `ui/chat/chat_home_page.dart` (`_MachinePill`), `remote/machines.dart` (lưu id máy cuối).
- Rủi ro: deep link (`app/deep_link_host.dart`) và push mở pane phải vẫn đúng máy; máy cuối đã thu hồi thì rơi về danh sách máy.
- Công sức: S.

### 2. Trả lời ngay trên dòng "Chờ bạn"
- Vấn đề: câu hỏi Yes / No phải mở chat hoặc Queue rồi mới bấm.
- Đề xuất: dòng trong nhóm "Chờ bạn" có menu ≤ 3 lựa chọn thì hiện thêm hàng nút ngay dưới câu hỏi (nhãn ngắn, max 24 ký tự như push), kèm Hoàn tác 3 giây. Menu dài hơn thì nút "Trả lời" mở chat.
- File: `ui/chat/chat_home_row.dart`, `chat_home_page.dart`, dùng lại `ui/queue/queue_driver.dart` (gửi phím + Hoàn tác), `remote/chat_protocol.dart` (nhãn menu).
- Rủi ro: nằm trong ngoại lệ 6 (đã có "Inbox row button" từ v117), phím chỉ gửi khi chủ nhân bấm. Câu hỏi đổi giữa chừng phải chặn như `pushMenuStale`.
- Công sức: M.

### 3. Header Hộp thư còn 2 nút
- Vấn đề: pill + 4 icon + tiêu đề "Hộp thư" 30px chiếm khoảng 1/6 màn A21s trước dòng đầu tiên.
- Đề xuất: pill máy làm tiêu đề (bỏ chữ "Hộp thư" lớn), giữ "+" và "...". Tìm kiếm: kéo danh sách xuống thì hiện ô tìm (chỉ khi > 8 session). "Shell mới" chỉ còn trong sheet "+".
- File: `ui/chat/chat_home_page.dart`, `chat_home_sheets.dart`.
- Rủi ro: E2E / widget test dùng key `home-search`, `home-new-shell` phải cập nhật.
- Công sức: S.

### 4. Dòng hộp thư sạch
- Vấn đề: project lặp tên session; câu cuối còn `**`; dòng 2 có thể chen icon + nhãn lỗi + text.
- Đề xuất: ẩn project khi trùng tên (không phân biệt hoa thường); strip markdown (`**`, `` ` ``, `#`, link) trước khi hiện; dòng 2 chỉ 1 thứ: câu hỏi (chờ), tool đang chạy (đang chạy) hoặc câu cuối (rảnh).
- File: `ui/chat/chat_home_row.dart`, `chat_rows.dart`, `chat_text.dart`.
- Rủi ro: thấp; thêm unit test cho hàm strip.
- Công sức: S.

### 5. Header chat gọn
- Vấn đề: 5 nút + dòng trạng thái 3-4 mục; nút terminal trùng 3 chỗ; vòng context hiện cả khi 0%.
- Đề xuất: header còn back, tên + 1 trạng thái, "...". Terminal vào "...". Vòng context chỉ hiện từ 70% (khớp desktop G3 v107). "Chậm N ms" và "Mất mạng" giữ vì là cảnh báo.
- File: `ui/chat/chat_header.dart`, `chat_sheets.dart`, `chat_screen.dart`.
- Rủi ro: người hay xem terminal tốn thêm 1 lần bấm; có thể cho nhớ "mở terminal mặc định" theo pane.
- Công sức: S.

### 6. Composer 1 hàng gọn
- Vấn đề: +, ảnh, mic, ô nhập, gửi trên 1 hàng ở 360dp; ô nhập hẹp.
- Đề xuất: ô trống thì nút phải là mic, có chữ thì đổi thành gửi (kiểu app chat). Ảnh + "Shell mới" vào sheet "+". Bỏ "Xem terminal" khỏi sheet "+" (đã có ở "...").
- File: `ui/chat/chat_composer.dart`, `chat_media.dart`, `chat_sheets.dart`.
- Rủi ro: mic đang có luồng xin quyền + online / onDevice (`mic-online-allow`), cần giữ nguyên.
- Công sức: S-M.

### 7. Tin dài tự thu gọn
- Vấn đề: tin user hoặc path dài chiếm gần nửa màn, phải cuộn qua.
- Đề xuất: tin > 6 dòng thu lại + "Xem thêm"; path / lệnh dài (> 60 ký tự, không khoảng trắng) rút giữa `~/AppData/…/fake-claude.mjs`, chạm để mở đủ.
- File: `ui/chat/chat_items.dart`, `chat_markdown_view.dart`, `chat_list.dart`.
- Rủi ro: đổi chiều cao item làm nhảy vị trí cuộn; tính lại anchor khi mở rộng.
- Công sức: S-M.

### 8. Một chỗ Cài đặt, dọn Máy của tôi
- Vấn đề: cài đặt rải 3 nơi; icon spike hiện ở release; thẻ Thông báo lỗi 3 dòng.
- Đề xuất: Máy của tôi chỉ còn danh sách máy + Ghép máy. Khoá app, Thông báo, Giao diện về 1 trang Cài đặt (trong sheet pill máy hoặc "..."). Spike chỉ khi `kDebugMode`. Thẻ máy: bỏ ms khi LAN nhanh, chỉ hiện "Chờ bạn N" khi > 0.
- File: `app/home_page.dart`, `app/machine_card.dart`, `ui/workspace/settings_body.dart`, `main.dart`, `ui/kit/connection_banner.dart`.
- Rủi ro: thấp.
- Công sức: S.

### 9. Session cũ tự thu vào "Cũ hơn"
- Vấn đề: session Rảnh lâu nằm chung "Gần đây", danh sách dài dần.
- Đề xuất: "Gần đây" chỉ giữ session có hoạt động trong 24 giờ; còn lại vào nhóm "Cũ hơn (N)" thu sẵn, chạm để mở.
- File: `ui/chat/chat_rows.dart` (`groupChatRows`), `chat_home_page.dart`.
- Rủi ro: tìm kiếm phải quét cả nhóm thu.
- Công sức: S.

### 10. Push "Trả lời" mở chat có sẵn bàn phím
- Vấn đề: câu hỏi tự do (không phải menu) chạm thông báo chỉ mở pane, chưa focus ô nhập.
- Đề xuất: thêm nút "Trả lời" trên thông báo câu hỏi tự do: mở app (qua khoá app) vào chat, ô nhập focus, bàn phím bật. Không gửi gì tự động. Trả lời thẳng trong thông báo (RemoteInput) KHÔNG làm vì cần ngoại lệ mới.
- File: `push/push_present.dart`, `push/push_menu.dart`, `app/deep_link_host.dart`, `ui/chat/chat_screen.dart`.
- Rủi ro: thêm action id mới; giữ nguyên luật ngoại lệ 6, 8.
- Công sức: M.

### 11. Gộp Workspace + Quỹ đạo thành 1 mục "Xem dạng pane"
- Vấn đề: sheet "..." của Hộp thư có Workspace, Quỹ đạo, File git run, Cài đặt: 2 mục đầu là 2 cách xem cùng danh sách pane.
- Đề xuất: 1 mục "Xem dạng pane" mở Workspace; Quỹ đạo thành view mode trong đó. Shell 4 tab cũ chỉ giữ cho máy tính chưa có chat proto.
- File: `ui/chat/chat_home_sheets.dart`, `ui/workspace/workspace_page.dart`, `ui/monitor/monitor_page.dart`.
- Rủi ro: E2E và golden của Monitor; chủ nhân có thể vẫn dùng Quỹ đạo.
- Công sức: M.

### 12. Vuốt dòng hộp thư
- Vấn đề: hành động phụ (đổi tên, đóng, terminal) chỉ có qua nhấn giữ, khó tìm.
- Đề xuất: vuốt trái = Đã xem (bỏ khỏi "Chờ bạn" nếu là thông báo xong lượt), vuốt phải = Mở terminal. Nhấn giữ giữ nguyên.
- File: `ui/chat/chat_home_row.dart`, `chat_home_page.dart`.
- Rủi ro: thêm thao tác ẩn, ngược hướng "ít thứ"; làm sau cùng hoặc bỏ.
- Công sức: M.

## 4. Bỏ / ẩn bớt

| Mục | Ở đâu | Đề xuất |
|---|---|---|
| Icon spike (bench) | Máy của tôi | Bỏ ở release (`kDebugMode`) |
| Chữ "Hộp thư" 30px | Hộp thư | Bỏ, pill máy làm tiêu đề |
| Icon "Shell mới" | Header Hộp thư, sheet "+" chat | Chỉ giữ trong sheet "+ Session mới" |
| Icon tìm kiếm | Header Hộp thư | Kéo xuống để tìm, chỉ khi > 8 session |
| Nút "Xem terminal" | Header chat, sheet "+" | Chỉ giữ trong "..." |
| Vòng context 0-69% | Header chat | Ẩn dưới 70% |
| Project trùng tên session | Dòng hộp thư, header chat | Ẩn |
| "N ms" khi LAN nhanh | Thẻ máy | Ẩn, chỉ hiện khi chậm hoặc relay |
| Chip "N rảnh" | Thẻ máy | Ẩn; chỉ "Chờ bạn N" khi > 0 |
| Thẻ Thông báo lỗi dài | Máy của tôi | Về Cài đặt, 1 dòng |
| Mục "Bản trùng tên" | Máy của tôi | Về "Quản lý máy" |
| Quỹ đạo trong "..." | Hộp thư | Gộp vào "Xem dạng pane" |

## 5. Ảnh demo

Ảnh Codex cho đề xuất 1 + 2 + 3 + 4 (Hộp thư mới) ở `docs/research/v119-mobile/img/`, nhúng trong trang HTML.
