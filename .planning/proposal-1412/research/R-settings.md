# R-settings: khảo sát UX Settings và setup Telegram (chỉ đọc, 14/12/2026)

## 1. Luồng setup Telegram hiện tại (chưa có gì tới bot nhận lệnh)

File chính: `apps/web/src/features/telegram/components/TelegramSettings.vue` (1556 dòng, template từ dòng 771). i18n vi: `features/telegram/i18n/telegram-v82.ts` (khối vi từ dòng ~380).

| # | Việc người dùng làm | Nơi | Trường / nút | Chữ hướng dẫn vi (key) |
|---|---|---|---|---|
| 0 | Mở Settings, trang Notify, kéo xuống phần Telegram (hoặc gõ tìm) | `PageNotify.vue:14-18`, `SettingsMenu.vue:113-166` | 0 | `setup.start` 6 từ |
| 1 | Sang Telegram, mở BotFather, /newbot, đặt tên + username (guide chỉ nói /newbot, không nói 2 câu hỏi), copy token | app Telegram | 0 | `guide.bot` (`telegram-v82.ts:665`) |
| 2 | Về Orrery, dán token, bấm Lưu | `TelegramSettings.vue:~800-830` (form `saveToken` dòng 97) | 1 input, 1 nút Lưu (+ Test, Xoá phụ) | `guide.token`, `tokenHint` 17 từ (dòng 387) |
| 3 | Bật công tắc "Bật Telegram" (đang tắt mặc định, `shape.rs:105`; chưa lưu token thì disabled) | `TelegramSettings.vue:~800` `data-telegram-enable` | 1 toggle | `enableHint` |
| 4 | Sang Telegram: tạo group, bật Topics, thêm bot, cấp admin | app Telegram | 0 | `guide.group` (+ `notAdminHint` 32 từ, dòng 525) |
| 5 | Gửi 1 tin trong MỖI topic, về Orrery bấm "Quét group & topic" | `TelegramSettings.vue:~870-880` `data-telegram-scan` (`scan` dòng 153) | 1 nút, 1 select chọn group nếu >1 | `guide.scan`, `scanHint` 38 từ (dòng 519), `noChats` 18 từ |
| 6 | Tab "Topic": gán project vào topic (select project + select topic + nút Thêm, hoặc kéo thả, hoặc dán link topic) | `TelegramSettings.vue:1179-1227` | 2 select + 1 nút (hoặc 1 input link + 1 nút) | `guide.route`, `topicMap.*`, `drag.howto` |
| 7 | Tab "Nhận lệnh": bấm "Ghép tài khoản", copy `@bot pair 123456`, sang Telegram gõ vào group (mã sống 5 phút, `PAIR_MS`, `settings.rs:9`) | `TelegramSettings.vue:1339-1360`, `pairCommand` dòng 677 | 2 nút (Ghép, Sao chép), hủy | `receive.pairHint` + `pairSay` 19 từ, `receive.intro` 56 từ, `receive.limits` 36 từ |
| 8 | Bật công tắc "Nhận lệnh" (mặc định `receive: true` từ commit 1d472b64, nên ghép xong tự bật: `commands.rs:57`) | `TelegramSettings.vue:1362` | 0 nếu mặc định giữ | `switchHint`, `needOwner` 15 từ |
| 9 | (Tuỳ chọn) bấm Cài `/bot-tele-receive`, và tab Báo cáo: 9 công tắc | `1458`, `1468-1511` | 1 nút + 9 điều khiển | `receive.commandHint`, nhiều hint |

Tổng (đường tối thiểu, bỏ bước 9): **8 bước**, 3 lần sang Telegram (BotFather, group, gõ mã ghép) = **6 lần chuyển app qua lại**, **3 tab** (Connect, Topic, Nhận lệnh) + 1 trang Settings, 1 ô nhập, ~7 nút/toggle phải bấm. Chữ hướng dẫn vi hiển thị trên đường tối thiểu: guide 57 + tokenHint 17 + scanHint 38 + intro 56 + limits 36 + pair 19 + switch 15 + start 6 = **khoảng 244 từ** (đếm `wc -w` từng khối), cộng **~50 từ** khi có lỗi (`noChats`, `notAdminHint`). Chưa tính 11 bullet "Việc làm được từ Telegram" (details gập, `receive.actions`) và `privacy`.

