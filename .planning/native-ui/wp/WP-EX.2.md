# WP-EX.2 native-arch-check

Mục tiêu: `scripts/native-arch-check.mjs` quét dòng file + comment cho crate native mới, apps/win/src, apps/mac/Sources.
Spec: EXECUTION.md 3.1, 3.2 (dòng cuối), 3.3.
File chạm: scripts/native-arch-check.mjs, scripts/native-arch-check.test.mjs.
Tự kiểm: node --test scripts/native-arch-check.test.mjs; node scripts/native-arch-check.mjs.

## Nhật ký
- Viết script + test, 8 test pass, chạy repo: 0 vi phạm (mặc định).
