## WP-EX.2 DONE
- Đã đổi: scripts/native-arch-check.mjs (mới), scripts/native-arch-check.test.mjs (mới), .planning/native-ui/wp/WP-EX.2.md (brief)
- Xong khi (agent): đạt. Quét 13 crate native có thật + apps/win/src + apps/mac/Sources (chưa tồn tại, bỏ qua); --all thêm 15 crate cũ; --spikes thêm spikes/native; --json; --warn-only; exit 1 khi vi phạm.
- Xong khi (cổng): CHƯA KIỂM, lệnh: node scripts/native-arch-check.mjs
- Test: node --test scripts/native-arch-check.test.mjs -> 8 pass / 0 fail
- Chạy repo mặc định: scanned 53 files, 0 violations. --all: 34 vi phạm (crate cũ, không sửa). --spikes: 8 vi phạm, đều là file UniFFI sinh tự động (s2ffi.swift, OrreryFFI.swift).
- Spec sai: không có
- Hot file cần thêm: scripts/jin-scripts.json: thêm "arch-native": "node scripts/native-arch-check.mjs"; package.json: "check:arch": "node scripts/native-arch-check.mjs"
- Dòng lookup.md: scripts/native-arch-check.mjs::scan, checkFile, findComments (đếm dòng + comment crate native)
- Commit message: feat(scripts): native-arch-check line count and comment scan (WP-EX.2)
