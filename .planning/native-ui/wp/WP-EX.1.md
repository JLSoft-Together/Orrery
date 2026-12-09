# WP-EX.1 scripts/wp-next.mjs

Mục tiêu: `node scripts/wp-next.mjs --machine mac|win [--json] [--limit N]` in WP sẵn sàng theo máy. Spec: EXECUTION 5.1, 5.2, 1.2, 1.4.
File chạm: `scripts/wp-next.mjs`, `scripts/wp-next.test.mjs`.
Tự kiểm: `node --test scripts/wp-next.test.mjs`.

## Nhật ký
- Viết script: đọc wp.json, wp-status.json, parse cột file chạm từ SPEC (wp.json không có), đường găng từ WP-INDEX.md.
- Test: 12 xanh. Chạy thật mac: 11 WP sẵn sàng; win: 2 + 10 WP any ẩn.
