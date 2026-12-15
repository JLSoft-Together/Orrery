# core-desk-telegram: bot Telegram

Đường vào: `apps/core/crates/core-desk/src/telegram/mod.rs` (`register`, `handle`), host `apps/core/crates/host-core/src/hosts/telegram.rs` + `extra.rs`.

## File chính

| File | Vai trò |
|---|---|
| `apps/core/crates/core-desk/src/telegram/api.rs` | gọi Bot API (URL ghi đè bằng `CCM_TELEGRAM_URL_OVERRIDE` khi test, đọc ở `telegram/mod.rs`) |
| `apps/core/crates/core-desk/src/telegram/poll.rs` | long poll nhận update |
| `apps/core/crates/core-desk/src/telegram/inbound.rs` | tin nhắn vào -> pane (chỉ tài khoản đã pair) |
| `apps/core/crates/core-desk/src/telegram/outbound.rs` | gửi tin, topic theo project |
| `apps/core/crates/core-desk/src/telegram/buttons.rs`, `callback.rs` | nút `telegram_send`, callback gõ giá trị vào pane |
| `apps/core/crates/core-desk/src/telegram/commands.rs` | lệnh `/...` |
| `apps/core/crates/core-desk/src/telegram/report.rs` | báo cáo tự động |
| `apps/core/crates/core-desk/src/telegram/pane_link.rs`, `routes.rs` | link pane với topic |
| `apps/core/crates/core-desk/src/telegram/settings.rs` | cấu hình, token niêm phong |
| `apps/core/crates/core-desk/src/telegram/sanitize.rs` | làm sạch nội dung |
| `apps/core/crates/core-desk/src/telegram/mt/` | kết nối MTProto (`CCM_TELEGRAM_MTPROTO`) |

Phía vỏ: `apps/core/crates/host-core/src/episodes.rs` (episode Telegram / phone), `apps/core/crates/host-core/src/hosts/telegram.rs` (`telegram.runLog`, `telegram.ask`, `telegram.askWait`, `telegram.terminals`, `telegram.type`).

## Đường lệnh (2026-12-14)

- `routes.rs::Tg::ask` -> `fast.rs::Tg::answer_here` trước: `status`, `send` (không ảnh), `answer` xử lý thẳng ở Rust từ `St.links` (link pane web đẩy qua `set_panes`, có `preset` + `busy`) + `telegram.terminals` (status từ StoreTap) + `telegram.type` (gõ PTY qua control `input` của core-pty, bracketed paste, `\r` sau 200 ms). Pane `busy` (prefill / compact / typeKeys), status khác `idle` / `working`, có ảnh, không tìm thấy pane -> hỏi trang như cũ. Gõ xong emit `ccm:telegram-event {typed}` để trang ghi note inbox + toast.
- Hỏi trang: `fast.rs::Tg::ask_page` -> `telegram.ask` chờ 6s; chậm thì vỏ giữ request (`apps/core/crates/host-core/src/workspace/gate.rs`, không gửi lại trừ khi trang reload), bot đăng "Đang mở Orrery" 1 lần (`fast::with_notice`, đặt ở `poll.rs::on_update`) rồi `telegram.askWait` chờ thêm 60s. Lỗi cụ thể: `offline` / `loading` / `noReply` (`text.rs::inbound`). Hỏi nền (ticks) không có notice thì trả `noReply` ngay.
- Trang báo sẵn sàng: `preload.ts` `onOrrery` setter gửi `ccm:orrery-ready` -> `Shell.gate.set_ready`; `PageLoadEvent::Started` của main reset. macOS: `apps/shell/src/wake.rs` đặt `WKPreferences.inactiveSchedulingPolicy = none` cho webview chính + `NSProcessInfo` activity trong lúc hỏi.


## Ghép + token (2026-12-15, ST-B)

- Dán token: `settings.rs::Tg::set` gọi `discover.rs::Tg::check_token` (getMe bằng token mới, trước khi niêm phong). Telegram trả 401/404 -> `invalid-token`, không lưu. OK -> lưu `bot` + `bot_id` (không gọi getMe lại) và tự bật `enabled`. Lỗi mạng -> vẫn lưu, không tự bật, spawn `who_am_i` như cũ.
- Ghép bằng deep link `t.me/<bot>?start=<mã>`: `message.rs::command_of` nhận `/start <6 số>` chỉ trong chat riêng -> `Command::Pair`, cùng luật `commands.rs::on_pair` (PAIR_MS 5 phút, `PAIR_TRIES` 5 / người, `PAIR_TRIES_TOTAL` 50). `/start <gì đó>` trong group (link `?startgroup=`) -> `Help`, không bao giờ thành prompt. Lệnh `@bot pair <mã>` cũ giữ nguyên. Test: `telegram/tests_pair.rs`.

## Bản tin, bảng, duyệt (2026-12-15, đợt 2 G2 / G24 / G26, docs §11an-l)

