# WIN-10.6 (UI updater) + WP-04.16 (nửa win): báo cáo

Ngày 2026-12-16. Chưa commit. Không đụng `apps/core`, `apps/mac`, `Packager.toml`, `nsis/`.

## Làm được

### A. WP-10.6 UI win
- `features/settings/update_model.rs` (thuần): `UpdateSnapshot::from_value` parse `ccm:update-state`; `percent()` / `fraction()` là `None` khi `total` = 0; `page_only` (không `canDownload`, không asset, hoặc lỗi `no-asset` / `no-digest` / `no-key` / `min-os` / `channel` / `asset-name`); `error_key` -> `upd.error.<mã>` (mã lạ về `upd.error.unknown`, gồm 9 mã mới `signature`, `digest`, `no-digest`, `asset-name`, `no-key`, `min-os`, `channel`, `feed`, `not-newer`); `checked_label` (jiff, giờ máy); `can_install` = `ready` và không `page_only`.
- `features/settings/update_view.rs`: khối cập nhật ở Settings > Giới thiệu (thay `update_card` cũ trong `page_more.rs`): bản đang dùng + lần kiểm cuối, nút Kiểm tra, banner lỗi, hàng release (Tải và cài, Bỏ qua, Mở trang phát hành, Huỷ tải, Hiện file, Khởi động lại để cập nhật), tiến độ (size 0 thì Spinner "chưa biết dung lượng", không hiện %), ghi chú release, switch tự kiểm, gợi ý bản dev.
- Cài là 2 bước: `request_install` (chỉ khi `ready` và không `page_only`) mở `Dialog` `update-quit`; `confirm_install` mới gọi `ccm:update-install`. Esc ở cửa sổ Settings đóng dialog trước, không đóng cả cửa sổ. UI chỉ gọi kênh `ccm:update-*`; `/S --updated --force-run` do host (`launch`) làm như cũ.
- Tiến độ: nghe `ccm:update-event` qua `EventBus` (win đã forward sẵn trong `FORWARDED`), không poll.
- 1 lệnh một lúc: `update_call` bỏ qua khi đang chờ; nút khác bị `disabled`, chỉ nút vừa bấm hiện phản hồi.
- i18n: 43 khoá `upd.*` en + vi trong `apps/win/i18n/r10/{en,vi}.json`, chữ bám bản mac (bỏ Keychain, `min-os` nói Windows, thêm `upd.quit.cancel`).
- E2E mark: `kit.button.update-*` (tự có từ `Button`), `kit.dialog.update-quit`, `kit.progress.update` (role `progressbar`, value = % hoặc `unknown`), `kit.banner.update` (role `alert`, value = mã lỗi), `kit.switch.update-auto`, `kit.spinner-row.*`.

### B. WP-04.16 nửa win
- `ui/kit/feedback.rs`: `Feedback` (từ `core_vm::feedback::{phase, shown}`: `blocks_input` từ 100 ms, `spinner` từ 1200 ms, `step_label` từ 3201 ms, `holds_width`), `Wait` (bọc `Pending` + đồng hồ `now_ms`), `delayed` (timer duy nhất, feature không tự đặt), `follow` (vẽ lại đúng mốc `next_change_ms`).
- `Button::feedback`: khoá click từ 100 ms, spinner từ 1200 ms (nút không icon thì spinner thay chữ), bề rộng giữ nguyên bằng `button::idle_width` (padding + border + icon + chữ đo `text_width`).
- `Dialog::feedback(fb, step)`: busy (chặn Esc / scrim), spinner ở chân dialog, nhãn bước từ 3201 ms. `VirtualList::feedback(fb)`: bỏ click / phím, mờ, spinner góc phải.
- `search.rs` flash 1.4 s chuyển sang `kit::delayed` (không còn `.timer(` trong feature).
- `scripts/lint-feedback.allow`: thêm `apps/win/src/features/rail/peek.rs own-timer`. Lý do: 2 timer là hover delay + grace của Peek (`PEEK_DELAY`, `PEEK_GRACE`), chờ ý định người dùng chứ không phải chờ việc xong nên không có phase 100 ms / 1 s / 3 s để áp.

## Lệch / lưu ý
- Allow file trước đó chỉ có dòng tiêu đề (không có mục nào), nên 4 vi phạm còn lại của lint là phía mac (`RailModel+Peek.swift` x2, `SettingsModel.swift:116`, `UpdateModel.swift:108`), việc của bản mac, con không sửa.
- `VirtualList::feedback` và `Dialog::feedback` đã có test model / state nhưng chưa có feature win nào dùng cho List (chưa có list nào chờ tải qua `Wait`); Button + Dialog được dùng thật ở khối cập nhật. Các feature cũ dùng `kit::button` hàm tự do (không phải `kit::Button`) chưa chuyển sang `Wait`.
- Chưa chạy thật: cài NSIS `/S --updated --force-run`, cập nhật N lên N+1 (cổng G3 của chủ nhân). Không chụp screenshot; test render chỉ kiểm không panic qua `add_window_view`.
- Khoá `set.about.check`, `set.about.current`, `set.about.latest`, `set.about.upToDate`, `set.about.notChecked`, `set.about.phase` không còn dùng (giữ lại, chưa xoá).

## Test (apps/win)
- `cargo test --locked -j 4`: xanh toàn bộ (630 unit gồm `ui::kit::feedback` 5, `update_model` 10, thêm test `Button` feedback / `idle_width`; `tests/update_ui.rs` mới 6 test: tải state, event thay state và bỏ event lạ, cài phải qua confirm và phải `ready`, `page_only` không mở confirm, lệnh thứ 2 khi đang chờ bị bỏ, render mọi phase + dialog; `tests/arch.rs` giữ file <= 400 dòng).
- `cargo test --locked -j 4 --features e2e`: xanh (655 unit).
- `cargo clippy --locked -j 4 --all-targets -- -D warnings` (cả `--features e2e`): sạch.
- `node scripts/lint-feedback.mjs`: win 0 vi phạm ngoài allow (còn 4 của mac). `node scripts/lint-ui-strings.mjs`: 0 lỗi. `node scripts/index-check.mjs`: xanh.

## File
Mới: `apps/win/src/features/settings/{update_model,update_view}.rs`, `apps/win/src/ui/kit/feedback.rs`, `apps/win/tests/update_ui.rs`.
Sửa: `apps/win/src/features/settings/{mod,page_more,pages,search,view}.rs`, `apps/win/src/ui/kit/{button,dialog,list,mod}.rs`, `apps/win/i18n/r10/{en,vi}.json`, `scripts/lint-feedback.allow`, `.code_index/{win-tools,native-win,core-vm-feedback,lookup-native,_meta}.md`.
