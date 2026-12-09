## WP-EX.1 DONE

Đã đổi: `scripts/wp-next.mjs` (362 dòng), `scripts/wp-next.test.mjs` (12 test), `.planning/native-ui/wp/WP-EX.1.md`.
Xong khi agent 3/3: ready theo 5 điều kiện + ưu tiên (đường găng, refs_from, size); cảnh báo doing trùng file; lệch phase max 1; có test fixture.
Xong khi cổng: n/a.
Test: `node --test scripts/wp-next.test.mjs` 12 xanh.
Spec sai: không.
Hot file cần thêm: `scripts/jin-scripts.json` thêm `"wp-next": "node scripts/wp-next.mjs"`; package.json thêm `"wp:next"`.
Dòng lookup đề xuất: `chọn WP sẵn sàng | scripts/wp-next.mjs::computeNext`.
Commit message đề xuất: `feat(scripts): wp-next chọn WP sẵn sàng theo máy (WP-EX.1)`.
