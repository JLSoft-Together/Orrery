# QA phản hồi theo thời gian (O6, G4)

Checklist của WP-09.18. Id `QA-FB-nn`. Nguồn quy tắc: SPEC-04 (WP-04.16), `core_vm::feedback` (win, `apps/win/src/ui/kit/feedback.rs`) và `apps/mac/Sources/OrreryUI/Kit/Feedback.swift`. Khuôn: `qa/_template.md`.

Ghi `OK` / `FAIL <bug>` / `N/A <lý do>` vào cột Win và Mac. Ký: dòng `OK <tên> <yyyy-mm-dd>` trong `docs/qa/native/gates/G4-<os>-<yyyymmdd>.md`, rồi `node scripts/gate.mjs G4 --part manual`. Thời gian chạy dự kiến 40 phút mỗi nền tảng.

## Quy tắc (mốc tính từ lúc bấm)

| Thời gian chờ | Phải thấy | Không được |
|---|---|---|
| < 100 ms | không hiện gì | nháy spinner, nháy disable |
| 100 ms đến < 1 s | nút / vùng bị disable, chặn click lần 2 | spinner |
| 1 s đến 3 s | spinner nhỏ tại chỗ (mốc hiện thật 1200 ms vì hoãn 200 ms) | spinner phủ cả màn, đổi bề rộng nút |
| > 3 s | spinner + nhãn theo bước ("Đang quét 1 200 thư mục") (hiện thật từ 3201 ms) | nhãn chung chung "Đang tải", spinner không nhãn |
| mọi mức | bề rộng nút / dialog giữ nguyên (nội dung `opacity 0` giữ chỗ) | nút co giãn khi spinner hiện, layout nhảy |
| mọi mức | không timer riêng trong feature (chỉ `Wait` / `FeedbackWait`, `delayed`, `follow`, `KitTimer.delayed`) | `Task.sleep`, `.timer(`, `asyncAfter` trong `features/` |

Ngoại lệ hợp lệ trong `scripts/lint-feedback.allow`: peek rail (hover delay, không phải chờ việc).

## Cách làm chậm giả

- Thao tác thật chậm: `scripts/demo-fixture.mjs` (repo lớn, 50k file), ổ ngoài chậm, mạng giới hạn.
- Ép thời gian: chưa có cờ delay trong app; dùng mạng giới hạn (Network Link Conditioner trên mac, `clumsy` trên Windows) hoặc repo lớn. Ghi cách đã dùng vào cột kết quả.
- Đo bằng tay: quay màn hình 60 fps, đếm khung từ lúc bấm tới lúc hiện. 100 ms là 6 khung, 1 s là 60 khung.

## Checklist theo màn

Cột "Mức chờ" là mức mong đợi của thao tác trên dữ liệu chuẩn (máy chủ nhân, repo Orrery). Cột "Kiểm" là cách làm chậm giả để chạm đủ mốc.

