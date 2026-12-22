# Đề bài gói M4b (mac), giao cho sonnet

Gói M4b của Orrery, app macOS: phần còn lại của điện thoại và Telegram trong Settings. Làm trong worktree /Users/jin/work/web/Orrery-mac-m4 (nhánh wp/mac-m4). `git status` phải sạch rồi mới sửa. Không đụng /Users/jin/work/web/Orrery (agent khác đang làm so sánh / điều hướng code ở đó).

Đọc trước và tuân thủ: /Users/jin/work/web/Orrery/.planning/native-ui/mac-kit/rules.md. Khác biệt:
- Có agent khác build Swift cùng lúc: `swift build --build-tests -j 3`, mỗi lúc 1 lệnh build. Cả bộ test (khoảng 1 phút, sau khi build): `bash /Users/jin/work/web/Orrery/.planning/native-ui/mac-kit/full-test.sh /Users/jin/work/web/Orrery-mac-m4 <scratchpad>/m4bfull`. Đang sửa thì chỉ chạy bundle liên quan.
- KHÔNG sửa `apps/core` hay `apps/win`, không chạy cargo, không build lại core. Trước khi kết luận core thiếu một channel phải tìm trong `ui-api/src/channels.tsv`, `core-desk/src` và `host-core/src`. Logic chỉ có trong `core_vm` mà chưa có FFI: viết bằng Swift nếu đơn giản và có test đối chiếu bản Rust; phần liên quan bảo mật mà không chắc thì để nguyên và ghi vào báo cáo.
- Chuỗi mới: key tiền tố `m4b.`, chèn cùng định dạng key lân cận, không ghi lại cả file Localizable.xcstrings. File dùng chung (Package.swift, Router/AppModel*.swift, ChannelEventBridge.swift) chỉ thêm dòng tối thiểu. Chữ trên UI viết cho người dùng, không nhắc "core" hay tên channel.
- KHÔNG viết comment trong code, mọi loại.

Đọc mục "M4" trong .planning/native-ui/GAP-mac-native.md, .code_index/mac-settings-setup.md, docs/core-principle.md (mục 7, 8, 11, 13, 15), code Settings hiện có của mac, bản Windows (apps/win/src/vm/remote_{relay,share,push,phone,guard}.rs, setup_telegram.rs, setup_tele_routes.rs, features/settings/{remote_*,telegram*}.rs) và handler core tương ứng (`remote-relay-*`, `remote-push-*`, `remote-guest`, `remote-install`, `telegram-*`).

Phạm vi theo thứ tự ưu tiên:
1. Push: bật / tắt theo từng máy, "Kèm nội dung" theo từng máy, gửi thử.
2. Link chia sẻ chỉ xem: chọn pane, thời hạn 30 phút tới 24 giờ, danh sách link đang mở, thu hồi.
3. Relay: xem trạng thái, cài, gỡ, xoá Worker.
4. Gửi APK / AAB cho điện thoại đã ghép.
5. Telegram: giờ yên lặng, tóm tắt, mẫu trả lời.
6. Còn sức mới làm: log truy cập, mạng tin cậy / chặn.
Mục nào không kịp làm tốt thì để nguyên và báo thẳng.

An toàn: mọi thứ mặc định tắt như core quy định, app không tự bật. Link chia sẻ, mã vé, khoá, token relay / Cloudflare không vào log, thông báo lỗi, UserDefaults hay snapshot; hiện link chỉ khi vừa tạo, có nút chép, xoá khỏi bộ nhớ khi đóng hộp. Ô nhập token dùng ô bí mật, xoá ngay sau khi gửi. Tạo link chia sẻ phải nêu rõ pane nào, bao lâu và khách thấy gì. Xoá Worker, gỡ relay, thu hồi link, gửi APK có đúng 1 confirm nêu hậu quả (core đã hỏi thì app không hỏi lại). Trạng thái phải theo dữ liệu core trả về, không đoán là đã tắt / đã thu hồi khi chưa có xác nhận. Mẫu trả lời Telegram chỉ là chữ do chủ máy viết; app không tự gửi.

Test bắt buộc: channel giả; TUYỆT ĐỐI không gọi mạng, không Cloudflare, không bot Telegram, không điện thoại thật, không đọc keyring hay `~/Library/Application Support/ccm`. Phủ: lỗi, huỷ confirm, trả lời muộn sau khi đóng màn, thu hồi hỏng thì link vẫn hiện là đang mở, bí mật không còn trong model sau khi đóng, thời hạn ngoài khoảng bị từ chối. Test chờ điều kiện dữ liệu, không chờ số lần gọi channel. Snapshot cho màn mới (1 sáng, 1 tối; ảnh sáng phải thật sự nền sáng; dữ liệu giả, không có mã trông như thật).

Chạy cả bộ test SAU lần sửa code cuối. Báo cáo theo mẫu mac-rules.md (max 20 dòng), ghi rõ mỗi thao tác xoá / thu hồi / gửi thì ai hỏi confirm, bí mật đi qua đâu, lỗi nghi có ở bản Windows hoặc core. Chờ test chạy xong hẳn rồi mới kết thúc; tin nhắn cuối cùng phải là chính bản báo cáo đầy đủ, không phải một dòng "Gate".