- G2 `/dem` (alias `brief`, member read được): `brief.rs` (thuần: đếm `history.json` theo project dài nhất, `brief_html` max 8 dòng, `signature`, `hourly_due`, `morning_due`) + `brief_run.rs` (`brief_reply`, `brief_tick` từ `tick`, nút `dp` / `wq` -> danh sách nút `fc`). Cài đặt `brief {morning, hours 0|1|2|4}` + mốc `briefMark` / `briefDay` / `briefAt` / `briefSig` trong `telegram.json`. Theo giờ: chỉ gửi khi signature đổi + đủ `hours`; bỏ qua giờ yên lặng; check tốn kém max 5 phút / lần (`brief_checked`). Không có số "file đã sửa" (không nguồn tin cậy).
- G24 `/board` chỉ owner: `board.rs` (thuần: trang 8 hàng, `row_line`, mute 2h) + `board_run.rs` (1 bảng / chat, max 5, TTL 12h, `board_tick` 60s, `editMessageText` chỉ khi đổi, qua `take` + `hold_left`). Nút `bt` (tail 30), `bs` (qua xác nhận `st`), `bm` (mute RAM `St.muted`, `episodes.rs` bỏ done / waiting, lỗi vẫn báo), `bp` (trang). Quyền: `callback.rs` `OWNER_BUTTONS` + `READ_BUTTONS`.
- Chuỗi: `text_board.rs` (en + vi). Menu `MENU_EN` / `MENU_VI` thêm `dem`, `board`, `load`. Test: `telegram/tests_board.rs`.
- G26 cách S: chỉ sửa mô tả `mcp/tools.json` `telegram_send` (ví dụ cổng duyệt OK / Sửa / Dừng) + câu trả về của tool (`mcp/t_telegram.rs`). Orrery không tự gắn nút.
- Web: `features/telegram/components/TelegramBrief.vue` trong tab Report, i18n `tgBrief.*` ở `telegram-v120.ts`, kiểu `TelegramBrief` / `parseTelegramBrief` ở `packages/shared/src/telegram.ts`.

## Mẫu trả lời + đã gặp (2026-12-15, đợt 2 G25 / G27, ngoại lệ 15)

- G25: setting `templates` (max 8, nhãn max 24, nội dung max 200, id 1-8 chữ số / chữ) trong `telegram.json`, thuần ở `templates.rs` (`read_templates` lỏng, `sanitize_templates` chặt, `offers`, `still_waiting`, `rows`). Web: `TelegramTemplates.vue` ở tab Receive, logic `features/telegram/lib/templates.ts`, kiểu `packages/shared/src/telegramTemplates.ts`.
- Tin `question` không phải menu (không `ask.options`) hoặc `waiting`, có `since`: `episodes.rs::episode_keys` gọi `template_run.rs::template_rows` thêm nút `tp:<key 12>` (2 nút / hàng, group `tp:<terminal>:<since>`). Permission không có nút.
- Bấm (`callback.rs` -> `on_template`): `tp` nằm trong `OWNER_BUTTONS` (chỉ owner). Kiểm `telegram.terminals`: status `waiting`, `since` trùng, `waitingFor` không phải permission; sai -> "No longer valid" / "Không còn hợp lệ", gỡ nút. Đúng -> link pane không `busy` thì gõ thẳng `telegram.type` (submit), còn lại hỏi trang `answer` (có pane) hoặc `send` (terminal). Xong: toast "Sent" / "Đã gửi", gỡ nút, đăng dòng `template_sent`.
- G27 run failed: `runs.rs::note_seen` gọi `crate::errseen::note_file` (id = run session id, text = `run_text(code, detail)`, ngày local `day_key`), ghi dù Telegram tắt; đếm >= 2 thì `run_failed_report` thêm dòng `seen_line` vào đầu tin. Web gọi cùng id nên không đếm 2 lần.
- Test: `templates.rs` (4), `tests_templates.rs` (4).

## Bất biến

- Chỉ tin nhắn từ tài khoản đã pair mới được submit vào pane; nút `telegram_send` do agent gắn thì chạm vào là gõ giá trị (ngoại lệ chủ nhân duyệt, docs §11an, `docs/core-principle.md`).
- Nội dung gửi ra qua mask secret; token không về trang.
- `telegram/doc.rs::Tg::send_doc` (kênh `desk:tg-doc`): gửi 1 file `.md` bằng `sendDocument` vào topic của project / pane, max 50 MB; dùng cho xuất session (v111).

## Liên kết

- Web: `web-remote.md` (`features/telegram`). Skill: `bot-tele-receive`, `bot-tele-send-notify`. Plan: `.planning/PLAN-v82-*.md`.
- G7 `/load` (member read được): `load.rs` (thuần: `read_sample`, `slot_cap` cùng công thức `footerSys/slots.ts`, `load_line` 1 dòng + icon theo 70 / 90) + `Tg::load_reply`. CPU / RAM từ host `telegram.load` = `shell/sys_sample::sample()` (nguồn của FooterSysChip); slot dùng = pane `working` của các project có route Telegram (không thấy pane project chưa nối). Thiếu CPU lẫn RAM thì báo "chưa đọc được", không bịa số. Không có ghim `/board` (spec G2 không đòi).
