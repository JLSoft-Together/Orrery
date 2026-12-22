# Đề bài gói M8 (mac), giao cho sonnet

Gói M8 của Orrery, app macOS: so sánh và điều hướng code. Làm trong /Users/jin/work/web/Orrery (master). `git status` phải sạch rồi mới sửa. Không đụng /Users/jin/work/web/Orrery-mac-m4 (agent khác đang làm Settings điện thoại / Telegram ở đó).

Đọc trước và tuân thủ: /Users/jin/work/web/Orrery/.planning/native-ui/mac-kit/rules.md. Khác biệt:
- Có agent khác build Swift cùng lúc: `swift build --build-tests -j 3`, mỗi lúc 1 lệnh build. Cả bộ test (khoảng 1 phút, sau khi build): `bash /Users/jin/work/web/Orrery/.planning/native-ui/mac-kit/full-test.sh /Users/jin/work/web/Orrery <scratchpad>/m8full`. Đang sửa thì chỉ chạy bundle liên quan.
- KHÔNG sửa `apps/core` hay `apps/win`, không chạy cargo, không build lại core. Trước khi kết luận core thiếu một channel phải tìm trong `ui-api/src/channels.tsv` và `core-desk/src`. Logic chỉ có trong `core_vm` mà chưa có FFI: viết bằng Swift nếu đơn giản và có test (đối chiếu test / golden của bản Rust), còn lại ghi vào báo cáo.
- Chuỗi mới: key tiền tố `m8.`, chèn cùng định dạng key lân cận, không ghi lại cả file Localizable.xcstrings. File dùng chung (Package.swift, Router/AppModel*.swift, ChannelEventBridge.swift, MainMenu, Shortcuts) chỉ thêm dòng tối thiểu. Chữ trên UI viết cho người dùng, không nhắc "core" hay tên channel.
- KHÔNG viết comment trong code, mọi loại.

Đọc mục "M8" trong .planning/native-ui/GAP-mac-native.md, .code_index/lookup-native-mac.md, mac-git-remote.md, mac-git-checkpoint.md, code apps/mac/Sources/{FeatureFiles,FeatureGit,FeaturePalette}, bản Windows (apps/win/src/features/{compare,files,quickopen}, vm/{text_compare,wt_compare}.rs).

Phạm vi theo thứ tự ưu tiên:
1. Tìm chữ toàn thư mục + danh sách TODO, bấm kết quả mở đúng file và dòng (đã có `FilesModel.reveal`).
2. Outline của file đang mở, đi tới định nghĩa / nơi dùng (F12 / Shift+F12).
3. So hai đoạn chữ (max 512 KB, 10.000 dòng).
4. So hai worktree, lấy file từ worktree kia.
5. Markdown xem song song, cây JSON / YAML. KHÔNG làm panel HTTP trong gói này.
Mục nào không kịp làm tốt thì để nguyên và báo thẳng.

An toàn: "lấy file từ worktree kia" ghi đè file đang có, nên đúng 1 confirm nêu rõ file nào, từ đâu, ghi vào đâu (core đã hỏi thì app không hỏi lại); chặn khi file đó đang có chữ chưa lưu ở pane Files; bản cũ phải còn lấy lại được (Trash hoặc cách Windows đang làm), không thì nói rõ trong confirm. Markdown: không tải ảnh / link từ mạng, không chạy HTML / script, link chỉ mở khi người dùng bấm và chỉ http / https. Tìm kiếm: huỷ được, có max kết quả, trả lời muộn bị bỏ, bỏ qua file nhị phân và file quá lớn. Main thread không làm diff hay phân tích file lớn.

Test bắt buộc: phủ đường lỗi, huỷ, trả lời muộn, file quá lớn, tên file có dấu cách / tiếng Việt; worktree trên repo git TẠM, không đụng repo Orrery hay worktree thật. Test chờ điều kiện dữ liệu, không chờ số lần gọi channel. Snapshot cho màn mới (1 sáng, 1 tối; ảnh sáng phải thật sự nền sáng).

Chạy cả bộ test SAU lần sửa code cuối. Báo cáo theo mẫu mac-rules.md (max 20 dòng), ghi rõ ai hỏi confirm khi lấy file, lỗi nghi có ở bản Windows hoặc core. Chờ test chạy xong hẳn rồi mới kết thúc; tin nhắn cuối cùng phải là chính bản báo cáo đầy đủ, không phải một dòng "Gate".
