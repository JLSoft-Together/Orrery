# PLAN mac theo kịp Windows (2026-12-22)

Chủ nhân 22/12: "Làm tiếp mac". Làm trên máy mac, mỗi lúc 1 subagent, 1 lệnh build, không worktree.

## Căn cứ

- Channel core dùng trong `apps/win/src`: 340 tên (có vài tên giả trong test). Trong `apps/mac/Sources`: 139. Mac còn gọi core qua FFI nên con số chỉ là manh mối.
- Đã tìm trong code UI mac (22/12). Bảng chi tiết từng mục `file:line` ghi vào `native-ui/GAP-mac-native.md` (đối chiếu trước khi giao gói).

| Mảng | Mac đang có | Thiếu |
|---|---|---|
| Sửa file | `Kit/CodeEditor.swift` có, `FeatureFiles` chỉ có cây file và xem | Sửa + lưu, tự lưu (công tắc Settings có, chưa thấy chỗ dùng), nháp khôi phục, tạo / đổi tên / xoá, outline / usages, lịch sử file, blame |
| Git | Changes, commit, stash, diff, ghi chú, Git Log; Review with Codex mở được pane | Push, amend, stash pop / drop, discard all, checkpoint, so ảnh (fetch và nhánh đã có trong Git Log) |
| PR / CI / worktree | Không thấy | Toàn bộ `gh-pr`, `gh-ci`, `gh-issues`, `wt-*` |
| Accounts | Danh sách + chọn | Thêm, đăng nhập, xoá, tài khoản GitHub |
| Telegram | Trạng thái, bật / tắt, gửi thử | Ghép, route theo project, topic |
| Điện thoại (Remote) | Bật / tắt, gỡ máy | Ghép máy mới, vai trò, đổi tên, relay, push, share link |
| Disk | Bản đồ dung lượng + xoá | Dọn rác, app + file sót, trùng lặp, snapshot, chuyển ổ, RAM, Organize, dữ liệu agent |
| Run | Danh sách config, chạy, log, thiết bị | Sửa / nhập config, build check, so APK, release-check, kiểm code, problem bar |
| So sánh | Không thấy | Hai đoạn chữ, hai worktree |
| Agent tools | Prompt, queue, plan, secret | Extensions cài / gỡ, quyền, ghi chú, memory doctor, nguồn context |

## Gói việc (thứ tự theo việc dùng hằng ngày)

| Gói | Nội dung | Phụ thuộc | Trạng thái |
|---|---|---|---|
| M0 | Build core mac + `swift test` cả bộ, lấy mốc | - | XONG |
| M1a | Sửa file: gắn CodeEditor, đọc / lưu qua core, đĩa đổi, conflict, tự lưu, giữ model đang sửa, hỏi khi đóng tab, thoát app qua luồng hỏi của core (opus) | M0 | XONG, 1878 test đạt |
| M1b | Nháp khôi phục, tạo / đổi tên / xoá, xin quyền thư mục (sonnet) | M1a | XONG, 1906 test đạt |
| M2 | Git: push có xem trước, amend, stash pop / drop, discard all, đánh dấu hết conflict, checkpoint; lịch sử file, blame, so ảnh | M1a | XONG. Còn hở: incoming / outgoing, so ảnh trong Git Log, turn review theo session |
| M3 | PR / CI / worktree | M2 | XONG. Còn hở: lệnh setup / cleanup của worktree (`.orrery/worktree.json`), checklist trước merge, chip CI ở header / rail |
| M4 | Accounts, Telegram, ghép điện thoại + relay + push + share link | M0 | XONG. Còn hở: cài / gỡ file Firebase, trang tải APK app điện thoại, chia sẻ pane shell |
| M5 | Run: sửa / nhập config, problem bar, build check, so APK, release-check, cài APK vào máy | M1a | XONG MỘT PHẦN. Còn: gỡ rồi cài lại (core có `ccm:dev-reinstall`), mở file:dòng cho config custom, banner lỗi trong pane Files |
| M6 | Disk: dọn rác, app, trùng lặp, snapshot, chuyển ổ, RAM | M0 | XONG trừ sunburst |
| M7 | Disk: Organize, dữ liệu agent | M6 | XONG |
| M8 | So sánh hai đoạn chữ, hai worktree; outline / usages | M1, M3 | XONG. Còn hở: cây YAML, F12 chỉ chạy khi đang sửa file, "Dừng" tìm kiếm chỉ bỏ kết quả |
| M9 | Agent tools: extensions, quyền, ghi chú, memory doctor | M0 | XONG MỘT PHẦN. Còn: cài MCP từ catalog và nguồn tự nhập, chip chờ limit, resume từ handoff, báo session bị chồng file, chọn cách xử lý prompt trùng |
| M11 | Ngoài các gói trên: khôi phục backup, bug report, onboarding statusline / hooks, preview Layout / Flutter | M1b | XONG MỘT PHẦN: khôi phục backup, báo lỗi, quyền thư mục, hộp bật statusline / hooks. Còn: preview Layout / Flutter, tự mở lại app sau khi khôi phục (`MacUi.quit` bỏ qua `restart`), sao lưu / khôi phục phần Giao diện và Cài đặt trên mac |
| M10 | Test cả bộ, đóng gói dmg Preview, chủ nhân thử | tất cả | |

## Luật

- Hành vi, câu chữ, số confirm theo Windows; core đã hỏi thì app không hỏi lại.
- Không comment, i18n en + vi, màu qua token, status = icon + chữ + màu, file max 400 dòng, `AppModel.swift` max 300.
- Logic thuần để trong core-vm / model, có unit test; view mới có snapshot.
- Không chạy app thật, không đụng `~/Library/Application Support/ccm`, keyring, token. Mật khẩu và token chủ nhân tự nhập.
- Test từng gói bằng `swift test --filter`, cả bộ khi hết gói. Commit khi gói đã review và test; push chờ chủ nhân.