Điểm gây rườm rà cụ thể:
- Phải bấm Lưu rồi lại bật công tắc riêng (bước 2+3), trong khi token hợp lệ đã đủ ý định bật.
- Bước 5 "gửi tin vào mỗi topic rồi quét": do Telegram không cho bot liệt kê topic (`scanHint`); vẫn bắt thủ công.
- Ghép tài khoản (bước 7) ép gõ chuỗi vào group, 5 phút hết hạn, nằm ở tab thứ 3, tách khỏi connect.
- Ô "steps" 5 chip (`TelegramSettings.vue:750-761`: Bot, Group, Topic, Đã ghép, Nhận lệnh) giống checklist nhưng chỉ nhảy tab, không dẫn đi từng bước.

## 2. Tuỳ chọn Telegram trong Settings (key, mặc định `shape.rs:100-130`)

| Tab | Tuỳ chọn (key) | Mặc định | Ít khi đổi? |
|---|---|---|---|
| Connect | Token bot (`token`) | trống | cần |
| Connect | Bật Telegram (`enabled`) | tắt | cần (nên tự bật) |
| Connect | File lớn (`bigFiles` + `apiId` + `apiHash`, 3 bước, my.telegram.org) | tắt | **Nâng cao** |
| Connect | Đăng nhập tài khoản user (`TelegramAccountScan.vue`: phone, code, password) | không | **Nâng cao** |
| Connect | Chọn group (`chatId`) | auto | cần nếu >1 |
| Topic | Map project/session tới topic (`routes`, `sessionRoutes`) | trống | cần; lọc/tìm/hide-empty/collapse là phụ |
| Nhận lệnh | Ghép tài khoản (`pairCode`) | chưa | cần |
| Nhận lệnh | Nhận lệnh (`receive`) | bật | tự động, ít đổi |
| Nhận lệnh | Trả lời người lạ (`stranger.enabled`, `stranger.text`) | bật, text trống | **Nâng cao** |
| Nhận lệnh | Thành viên đọc / full (`members`, tối đa `TELEGRAM_MEMBERS_MAX`) | trống | **Nâng cao** |
| Nhận lệnh | Cài `/bot-tele-receive` (`receiveInstalled`) | chưa | **Nâng cao** |
| Báo cáo | Kèm câu trả lời cuối (`includeReply`) | tắt | trung bình |
| Báo cáo | Báo khi cần chủ nhân (`waiting`) | bật | ít |
| Báo cáo | Digest (`digest`) | tắt | **Nâng cao** |
| Báo cáo | Báo xong sau N phút (`doneMinutes`) | 1 | ít |
| Báo cáo | Cảnh báo (`alerts`) | bật | ít |
| Báo cáo | Giờ yên lặng (`quiet`: from/to) | tắt, 23:00-07:00 | trùng `settings.quiet` ở `SettingsNotify.vue:198` |
| Báo cáo | Tóm tắt cuối ngày (`summary`: at) | tắt, 21:00 | **Nâng cao** |
| Báo cáo | Ghim trạng thái (`pinStatus`) | tắt | **Nâng cao** |
| Báo cáo | Icon topic (`topicIcons`) | tắt | **Nâng cao** |
| Báo cáo | Cài lệnh báo (`commandInstalled`) | chưa | **Nâng cao** |
| Báo cáo | Health (chỉ đọc) | - | chỉ khi lỗi |

Khoảng 21 mục đổi được + 83 phần tử tương tác (ước lượng đếm tag `<button|ToggleSwitch|input|select`, `TelegramSettings.vue` + `TelegramAccountScan.vue`). Có thể giấu **11 mục** vào "Nâng cao".

## 3. Settings tổng

Nguồn: `core/lib/uiTypes.ts:13`, `SettingsMenu.vue:408-417`, `components/index.ts:80-289`.

10 trang, đếm control ước lượng (tag tương tác trong template, gồm cả component con; "ước lượng"):

| Trang | Ước lượng | Gồm |
|---|---|---|
| general | ~9 | ngôn ngữ, login item, restore, awake, tips, office, keyHints |
| appearance | ~20 | theme, stars x3, font x3, zoom |
| workspace | ~32 | editor (9 mục), workspace, saved prompts, shortcuts |
| notify | ~17 + Telegram ~83 = **~100** | toast, event, sound, quiet, idle, break, stuck, budget, phone, rồi Telegram nhúng (`PageNotify.vue`) |
| remote | ~102 | enable, QR, relay, push, devices, guard |
| devices | ~143 (dài nhất theo đếm tag, nhiều là danh sách thiết bị) | adb, devices |
| accounts | ~16 | |
| integrations | ~12 + deepseek | GitHub, statusLine, Run, XML, Capture, DeepSeek |
| data | ~20 | data, disk, access, backup, agentData |
| about | ~4 | update, tour, whatsNew, bug report |

