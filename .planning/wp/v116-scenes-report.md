## v116-scenes: DONE

Scene mới (apps/web/src/dev/scenes): launch-picker, launch-picker-single, pane-menu-continue, pane-menu-busy, limit-popover, limit-popover-none; helper paneSeed.ts; README scene cập nhật (cách mount: LaunchPicker, PaneMore, LimitResumeChip thật + seed workspace / terminals / accounts store).

NextQuotaBar.vue: 2 watch byHome bỏ `deep` (store thay cả object limits mỗi lần cập nhật nên watch nông đủ); test sẵn có gán lại `extras.limits` đã phủ, không cần thêm.

ui-shots `--tag v116`: lần đầu quota-bar OK (không CHANGED), 24 ảnh NEW; sau `--update-baseline` chạy lại: 40 OK, 0 CHANGED, 0 OVERFLOW, 0 CONSOLE, 0 ERROR.

Đã xem: launch-picker (dark 1280, light 375), launch-picker-single, pane-menu-continue / busy (dark 1280), limit-popover (dark 375), limit-popover-none (light 1280), quota-bar dark 1280. Khớp wireframe: hàng account có "Tự chọn" + chip A/B/C, ẩn khi 1 account; menu "Tiếp tục bằng" có tick "Đang dùng", mục busy mờ "Chờ agent xong", c.old "cần đăng nhập lại"; popover nút chính trên + "hoặc" + Schedule dưới, 375px không tràn; hết account: nút mờ "Tiếp tục bằng account khác" + cảnh báo. Quota popover có dòng theo account.

Lỗi UI thật: không thấy. Ghi chú nhỏ: menu "…" trong scene chỉ có nhóm account (không dựng TermPane); `limit-popover-none` nút chính dùng aria-disabled nên vẫn bấm được nhưng mờ.

Test: `npm run qa -- --no-e2e --no-cargo` PASS (typecheck + vitest related 44); vitest next / accounts / workspace / agent-tools: 114 file, 1041 pass.

File đổi: apps/web/src/dev/scenes/{launch-picker,launch-picker-single,pane-menu-continue,pane-menu-busy,limit-popover,limit-popover-none}.scene.ts, paneSeed.ts, README.md; apps/web/src/features/next/components/NextQuotaBar.vue; docs/qa/v116/**, docs/qa/baseline/**.
