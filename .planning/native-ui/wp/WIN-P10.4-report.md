# WIN-P10.4: trang Settings general, workspace, notify, reminders, about (nửa Win)

## Làm được
- `vm/pref_defs.rs` (mới): bảng `DEFS` 49 pref, khoá `ccm.*` đúng như web (kiểu `Flag` / `Choice` / `Count` / `Time`, default như web). Lưu trong `Prefs.ccm` (chuỗi "1" / "0", giá trị chọn). `Prefs::{flag,set_flag,choice,set_choice,count,set_count,time,set_time}`. 4 mục dùng field có sẵn: secretGuard, clash, notifyEnable, contextWarn. `sanitize_bag` bỏ khoá lạ / giá trị ngoài danh sách khi load.
- `features/settings/pages/rows.rs`: `flag_row`, `choice_row`, `count_row`, `time_row`, `labeled_hint`. Mọi control có id `settings.field.<khoá pref>` (segment: `.<giá trị>`, nút tăng giảm giờ: `.down` / `.up`). Nhãn + hint lấy từ `core_vm::settings::entries(false)` (cùng key i18n với web / mac), mục thiếu entry có bảng `EXTRA`. Hàng nhảy từ search nháy đúng id entry (`flash_row`).
- General (SET-020..022, 024): language, keyHints, tips, restore (ask / auto / off), login item, awake. `office` và `uiGeneration` không có.
- Workspace (SET-040, 041): nhóm Click menu (clickMenu, menuToast), nhóm Panes (dim, compactAuto, agentShim, foldMerged, devPreviewAutoOpen, freqCommands, dust, secretGuard, fileIcons), nhóm Editor (autoSave + delay, minimap, shell, shellDone + seconds), nút "Mở" sang trang Shortcuts, card Prompts có sẵn (savedPrompts), queueAuto giữ nguyên.
- Notify (SET-042..045): switch OS toast, nút thử toast (`ccm:notify-test`), banner `appOff` (mark role `alert`) khi toast bật mà thông báo app tắt, notifyEnable, bảng sự kiện 10 dòng (cột OS + cột trong app, `KINDS` khớp `NOTIFY_ROWS`, mark role `table`), clash, sound, quiet (bật + giờ từ / đến bước 30 phút), idle. Telegram + điện thoại giữ nguyên.
- Reminders (SET-046): break (hint 45 phút), stuck, contextWarn, costWarn, budget; nằm cuối trang Notify (alias `reminders` vẫn về Notify).
- About (SET-055): phiên bản, build, update card (nút kiểm bản mới) có sẵn; thêm `bugReportNudge`. Code về `pages/about.rs`.
- i18n: 118 key web copy nguyên văn (en + vi) vào `i18n/p10`, thêm `set.workspace.editor`, `set.field.open`.

## File
- Mới: `apps/win/src/vm/pref_defs.rs`, `apps/win/src/features/settings/pages/{rows,general,workspace,notify,reminders,about}.rs`, `apps/win/tests/settings_prefs.rs`, `.code_index/win-settings.md`
- Sửa: `vm/{mod,prefs}.rs`, `features/settings/{pages,view,page_general,page_workspace,page_notify}.rs`, `i18n/p10/{en,vi}.json`, `.code_index/{win-tools,README,_meta}.md`

## Test
- `cargo test --locked -j 3` trong `apps/win`: xanh (678 lib + toàn bộ tests/). Mới: `pref_defs` 5 test (id / khoá duy nhất, mọi def round trip qua file prefs, giá trị sai rơi về default, 4 mục field có sẵn, giờ vòng 24h), `rows` 3 test (mọi def có nhãn, mọi def được 1 trang render, id), `notify` 2 test (`KINDS` khớp `NOTIFY_ROWS`), `tests/settings_prefs.rs` 2 test GPUI (`settings_prefs_roundtrip`: lật mọi pref, render 4 trang, chờ lưu, đọc lại file khớp; trang render với mọi hàng phụ thuộc đang mở).
- `cargo clippy --locked -j 3 --all-targets -- -D warnings`: sạch (chỉ cảnh báo deprecated có sẵn ở host-core).
- `node scripts/lint-test-ids.mjs`: 0 lỗi. `node scripts/lint-feedback.mjs`: 0 vi phạm. `node scripts/index-check.mjs`: ok.

## Lệch / treo
- Chưa có hạ tầng click theo id trong test GPUI: "bật từng control" được kiểm qua setter + render + file prefs, không mô phỏng chuột.
- Chưa có consumer: phần lớn pref mới (minimap, dim, autoSave, shell, quiet, idle, stuck, break, budget...) mới chỉ lưu + đọc lại; engine win chưa đọc chúng (ngoài secretGuard, clash, notifyEnable, contextWarn đã có).
- Toast OS theo loại, quiet hours, idle, stuckMin: web gửi qua `connection.updateNotify` (host). Win chưa có kênh tương ứng nên lưu cục bộ; cần nối khi có kênh. `ccm:notify-test` là tên kênh tạm, fixture chưa có; host thật chưa kiểm.
- Khoá tips: web lưu JSON `ccm.tips` (kèm bộ đếm), win dùng cờ `ccm.tips.enabled`.
- SET-023 accordion `advancedOpen`: bỏ `office` / `uiGeneration` thì không còn gì trong accordion, không dựng.
- SET-024 badge KeepAwake ở header: chưa làm.
- SET-021 login item vẫn qua kênh `ccm:login-item` (host), SET-022 `launch` chỉ mac nên win ẩn.
- Hàng help của About (whatsNew, tour, wsTour, diag, licenses): chưa dựng, overlay tương ứng chưa có trên win.
- Banner SET-045: suy từ pref (toast bật, notify tắt); health thật từ host (`globalOff`) chưa có.
- Index tìm win vẫn là 30 mục `vm/settings_reg.rs`, chưa đổi sang `core_vm::settings::entries`.
- Chưa có ảnh native duyệt (C32).
- `savedPrompts` giữ card Prompts ngay trên trang Workspace (không có trang Prompts riêng trên win).

## SET status
| ID | Trạng thái |
|---|---|
| SET-020 | Có sẵn + id: language đổi ngay (segment) |
| SET-021 | Có sẵn (kênh login-item), gating theo env |
| SET-022 | Xong trừ `launch` (mac only) |
| SET-023 | Không dựng (accordion rỗng) |
| SET-024 | Awake có sẵn; badge header chưa làm |
| SET-025 | Xong: không có `office` / `uiGeneration` (không có trong `DEFS`) |
| SET-040 | Xong |
| SET-041 | Xong (fileIcons, dust, secretGuard, link Shortcuts, card Prompts) |
| SET-042 | Xong phần UI + pref; áp dụng ngoài OS chờ kênh host |
| SET-043 | Nút + kênh tạm `ccm:notify-test` |
| SET-044 | Xong phần UI + pref (sound, quiet, idle, clash, context, budget, break, stuck) |
| SET-045 | Một phần (banner suy từ pref) |
| SET-046 | Xong phần UI + pref |
| SET-055 | Có sẵn + `bugReportNudge`; hàng help chưa dựng |