Trang dài thật cho người dùng: **notify** (SettingsNotify + Telegram 4 tab chung 1 trang, Telegram riêng 1556 dòng) và **remote**.

Trùng lặp:
- Giờ yên lặng: `SettingsNotify.vue:198` (`settings.quiet`) và Telegram `telegram.quiet` (`TelegramSettings.vue:1480`).
- Awake: `general` (`awake.setting`) và `remoteAwake` (`remoteV97.awake`).
- Báo cáo bật/tắt: `notifyEnable` (notify) vs Telegram `alerts`/`waiting`/`digest`/`summary` + lệnh `/bot-tele-send-notify` + `/bot-tele-receive`: 2 chỗ chỉnh cho cùng "thông báo cái gì".
- Lệnh cài: Telegram có 2 nút cài lệnh (`1458` và `1545`) cho 2 file lệnh.
- `shortcuts` và `savedPrompts` vừa là entry `workspace` vừa có part riêng (`PageWorkspace.vue`).
- Trang lẻ `editor`, `github`, `deepseek`, `access` có entry riêng nhưng nằm gộp trong page khác (`LEGACY_PAGES`): menu 10 trang nhưng index có 17 id page.

Tìm kiếm: **đã có** (`SettingsMenu.vue:111-166`, `searchSettings`), nhưng Telegram chỉ có 1 entry (`index.ts:83`, id `telegram`), nên gõ "pair", "token", "quiet" không nhảy tới đúng dòng Telegram. Chữ mô tả: nhiều hint dài hơn 1 dòng (intro 56 từ, limits 36 từ).

## 4. Đề xuất

### 4a. Telegram: luồng mới

Luồng đề xuất (6 việc, 2 lần sang Telegram):
1. Mở Telegram, BotFather, /newbot (nút "Mở BotFather" deep link `https://t.me/BotFather?start=newbot`; giữ 1 dòng hướng dẫn: "tạo bot, copy token").
2. Dán token vào 1 ô; tự kiểm khi dán (`getMe`, `discover.rs:15` đã có), tự lưu + tự `enabled=true`, hiện `@bot`. Không nút Lưu, không công tắc bật.
3. Hiện nút "Mở Telegram để ghép" + QR (điện thoại quét): link `https://t.me/<bot>?start=<mã 6 số>`. Bấm Start trong chat riêng với bot. Bot trả "Đã ghép". Đồng thời tự `receive=true` (đã mặc định).
4. Thêm bot vào group: nút "Thêm bot vào group" deep link `https://t.me/<bot>?startgroup=<mã>&admin=post_messages+manage_topics` (Telegram hỗ trợ `startgroup` + `admin` rights prompt, người dùng chọn group, cấp admin ngay trong 1 hộp thoại).
5. Bot, khi được thêm vào group (update `my_chat_member`) hoặc nhận `/start`, tự đăng ký group; Orrery quét tự động khi cửa sổ Settings mở (poll đang chạy lúc pairing, `want_updates` `settings.rs:~240`).
6. Gán project vào topic: mặc định "Tạo topic mới cho mọi project đang mở" 1 nút (nút "Tạo topic mới" đã có ở `TelegramLinkDialog`); chi tiết kéo thả để vào "Nâng cao".

So sánh: **cũ 8 bước, 6 lần chuyển app, 244 từ chữ, 3 tab, 2 công tắc**; **mới 5-6 bước, 4 lần chuyển (BotFather, bot chat, group), chữ ~60 từ, 1 màn dạng wizard, 0 công tắc**.

