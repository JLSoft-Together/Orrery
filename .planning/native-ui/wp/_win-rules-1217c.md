# Luật đợt win 2026-12-17 (c), build được phép

Áp dụng `_win-rules-1217b.md`, TRỪ mục "CẤM BUILD" và các mục suy ra từ nó (không compile, chép chữ ký, report "CHƯA COMPILE"). Thay bằng:

- Được chạy cargo trong `apps/win` và `apps/core`, chỉ phạm vi gói: `bash ../../.jin/logs/wc.sh <tên log> test --locked -j 4 --lib <filter>` hoặc `--test <tên>`. Không chạy cả bộ, không `clean`, không `update`, không lệnh cargo thiếu `--locked`. Không sửa `Cargo.lock`.
- Agent khác cũng sửa `apps/win`. Lỗi compile nằm ở file của agent kia: chờ 2 phút rồi chạy lại, không sửa hộ.
- Đọc dòng `exit` và số pass / fail trong output; không nối `echo` rồi lấy mã kết thúc.
- `clippy --all-targets -- -D warnings` phải sạch ở file của gói.
- Nguồn `gpui-pre` có trong `~/.cargo/registry/src/*/gpui-pre-*`, được đọc.
- Test ghi git chạy trên repo tạm (`tests/git_support/mod.rs`), so nội dung thật. Không bao giờ fetch / push tới remote thật: remote trong test là repo bare trên đĩa.
- Lệnh git chạy trên repo người dùng phải đi qua kênh `ccm:*` của core-desk (có kiểm root, hỏi xác nhận, quét secret). Không viết đường git thứ 2.
- Có màn mới thì thêm cảnh vào `tests/scene_support/tools.rs` + `scenes.json`; hộp thoại mở bằng `.then(...)`. Chụp: `ORRERY_SCENES_OUT=<thư mục ngoài baseline>`, `ORRERY_SCENES_ONLY=<tên>`, bỏ biến `SHELL`. KHÔNG ghi vào `tests/shots/baseline`. Tự xem ảnh.
