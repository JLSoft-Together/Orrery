# So phần adb: jin-tools (`crates/jin-adb`) và Orrery (2026-12-22, gói D3)

Viết tắt: `D` = `apps/core/crates/core-desk/src/devices`, `R` = `apps/core/crates/core-desk/src/run`. Phần agent trên thiết bị (input, screencap, uidump) thuộc gói D1, D2, không so ở đây.

| Mục | Orrery đang có | jin-tools hơn gì | Chốt | Lý do |
|---|---|---|---|---|
| Cài XAPK / APKS / APKM có split | chỉ `.apk` (`D/install.rs`) | chọn split theo ABI, mật độ, SDK, đọc `toc.pb` | LẤY, đã làm (`D/bundle*.rs`) | thiếu hẳn, người dùng phải giải nén tay |
| OBB trong bundle | không | đẩy OBB sau khi cài | LẤY, đã làm, chỉ `Android/obb/<package>` | game dạng XAPK thiếu OBB thì không chạy |
| Ghi vào `Android/data` từ bundle | không | cho phép | BỎ | hiếm, mở rộng vùng ghi từ file không tin cậy; gói có mục này bị từ chối |
| Cờ cài `-d`, `-g`, bypass target SDK thấp | `-r -t` | tuỳ chọn trong UI | BỎ | không hạ cấp ngầm; chưa có nhu cầu |
| Tự gỡ khi khác chữ ký | báo lỗi `signature` | hỏi rồi gỡ và cài | BỎ | giữ hành vi cũ; đã có `ccm:dev-reinstall` có confirm |
| Mã lỗi cài | 8 mã (`D/install.rs::classify_install`) | thêm `OLDER_SDK`, `TEST_ONLY`, `MISSING_SPLIT`, `INVALID_APK` | Một phần: `MISSING_SPLIT` thành `no-split` cho bundle. `OLDER_SDK`, `INVALID_APK` để sau | hiện rơi vào "cài lỗi" chung, đổi thì đụng contract `.apk` |
| Tiến độ và huỷ khi cài | thanh trạng thái theo từng máy | byte đã gửi, huỷ giữa chừng | Để sau | cần kênh event mới; đáng làm khi OBB lớn |
| Nói thẳng giao thức server 5037 | gọi binary adb (`D/adb.rs`) | nhanh, có tiến độ | BỎ | không thêm bản thứ hai; crate `core-adb` thuộc D1 |
| File trên máy | `D/devfs.rs`, `D/files.rs` (list, pull, push, xoá, mkdir, huỷ, tiến độ) | sync protocol, rename, tên lạ không qua `ls` | BỎ (rename: để sau) | đã có đủ dùng |
| Forward | không | thêm, xoá rule theo serial | Để sau | chưa có chỗ dùng trong UI |
| Reverse | `ccm:dev-reverse` | liệt kê rule | BỎ | đủ cho Metro, dev server |
| Logcat | log của app đang Run (`R/android/runner_watch.rs`), theo dõi crash `qa_lab/watch.rs`, log trong QA case | xem logcat mọi app, lọc, tìm | Để sau | là cả một màn hình mới, không ghép nhỏ được |
| QA preset | `ccm:dev-ui-set` (night, font, density, animation, locale), `D/variants.rs` | thêm demo mode thanh trạng thái, kích thước màn | Để sau (ứng viên số 1: demo mode cho Shots) | thiếu nhỏ, không chặn việc |
| Danh sách app | thao tác theo package của project (`D/qa_actions.rs`, appdata) | liệt kê mọi app, gỡ, force-stop, chi tiết | Để sau | cần màn hình mới |
| Intent / deep link | `ccm:dev-launch` (URI, activity) | extras, category, flags | BỎ | đủ cho deep link; extras có thể gõ ở terminal |
| Wireless, pair, QR, mDNS | `D/manager.rs`, `D/qr.rs` | nhớ máy wifi | BỎ | Orrery đã có, có cả nhớ máy |
| Tải platform-tools khi chưa có adb | tìm SDK sẵn (`R/android/env.rs`), không tải | tự tải và giải nén | Để sau | người dùng Android hầu hết đã có SDK; tải binary về chạy cần kiểm nguồn kỹ |

## Ghi chú phần đã làm

- `ccm:dev-install` nhận thêm `.xapk`, `.apks`, `.apkm`; `ccm:dev-reinstall` và nút phone vẫn chỉ `.apk`.
- Kênh mới `ccm:dev-bundle-info` (chỉ desktop, không đụng thiết bị): đọc manifest base APK trước khi hỏi. Confirm hiện package, version, dung lượng, tên thiết bị, có OBB hay không, asset pack bị bỏ. Không đọc được package (cả `.apk`) thì không cho cài.
- Hộp chọn file: chỉ luồng cài (`kind: install`) thấy 3 đuôi mới; Build check vẫn chỉ `apk`, `aab`. Mac chưa có UI cài APK nên không sửa Swift.
- Bundle cài bằng session riêng (`pm install-create`, `install-write` qua stdin, `install-commit`); lỗi hoặc timeout thì `install-abandon` đúng id đó. Timeout theo dung lượng: 10 phút cộng 1 giây mỗi MiB, max 30 phút mỗi bước.
- Asset pack trong `.apks`: install-time được cài, fast-follow và on-demand bỏ qua và nêu tên; đọc không được (thiếu delivery type, targeting theo texture / device tier / country / device group) thì từ chối `asset-pack`.
- Giải nén: kiểm chỗ trống ổ đĩa trước (chừa 64 MiB), cộng dồn max 4 GiB; lúc khởi động xoá thư mục `orrery-bundle-<16 hex>` cũ hơn 1 giờ của đúng user.

## Giới hạn

- Không có session id (`install-create` timeout), app Orrery bị tắt giữa chừng, hoặc `.apk` đơn cài bằng `adb install`: không abandon được, Android tự dọn session cũ. Orrery không quét xoá session của app khác.
- Cài bundle chưa có nút huỷ.
- Không hỗ trợ zip64 (gói hoặc OBB trên 4 GB), báo `bad-bundle`.
- Windows không kiểm chủ sở hữu khi dọn thư mục tạm (thư mục temp đã riêng theo user).
- Chưa đo trên máy thật: session qua `shell` stdin trên máy cũ, quyền ghi `Android/obb` trên Android 11 trở lên, chưa thử `.apks` thật của bundletool.