Khả thi deep link `?start=`:
- Pairing hiện dựa vào lệnh `@bot pair NNNNNN` trong group: `message.rs:207` (`h == "pair"` + 6 chữ số) tới `Command::Pair` rồi `commands.rs:31 on_pair` (kiểm `pair_code`, `pair_until` 5 phút, `PAIR_TRIES`, `PAIR_TRIES_TOTAL`, `settings.rs:192 Tg.pair`).
- Deep link `t.me/<bot>?start=<code>` gửi vào chat riêng tin `/start <code>`. `command_of` cho phép chat private (`message.rs:193-195`, chỉ chặn khi không mention và không phải private). Nhánh `start` hiện chỉ khớp `no_rest` (`message.rs:212`) nên `/start 123456` rơi xuống không khớp. Sửa **S**: thêm `h == Some("start")` + 6 chữ số trả `Command::Pair(rest)` (hoặc cho `pair` + `start` cùng nhánh). `on_pair` đã dùng `msg.from_id` nên đúng trong chat riêng.
- Poll đã chạy khi đang pairing (`Tg.pairing`, `want_updates`); chỉ cần kiểm `poll.rs:171-178` (bỏ qua chat private cho backlog, không ảnh hưởng ghép).
- Cần `state.bot` (username) để dựng link: đã có từ `getMe` sau khi lưu token.
- Rủi ro: mã 6 số qua link nằm trong URL (nhưng hết hạn 5 phút, chặn brute force bằng `PAIR_TRIES_TOTAL`); ghép trong chat riêng không xác nhận người ghép là người trong group (không sao, sau ghép chỉ owner id được nhận lệnh, `role_of`).
- `startgroup` + `admin=` hỗ trợ bởi Telegram Bot API deep link; cần chạy thử 1 lần với group có topic (chưa kiểm trong repo; ghi lại là giả định chưa chứng minh).
- QR: repo đã có QR cho Remote (đề xuất tái dùng component QR của `features/remote`); đặt QR cạnh nút "Mở Telegram".

Công sức: **M** (UI wizard + sửa Rust nhỏ `message.rs` + tự bật `enabled` ở `settings.rs:86` khi token đã `getMe` OK). Rủi ro: **thấp-vừa**; phải giữ lệnh `@bot pair` cũ cho cài đặt hiện có, và test `tests.rs:214`/`message.rs:266` cập nhật.

### 4b. Đề xuất Settings (3-5)

1. **Telegram thành trang riêng + wizard + Nâng cao gập.** Vấn đề: Telegram 1556 dòng, ~83 control, 4 tab nhúng trong trang Notify (~100 control tổng); 11/21 mục ít đổi. Hướng sửa: trang `telegram` riêng (đã có `page: 'telegram'` trong `index.ts:83`), màn đầu là wizard 3 thẻ, chỉ khi xong mới hiện tab Topic/Báo cáo; giấu 11 mục vào details "Nâng cao". Công sức **L** (tách file ≤400 dòng theo rule). Rủi ro: vỡ E2E `data-telegram-*` selector (giữ nguyên data-attr).
2. **Mục lục tìm kiếm tới từng dòng Telegram.** Vấn đề: search có (`SettingsMenu.vue:165`) nhưng Telegram chỉ 1 entry; 21 tuỳ chọn không tìm được. Hướng sửa: thêm entry con (`pair`, `token`, `quiet`, `digest`, `bigFiles`) với `data-setting-row`. Công sức **S**. Rủi ro: thấp (`rows.test.ts` cần cập nhật).
3. **Gộp trùng lặp Notify/Telegram/Remote.** Vấn đề: quiet hours 2 chỗ (`SettingsNotify.vue:198` vs `TelegramSettings.vue:1480`), awake 2 chỗ, "thông báo cái gì" 3 chỗ. Hướng sửa: một bảng "Kênh x Sự kiện" (Toast / Phone / Telegram) dùng chung quiet hours; Telegram chỉ giữ cấu hình riêng kênh. Công sức **M**. Rủi ro: vừa (đổi dữ liệu `ccm.*` và `quiet` hợp nhất cần bump version key).
4. **"Nâng cao" thu gọn mặc định cho trang dài.** Vấn đề: notify ~100, remote ~102 control. Hướng sửa: component `SettingAdvanced` (details) dùng chung; mỗi trang chỉ hiện 5-8 mục chính. Công sức **M**. Rủi ro: thấp; search phải tự mở details khi có hit (đã có `data-notify-more` pattern ở `SettingsMenu.vue:187-195`, tái dùng).
5. **Hint 1 dòng + "Tìm hiểu thêm".** Vấn đề: hint dài (intro 56 từ, limits 36 từ, scanHint 38 từ, notAdminHint 32 từ). Hướng sửa: hint tối đa ~12 từ, chữ dài chuyển vào `InfoHint` (đã có, dùng ở `SettingsNotify.vue:201`). Công sức **S**. Rủi ro: thấp (sửa i18n en + vi cùng lúc).

Ghi chú không chắc chắn: số control là ước lượng bằng đếm tag, không phải số phần tử hiển thị thực (nhiều dòng `v-if`); số từ vi đếm bằng `wc -w` trên chuỗi nguồn có placeholder `{'@'}`.
