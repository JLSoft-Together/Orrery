# WIN-ACCESS9 report

Trạng thái: DONE (9/9 tiêu chí), trừ mục "CHƯA" bên dưới.

## Đã đổi
- `apps/win/src/vm/file_access.rs` (mới): kênh `ccm:full-access` / `ccm:forget-grants`, `Switch {Loading, On, Off, Locked}`, `load_of` chỉ nhận trả lời bool, `forgotten`, `FORGOTTEN_MS = 4000`. 3 unit test.
- `apps/win/src/vm/mod.rs`: `pub mod file_access`.
- `features/settings/access.rs` (mới): `set_full_access`, `forget_grants`, `access_section` (công tắc + nút quên). Gọi kênh qua `channels::request` (`background_spawn`). Công tắc chỉ đổi sau khi core trả lời, lỗi / chưa kết nối thì khoá và nói rõ lý do, không hiện giá trị đoán. Không lưu bản sao trong prefs.
- `features/settings/{mod,data,view,page_more,pages}.rs`: đăng ký module, đọc `ccm:full-access` khi mở trang Dữ liệu, thêm field `access_busy / access_focus / grants_busy / grants_done`, thay dòng ghi chú `set.data.accessNote` bằng section thật (theo `env.grants`).
- i18n: thêm `settings.fullAccess*`, `settings.forgetGrants*`, `set.access.locked`, `set.access.forget` vào `i18n/p11/{en,vi}.json`; xoá `set.data.accessNote` (không còn dùng) ở `p10`.
- Test: `tests/settings_access9.rs` (5 test, FakeChannels + `simulate_click` thật + phím), `tests/settings_access9_core.rs` (1 test, core thật).
- Cảnh `win-settings-access`: `tests/scene_support/tools.rs`, `apps/e2e-native/scenarios/shots/scenes.json`, và 2 reply mẫu trong `vm/fixture_channels.rs` (`ccm:full-access` false, `ccm:forget-grants` true).

## Tiêu chí
1. Mở trang thấy đúng giá trị core: test core thật (đọc Off, sau bật thấy On). ĐẠT
2. Tắt có hiệu lực ngay: sau tắt, `ccm:read-file` file ngoài thư mục cấp trả `denied`; trước đó (đang bật) trả `text`. ĐẠT
3. Bật lại hiện hộp xác nhận, Huỷ thì vẫn tắt: `asked` tăng 1, công tắc vẫn Off, file vẫn denied. Tắt không hỏi (asked giữ nguyên). ĐẠT
4. Giữ khi mở lại: file `preview-full-access.json` trong data dir đúng `{"full":true}` rồi `false` (core tự nạp lại từ file này khi boot). Không khởi động lại core hai lần trong test. ĐẠT (gián tiếp)
5. Quên thư mục: file trong thư mục đã cấp từ `text` thành `denied`; nút hiện "Đã quên..." 4 giây (3900ms vẫn hiện, 4100ms hết). ĐẠT
6. Chuột thật (`simulate_click` theo `debug_bounds`) và bàn phím (Enter, Space khi công tắc có focus; click cũng đặt focus). ĐẠT
7. Tìm trong Cài đặt: hit đầu `forgetGrants` / `fullAccess`, Enter nhảy sang trang Dữ liệu và nháy; cả en và vi không dấu. ĐẠT
8. en + vi có dấu, không em dash, không chấm giữa. ĐẠT
9. Ảnh tối + sáng, en + vi đã tự xem. ĐẠT

## Test thật
- `settings_access9`: 5 pass. `settings_access9_core`: 1 pass (core thật, 3.98s). `--lib settings`: 27 pass. `--lib file_access`: 3 pass. `--test arch`: 5 pass.
- Thử bỏ dòng nối `this.set_full_access(!on, cx)` trong click handler: 2 test đỏ (`a_real_click...` và `the_keyboard...`), đã trả lại, xanh lại.
- clippy `-D warnings --lib --test settings_access9 --test settings_access9_core`: sạch. `--all-targets` toàn bộ dừng ở lỗi của agent khác (`tests/gitlog_refs/wiring.rs:47`, `ok().expect()`), không phải file của gói.

## Ảnh
`.jin/shots-access9/win-settings-access--{orrery-light,orrery-dark}--{en,vi}--1280.png` (không ghi vào baseline).

## CHƯA
- Không có test "công tắc chưa đổi trong lúc core chưa trả lời" ở mức UI: `simulate_click` chạy xong hết task, không bắt được trạng thái giữa chừng. Phần này đảm bảo bằng code (`access_busy`, chỉ ghi `data` trong callback) và test core thật.
- Không khởi động lại core để chứng minh bước 4 trọn vẹn.

## Ngoài phạm vi
- Sửa `vm/fixture_channels.rs` (2 dòng mẫu) cho cảnh chụp.
- SET-054a (rule editor sensitive) chưa làm.
- Lỗi clippy ở `tests/gitlog_refs/wiring.rs:47` thuộc agent gitlog.
- Gate `npm run qa` bỏ qua theo brief.

## Commit đề xuất
feat(win): real full-access switch and forget-grants button on the Data settings page

## Index đề xuất
`.code_index/win-settings.md`: thêm `features/settings/access.rs` + `vm/file_access.rs` (kênh `ccm:full-access` / `ccm:forget-grants`, core là nguồn duy nhất, khoá khi lỗi).
