# WIN-04.5 + WIN-04.14 nửa win: báo cáo

Ngày 2026-12-16. Chưa commit.

## Làm được
- 04.5 win: `ui/motion.rs` (`MotionState`, `install_from_prefs`, `set_pref`, `refresh_os`, `animation` / `animation_for` trả `None` khi `dur_ms == 0`, `spinner_plan`, `set_visible`), pref `Prefs.motion` (serde `ccm.next.motion`, sanitize bỏ giá trị lạ). `ui/kit/spinner.rs` (`Spinner`, `glyph`): Full quay icon `Refresh` 1200 ms, Reduced / Off chấm tĩnh + chữ; `Button::loading` dùng glyph; toast fade `Fast` (ease `Enter` / `Exit`); segmented fade nền segment đang chọn. `ui/backdrop.rs`: `layers_for`, `SkyCache` (rasterize 1 lần mỗi layer + scale), `plan` (lát `tile_grid`), `sky_layer` (`canvas` + `paint_image`), gắn ở `Root::render`. `window/visibility.rs` hide / reveal đặt `motion::set_visible` + `window.refresh()` nên spinner dừng khi cửa sổ ẩn (không có timer riêng).
- 04.14 win: `ui/shape.rs` (`Corner`, `radius`, `row_h`, `tab_h`, `pane_head_h`, `label`, `label_text`, `parse_shadow`, `card_shadow`). Kit đọc bo góc từ `Shape` (hầu hết file kit), mật độ `list_row` / `tab` / `pane_header`, nhãn `menu_section` (mono / uppercase), bóng `shadow(Raised)` = `card_shadow` khi có. Không có so sánh id theme trong kit / features (test quét).

## Lệch / lưu ý
- OS reduce: dùng `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)` thay `UISettings.AnimationsEnabled` (cùng giá trị, không phải thêm feature `UI_ViewManagement`). Đã type-check `cargo check --no-default-features --target x86_64-pc-windows-msvc` (xanh); chưa chạy trên Windows thật. Không phải windows: env `ORRERY_WIN_OS_REDUCE_MOTION=1` (fake).
- `apps/win/Cargo.toml`: `image` thành dependency thường (cần `image::Frame` dựng `RenderImage`, gpui không re-export); bỏ `dep:image` khỏi feature `qa-shot`. Lockfile không đổi.
- Spinner quay icon `Refresh` có sẵn, không vẽ cung 270 độ (`sweep_deg` chưa dùng).
- Segmented: chưa có thumb trượt (mỗi segment tự tô nền), nên chỉ fade nền; thumb trượt cần đo layout, tách WP sau.
- Panel `surface` đặc che sao; sao chỉ lộ ở chỗ canvas trống (spec: nền panel alpha 0 khi `starsPanels`, chưa làm).
- `label_tracking_milli_em` chưa áp (GPUI 0.3.16 không có letter-spacing).
- Theme next dùng `FRAME_SHAPE` (card 18, control 12, inner 8, window 24) lớn hơn const `Radius::*` cũ (12 / 8 / 6 / 18): bo góc kit của galaxy / orrery lớn hơn trước, cần chủ nhân duyệt ảnh. Theme cũ khớp const. `colorpicker`, `chart_small` còn const (paint closure không có `cx`).
- Chưa có hàng Settings đổi motion (chỉ `motion::set_pref`).
- Chưa đo CPU ẩn 1 phút (`budget.mjs --cpu-hidden 60`) và so ảnh sao với web: G3, cần Windows.

## Test
- `cargo test --locked -j 4` (apps/win): xanh toàn bộ, gồm test mới `ui::motion` (6), `ui::backdrop` (5), `ui::shape` (3), `tests/motion_wiring.rs` (4), `tests/theme_shape.rs` (7).
- `cargo clippy --locked -j 4 --all-targets -- -D warnings`: sạch (chỉ cảnh báo deprecated cũ của host-core).
- `node scripts/lint-ui-strings.mjs`: 0 lỗi. `node scripts/index-check.mjs`: ok 114 file.

## File
`apps/win/Cargo.toml`, `apps/win/src/ui/{motion,backdrop,shape,mod}.rs`, `apps/win/src/ui/kit/{spinner,mod,button,toast,segmented,surface,card,controls,form,dialog,status,list_row,tab,banner,toggle,textarea,tooltip,tip,timeline,keycapture,markdown,accordion,qr,select,imagecompare,command,chart}.rs`, `apps/win/src/vm/prefs.rs`, `apps/win/src/window/{visibility,main_win}.rs`, `apps/win/src/app/{root,os_hub,host_pump}.rs`, `apps/win/tests/{theme_shape,motion_wiring}.rs`, `.code_index/{motion,win-kit,_meta}.md`.
