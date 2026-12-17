# WIN-DATA17 (G1): bản release dùng dữ liệu thật
- Mục tiêu: bản `apps/win` build release thay được bản Tauri đang cài: thư mục `%LOCALAPPDATA%\ccm`, cổng mặc định của host-core (4317), keyring `Orrery`. Bản debug GIỮ NGUYÊN thư mục, cổng, keyring dev.
- Đọc: `GAP-win-native.md` mục 3 và A1, `SPEC-10-release-migration.md` mục 2, 3, 4, `apps/win/src/vm/core_env.rs`, `boot/{single,tauri_compat}.rs`, `host-core/src/config.rs`, `core-bridge/src/lib.rs`.
- Vùng file: `apps/win/src/vm/{core_env,git_process}.rs`, `apps/win/src/boot/**`, `apps/win/tests/core_host.rs`, file test mới. Core chỉ sửa khi bắt buộc, ghi report.
- An toàn dữ liệu (quan trọng nhất):
  - KHÔNG chạy bản release, KHÔNG đọc / ghi `%LOCALAPPDATA%\ccm` thật, keyring `Orrery` thật, cổng 4317 / 4320 / 4419 trong lúc làm. Chọn cấu hình là hàm thuần nhận `release: bool` + tra env, test bằng thư mục tạm.
  - Test và e2e không bao giờ được rơi vào dữ liệu thật, kể cả khi chạy `cargo test --release`.
  - Tauri đang chạy thì native từ chối mở (đã có); thêm test cho đường này với cấu hình release.
  - File dữ liệu ghi bởi bản cũ: liệt kê từng file native sẽ đọc / ghi trong `ccm/`, file nào đổi schema thì bản cũ còn đọc được không. Không tự migrate, không xoá. Có file ghi đè không quay lại được thì đề xuất backup lần đầu chạy.
- Env ghi đè (`CCM_DATA_DIR`, `CCM_PORT`, `CCM_KEYRING_SERVICE`, `ORRERY_WIN_PREFS_DIR`) vẫn thắng mặc định.
- `orrery-bridge` + `instance.json`: test native ghi đúng file để hook tìm thấy.
- Kiểm: test đỏ trước; `core_host`, test `boot`, `arch`, clippy. Model: opus. Report: `WIN-DATA17-report.md`.

## Nhật ký
- 1: đọc xong; phát hiện keyring và accounts fallback đọc env process, không theo lookup của apps/win
- 2: kiểm kê file trong ccm, đối chiếu schema với tag v4.1.1
- 3: thấy secret_store gom keyring và xoá mục cũ, bản 4.1.1 sẽ mất khoá; đưa vào phần sửa bắt buộc ở core
- 4: test đỏ ở host-core (4 fail: keyring cách ly, giữ mục keyring cũ x2, accounts theo data dir)
- 5: host-core xanh 1249/1249, clippy sạch; viết tests/data_release.rs và core_env/tests.rs
- 6: test đỏ (1 fail: chưa claim ở boot) rồi nối claim, channel_id, data_dir, shield; data_release + boot + arch + core_host 26/26
- 7: lib 126/126; viết report, chờ test core và clippy
- 8: test boot core 25/25, clippy apps/win sạch; chờ test tích hợp host-core
- 9: host-core tích hợp 11/11; chốt report