| ID | Màn | Thao tác | Mức chờ | Quy tắc cần thấy | Kiểm | Win | Mac |
|---|---|---|---|---|---|---|---|
| QA-FB-01 | Disk | Bấm Scan thư mục home | 5 s đến 3 phút | > 3 s: nhãn bước (thư mục / số file đã quét), nút Scan disable, bề rộng giữ | quét ổ có > 200k file; xem nhãn đổi theo tiến độ | | |
| QA-FB-02 | Disk | Tìm trong kết quả scan | < 100 ms | không hiện gì, không nháy | gõ 3 ký tự, quay 60 fps, không có khung spinner | | |
| QA-FB-03 | Disk | Xác nhận xoá file (dialog) | 200 ms đến 5 s | dialog chặn Esc / scrim từ 100 ms, spinner chân dialog từ 1200 ms, nhãn bước nếu > 3 s | xoá thư mục 5 GB nhiều file nhỏ | | |
| QA-FB-04 | Files | Mở thư mục gốc project lớn | 100 ms đến 2 s | < 1 s chỉ mờ danh sách; 1 đến 3 s spinner góc phải; không phủ cả cây | repo 50k file | | |
| QA-FB-05 | Files | Search trong project | 50 ms đến 1 s | < 100 ms không hiện gì; kết quả cũ giữ tới khi có kết quả mới | gõ nhanh 5 ký tự liền | | |
| QA-FB-06 | Files | Mở file 5 MB | 100 ms đến 1 s | chỉ disable / mờ vùng viewer, không spinner phủ pane | mở `Cargo.lock` lớn hoặc log 5 MB | | |
| QA-FB-07 | Changes (git) | Mở tab Changes, tải diff | 100 ms đến 3 s | danh sách file hiện trước, diff mờ + spinner nhỏ, không chặn chọn file khác | repo có 500 file đổi | | |
| QA-FB-08 | Changes (git) | Bấm Commit | 200 ms đến 2 s | nút Commit disable từ 100 ms, spinner trong nút từ 1200 ms, bề rộng nút không đổi | bật hook pre-commit chậm 2 s | | |
| QA-FB-09 | Changes (git) | Commit có quét secret | 300 ms đến 5 s | nhãn bước "Quét secret" rồi "Commit" nếu > 3 s | diff 5 MB | | |
| QA-FB-10 | Run | Bấm Start app | 2 s đến 60 s | spinner từ 1200 ms, nhãn bước "Build" / "Cài" / "Chạy" từ 3201 ms, nút Start giữ bề rộng | project Android hoặc Tauri | | |
| QA-FB-11 | Run | Release preflight + build APK / AAB | 30 s đến 10 phút | nhãn theo bước (preflight, build, ký, gom file), mỗi bước đổi nhãn, nút disable | bản release thật | | |
| QA-FB-12 | Run | Start AVD (emulator) | 10 s đến 90 s | nhãn bước, nút Start AVD disable, không khoá các nút khác | AVD lạnh | | |
| QA-FB-13 | Devices | Refresh danh sách adb | 100 ms đến 2 s | < 1 s chỉ disable nút Refresh; 1 đến 3 s spinner nhỏ cạnh nút | rút / cắm thiết bị khi bấm | | |
| QA-FB-14 | Settings | Check for updates | 500 ms đến 5 s | nút Check disable, spinner từ 1200 ms, nhãn bước > 3 s ("Đang hỏi server"); nút kênh khác disable, không đổi bề rộng | giới hạn mạng 50 kbps | | |
| QA-FB-15 | Settings | Đăng nhập tài khoản (login flow) | 3 s đến 60 s | nhãn bước (mở trình duyệt, chờ xác nhận), có thể huỷ | thử đăng nhập thật | | |
| QA-FB-16 | Settings | Đổi trang, tải số liệu (usage / channel) | 100 ms đến 1 s | không spinner phủ trang, trang cũ giữ tới khi có dữ liệu mới | mạng chậm | | |
| QA-FB-17 | Workspace | Mở session mới (Claude / Codex) | 300 ms đến 3 s | pane có chỗ giữ sẵn, spinner nhỏ trong pane từ 1200 ms, không chặn pane khác | mở khi máy tải 80% CPU | | |
| QA-FB-18 | Workspace | Mở layout đã lưu (6 pane) | 500 ms đến 4 s | pane hiện dần (shimmer đúng kích thước), không spinner phủ cả cửa sổ | layout 6 pane | | |
| QA-FB-19 | Launch | Mở project từ launcher | 200 ms đến 2 s | nút Open disable, spinner trong nút từ 1200 ms | project có 3 session cũ | | |
| QA-FB-20 | Orbit | Mở chi tiết session | 100 ms đến 1 s | < 100 ms không hiện gì; chi tiết cũ giữ tới khi có mới | session có 5 000 dòng transcript | | |
| QA-FB-21 | Inbox | Bấm choice trả lời | 100 ms đến 1 s | nút bấm disable, không bấm đúp được (một câu trả lời duy nhất) | bấm đúp nhanh | | |
| QA-FB-22 | Agent / history | Export transcript | 200 ms đến 3 s | nút Export disable, spinner trong nút từ 1200 ms | session lớn | | |

## Kiểm tự động và kiểm chéo

- `node scripts/lint-feedback.mjs`: 0 vi phạm (spinner phủ cả màn, timer riêng trong `features/`). Win quét `apps/win/src/features/**/*.rs`, mac quét `apps/mac/Sources/Feature*/**/*.swift`, bỏ file test.
- `qa-fast` chạy lint này khi diff chạm `features/`.
- Test đơn vị mốc: `cargo test -p core-vm feedback` và `swift test --filter FeedbackTests` (do chủ nhân chạy).
- Dòng nào FAIL: ghi bug vào `bug_pool/`, ghi id `QA-FB-nn` + nền tảng.

## Ghi chú còn mở

- Tính tới 2026-12-16, mới `settings/update_view.rs` (win) dùng `Wait` / `Feedback` thật; mac Kit sẵn (`KitButton(feedback:)`, `DialogCard(feedback:step:)`, `KitList(feedback:)`) nhưng chưa feature nào truyền `feedback:`. Các dòng còn lại sẽ FAIL cho tới khi feature chuyển dần; đây là việc của port feature, không phải lỗi checklist.
- Dòng QA-FB-01 đến 22 là danh sách thao tác chậm tìm được từ mã (`scan`, `search`, `commit`, `start`, `refresh`, `check`, `open`); thêm dòng khi feature mới có thao tác chậm.
