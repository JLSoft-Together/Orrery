# MAC-1220 gate 6 report

HEAD: 97989b3a. Không sửa code nguồn.

## Kết quả

| Bước | Kết quả |
|---|---|
| mac-core.mjs | up to date |
| swift build --build-tests -j 4 | ok (chỉ warning ld __eh_frame) |
| swift test --skip-build --no-parallel | 1338 test case passed, 0 fail, exit 0 |
| testThirtyBySixRenderAndUpdateTiming | passed 0.932s, không cần chạy lại |
| mac-arch-check | 25 violations (max 25, đạt) |
| index-check | ok 144 file, 0 lỗi |
| npm run qa -- --no-cargo | 0/0 pass (26 file đổi, không có check nào map tới) |

Snapshot fail: không có. Không ghi baseline.

## Ghi chú

- Số test lấy từ dòng "Test Case ... passed" trong log (1338). Cộng dòng "Executed" bị đếm đôi do suite lồng nhau.
- Ảnh tạm: không chụp screenshot nào. Log tạm nằm trong scratchpad.
