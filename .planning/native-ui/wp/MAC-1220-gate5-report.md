# MAC-1220 gate 5 report (HEAD b12bf9ac)

| Bước | Kết quả |
|---|---|
| mac-core | up to date |
| swift build --build-tests | build complete |
| swift test --skip-build --no-parallel | 20 bundle, 1312 test, 0 fail |
| mac-arch-check | 25 violations (đích <= 25, đạt) |
| index-check | ok 144 file, 0 lỗi |
| npm run qa -- --no-cargo | 0/0 pass (25 file đổi nhưng không có check nào map tới), không lỗi |

Test fail: không có. Snapshot fail: không có, không ghi baseline.

Ghi chú: lệnh test không in tổng 1276 như batch 4 gate; tổng 1312 cộng từ dòng "Executed" của 20 bundle (swift-testing 0 test mỗi bundle không tính).
