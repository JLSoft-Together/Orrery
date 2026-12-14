# telegram

Telegram bot: gửi report, nhận lệnh từ tài khoản đã pair vào session, topic theo project, nút trả lời, link pane ↔ topic.

- Đường vào: `@features/telegram` (`TelegramToggle`, `TelegramSettings`, `hasTelegram`, `onTelegram`, `topicUrl`, `useTelegramStore`, `useTelegramLinks`, `openTelegramGlyph`, `installTelegramInbound`).
- `TelegramLinkDialog` nạp lazy trực tiếp trong WorkspaceView.vue.
- File chính: `components/TelegramSettings.vue` (vỏ trang Settings Telegram: wizard `TelegramSetup`, tab Topics / Receive / Report, `TelegramAdvanced`), `composables/useTopicMap.ts` + `useTopicTree.ts` + `useTelegramPanel.ts` (provide / inject), `stores/telegram.ts`, `composables/useTelegramInbound.ts`.
- `components/TelegramBrief.vue` (tab Report): bản tin sáng + theo giờ (`brief`), lệnh bot `/dem`, `/board` chạy ở core (`telegram/brief_run.rs`, `board_run.rs`).
- `components/TelegramTemplates.vue` (tab Receive): mẫu trả lời G25, nút `tp:` dưới tin hỏi chạy ở core (`telegram/template_run.rs`), chỉ owner, ngoại lệ 15.
- Bất biến: tin nhắn từ tài khoản đã pair mới được submit vào pane (docs §11an).
- i18n: `i18n/telegram-v82.ts`, `i18n/telegram-v120.ts` (`tgSetup.*`) import tĩnh trong `src/i18n/{en,vi}.ts`.
