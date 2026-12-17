# Luật chung đợt win 2026-12-17 (b)

- Đọc `.planning/native-ui/wp/_common-rules.txt` trước. Đợt này được sửa `apps/`; mục "spikes" ở file đó không áp dụng.
- Không comment trong code (mọi loại). Không git commit / push / stash / reset / checkout / worktree. Không thêm trailer.
- Không chạy app Orrery đang mở (cổng 4317 / 4419), không đụng emulator 127.0.0.1:*. Không gửi phím vào pane thật.
- Chỉ sửa trong "Phạm vi" của brief. File khác: ghi vào report mục "Ngoài phạm vi". `.code_index/*`, `wp-status.json`, `PROGRESS.md`: cấm (main làm).
- i18n `apps/win/i18n/*`: chỉ thêm key của mình bằng Edit nhỏ (file dùng chung với 2 agent khác), đọc lại ngay trước khi sửa. Đủ en + vi.
- Text UI không em dash, không chấm giữa. Không "trần" (max), không "watchdog" (deadline chờ ...).
- CẤM BUILD (chủ nhân chốt 17/12, ổ cứng gần đầy): không `cargo check / build / test / clippy / run / fetch`, không rust-analyzer, không tool LSP, không `rustup`, không tải crate. Luật này đè mọi lệnh cargo ghi trong brief hay `_common-rules.txt`. Không đổi `Cargo.lock`, không thêm crate.
- Vì không compile được, bù bằng đọc kỹ: mỗi hàm / kiểu / trait gọi tới phải mở đúng định nghĩa và chép đúng chữ ký (tham số, lifetime, `&mut Window` / `&mut Context<T>`, `Option` / `Result`, feature `cfg(feature = "host")`, `cfg(windows)`). API gpui / gpui-kit / `windows`: chỉ dùng dạng gọi đã có sẵn trong repo (`apps/win`, `spikes/native`), hoặc đọc nguồn trong `~/.cargo/registry/src` nếu có. Thêm trường vào struct / biến thể vào enum: `rg` mọi chỗ khởi tạo và `match`, sửa hết, kể cả `tests/`. Kiểm import thừa / thiếu, borrow, move vào closure.
- Kiểm cú pháp bằng `rustfmt +stable --check --edition 2024 --config skip_children=true <file>` nếu máy chạy được (lỗi thì bỏ cờ config; lỗi nữa thì bỏ qua, không cài thêm gì); chỉ `--check`, không ghi file. `node scripts/native-arch-check.mjs` được chạy.
- Vẫn viết test đầy đủ, nhưng report phải ghi "CHƯA COMPILE, CHƯA CHẠY TEST", trạng thái cao nhất là PARTIAL. Thêm mục "Điểm nghi ngờ khi compile": từng `file:line` chưa chắc chữ ký / borrow, và lệnh test cần chạy sau.
- File tối đa 400 dòng (model / store 300). Logic thuần tách khỏi UI và có unit test. Logic có sẵn trong `core-vm` / `host-core` thì gọi, không viết bản thứ 2. Tìm bằng `node ~/.claude/jin/scripts/kb.mjs explore|symbols` trước, rồi `rg`.
- Hiệu năng là ưu tiên 1: không IO trên thread UI, không timer lặp khi màn không hiện.
- Xong mỗi bước: thêm 1 dòng "Nhật ký" ở cuối brief. Trước khi trả lời: ghi report `<id>-report.md` (DONE / PARTIAL / BLOCKED, đã đổi theo file, tiêu chí n/m, test với số thật, rủi ro, ngoài phạm vi, CHƯA NHÌN nếu chưa có ảnh, đề xuất dòng index + commit message tiếng Anh). Câu trả lời cuối ≤ 15 dòng.
- Không quét cả ổ (`find /`, `rg` từ gốc ổ, `Get-ChildItem C:\ -Recurse`): 2 lệnh như vậy đã ăn 22% CPU suốt 30 phút. Nguồn `gpui-pre` KHÔNG có trên máy này, đừng tìm. Không để lệnh chạy nền sót lại khi kết thúc.
- `apps/core` là edition 2021 (không `if a && let ...`), `apps/win` là 2024.
