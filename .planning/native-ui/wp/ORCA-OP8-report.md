# ORCA-OP8: report

Trạng thái: DONE phần restyle trong vùng; Settings CHƯA thành trang trong cửa sổ chính (cần `app/`).

## Đổi gì (`apps/win/`)
- `features/settings/look.rs` (mới): cột max 720 (lề >= 32), tiêu đề trang 24/600, nhóm 15/600 cách 40, thẻ bo 14 viền 1 đệm ngang 20, hàng min 44 py 9 vạch 1 giữa hàng. `card_of`, `group`, `field` đi qua đây; mọi trang dùng chung. Thẻ tự dựng (accounts, remote devices, prompts, about) cùng số đo.
- `frame.rs`: thanh breadcrumb h48 px16 chữ 13 (Cài đặt / trang) gộp công tắc thông báo (id `settings-notifications` giữ nguyên). `pages.rs`: nav mục min 32, bo 8, px12 py4, 13/20, icon 16, chọn đậm. `view.rs`: thân cuộn, cột giữa.
- `palette/render.rs`: khung 660 (co về 90% cửa sổ), bo 14, ô gõ h48, hàng 44, list max 600, chân py10 chữ 10 viền trên.
- `launch/switcher_view.rs`: cùng khung 660, hàng min 44, list max 600. `launch/view.rs`: shell dialog rộng `W_XL/0.96` và max_h 92% cửa sổ: trước đó hộp mở phiên ra 653 thay vì 680 (max_w 96% của cha co theo nội dung) và không bị chặn chiều cao.
- `app/settings_win.rs`: version = `boot::single::version()` (trước `CARGO_PKG_VERSION` ra 0.1.0, thật 5.0.0-preview.1).
- Quyết định C5 vs DECISIONS 18/12 (Settings là trang): làm theo DECISIONS về số đo; việc thành trang cần sửa `app/root*` (vùng OP3) nên để lại. Cài đặt đã lưu không đổi: test render 11 trang so `Prefs` trước/sau.

## Test
- Đỏ trước: `settings_orca8` 6, `palette_orca8` 2, `launch_orca8` 2: 10 đỏ (selector chưa có, version 0.1.0 vs 5.0.0-preview.1, dialog 653 vs 680).
- Xanh sau: 12 bộ 63 đạt (`settings_orca8` 6, `palette_orca8` 2, `launch_orca8` 2, `settings_frame/prefs/access9*`, `palette_win`, `launch_lch7/p510/p510b`, `update_ui`). `--lib` 1112 đạt.
- `--test arch`: phần của con xanh (i18n khoá `palette.row` / `settings.crumb` là tên selector, đã đổi `pal-*`, `swi-*`, `set-*`; `px` trong switcher đã bỏ). Còn 1 đỏ `features_use_kit_and_tokens_only` do `features/files/look.rs` (OP7).

## Còn lệch Orca
- Settings vẫn cửa sổ riêng 940x660 (không trượt 180ms, không nút quay lại).
- Hàng dùng `kit::setting_row` (OP2): nhãn 13 / mô tả 11 thay 14 / 12; thẻ chưa shadow-xs; select h28 chưa áp.
- Palette: dòng tiêu đề nhóm cao bằng hàng (44) vì `uniform_list`; chip phạm vi vẫn là segmented kit, chưa 24/11/bo 6; icon ô gõ chưa 20; vị trí cách trên 20% do `app/` đặt.
- Dialog kit: `dialog_sized` có `max_w(96%)` / `max_h(92%)` theo cha co nội dung, `layouts_view`, `restore_view`, `agent_choice` còn hẹp hơn danh định (cần sửa ở kit OP2).
- Switcher: danh sách `overflow_hidden`, hàng chọn xa quá ~13 có thể khuất (có từ trước).

## CHƯA KIỂM
- Ảnh chụp `.jin/shots-op8/`: CHƯA CHỤP. Không bấm thật. Không chạy clippy / full suite.

## Cần thêm (ngoài vùng)
- OP3: Settings thành trang trong `app/root*`; palette đặt top 20%.
- OP2: sửa `dialog_sized` percent; `setting_row` cỡ chữ Orca.
- `ui/tokens.rs`: bỏ `Size::PALETTE_W/ROW/LIST`, `SETTINGS_W/H` khi hết người dùng.

## Commit message
feat(win): Orca-sized settings column, 44px rows, 660 palette and switcher, fix launch dialog width and version
