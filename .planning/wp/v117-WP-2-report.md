## v117-WP-2 — DONE
- Đã đổi: `features/click-menu/lib/inboxAnswer.ts` (plan: menu -> nút 1..3, question không có menu -> ô gõ), `stores/inboxAnswer.ts` (pick qua `menuQueue.answer` + kiểm sig/stamp, sendText qua prefill như Telegram answer, đánh dấu đã gửi theo item.stamp), `components/InboxAnswer.vue`, `InboxPanel.vue` (gắn dưới mỗi dòng), `InboxChip.vue` (hint Ctrl+Alt+Q luôn hiện từ sm trở lên, đọc từ askedShortcutText/shortcutText), `i18n/click-menu-v117.ts`, scene `dev/scenes/inbox-answer.scene.ts`.
- Tiêu chí: 5/5 (nút theo loại, ô gõ chỉ gửi khi Send/Enter, disabled tới khi stamp đổi, Open pane giữ, hint phím).
- Audit: dùng lại picker click-menu (`menuQueue.answer` -> `termMenu.pick` tự kiểm layout); không đụng TermPane, ptyClient, i18n gốc, core-principle.
- Review: menu đổi giữa chừng -> `itemForAnswer` + sig, trả `changed`; pane đóng -> `gone`; bấm 2 lần -> đã mark sent nên chặn; pane có prefill/compact -> `busy`, không ghi đè; Escape trong ô gõ vẫn đóng panel, phím khác không lọt vào keymap panel. Permission không có menu và multi-select hoặc >3 lựa chọn: chỉ Open pane.
- Test: `npm test -w @ccm/web -- src/features/click-menu` -> 13 files, 164 passed (có InboxAnswer.test.ts 8 test); `npm run typecheck -w @ccm/web` -> sạch.
- Nhìn: `ui-shots --scene inbox-answer --tag v117` 4 ảnh OK, 0 overflow, 0 console; sửa nhãn dài bị cắt ở 375 (truncate trong nút).
- Hot file cần thêm: `src/i18n/en.ts` thêm `import clickMenuV117 from '../features/click-menu/i18n/click-menu-v117'` (cạnh dòng 107) và `...clickMenuV117.en,` (cạnh dòng 136); `src/i18n/vi.ts` tương tự (dòng 108 và 137) với `.vi`; cập nhật snapshot `i18n/__snapshots__/keys.*.txt` nếu test keys đòi. Khóa mới: `v117.inboxAnswer.*`.
- Ngoài phạm vi: CHƯA KIỂM trên app thật (pty thật); permission không phát hiện được menu chưa có nút (cần menu parse confident).
- Commit message đề xuất: feat(inbox): answer menu and open questions from Inbox rows and show Ctrl+Alt+Q next to the chip
