# motion: Motion + sao + Spinner, phần chung (WP-04.5)

## Đường vào
`apps/core/crates/core-vm/src/motion.rs`, `sky.rs`. Thuần: không IO, không đồng hồ; `elapsed` do host tiêm.

## motion.rs
| Symbol | Vai trò |
|---|---|
| `Mode {Full, Reduced, Off}`, `Mode::parse` | giá trị pref `ccm.next.motion` |
| `effective(stored, os_reduced)`, `MotionPrefs::effective()` | pref hợp lệ thắng; chưa đặt hoặc sai: OS reduce thì `Reduced`, không thì `Full` (port `effectiveMotion`) |
| `Token`, `token_ms(mode, token)`, `MotionPrefs::dur / dur_ms` | bảng 3.1 SPEC-04; Full = `themes.json` `frame.motion`, Reduced / Off = `tokens.css` |
| `shift()`, `scale()`, `stagger_ms(i)` (max 450), `list_enter_ms / list_exit_ms` | 8 px / 0,98 / 28 ms chỉ ở Full |
| `animates()` / `moves()` | Off: không animate; Reduced: fade ngắn, không dịch chuyển |
| `Ease`, `cubic_bezier(x1,y1,x2,y2) -> impl Fn(f32)->f32` | Newton 8 vòng, dự phòng bisection |
| `spinner_frame(prefs, elapsed_ms)` | Full: quay tuyến tính 1200 ms, cung 270 độ; Reduced / Off: `Static` (chấm tĩnh + chữ) |
| `bell_angle_deg`, `check_pop` | thay lottie bell (3 nhịp ±12 độ trong 450 ms, 1 lần) và check-pop (0,6 đến 1, `base`, ease `enter`) |

## sky.rs
Dữ liệu 3 lớp galaxy (tile 280x260 7 chấm, 120x110 5 chấm, twinkle 380x340 7 sao vẽ tĩnh độ mờ `TWINKLE_OPACITY` 0,6): `GALAXY_LAYERS`, `layers(stars_on, dark)`, `tile_grid`, `quad_count`, `rasterize(layer, scale) -> Tile` (RGBA8 straight alpha, wrap mép tile). Halo của sao twinkle thứ 2 dùng màu lõi (CSS halo lệch nhẹ 190 210 255).

## Test chống lệch
`token_table_matches_themes_json`, `ease_table_matches_themes_json`, `reduced_and_off_match_tokens_css`, `data_matches_palettes_css` (parse `palettes.css` block galaxy dark), `tile_sizes_match_palettes_css`.

## Nối nửa win / mac
Win `ui/{motion,backdrop}.rs`: `MotionPrefs` giữ trong prefs host, bỏ `with_animation` khi `dur_ms == 0`, backdrop `layers` + `rasterize(l, scale_factor)` cache + `tile_grid` quad `paint_image`. Mac `Motion/Backdrop.swift`: UniFFI lộ `MotionPrefs` / tile bytes (chưa có ffi), hoặc port bảng token. Spec `SPEC-04-design-system.md` mục 3.

## Nửa mac (MAC-FFI-WIRE-04.5mac)
- `OrreryBridge/MotionBridge.swift`: bọc FFI `motion*` / `sky*` (`MotionMode`, `MotionToken`, `MotionEase`, `SpinnerFrame`, `SkyTile`...), OrreryUI không import FFI.
- `OrreryUI/Theme/ThemeStore`: `motionPref` (pref `ccm.next.motion`, app thắng), `osReducedMotion` (`NSWorkspace.accessibilityDisplayShouldReduceMotion`, `AppController` cập nhật qua `accessibilityDisplayOptionsDidChangeNotification`), `motion` = `motionEffective`, `starsOn`.
- `OrreryUI/Motion.swift`: `Motion.animation(mode, token, ease:)` (nil khi 0 ms, tức Off), `.motionAnimation(...)`, `trackWindowVisible` (occlusion, timeline tạm dừng khi cửa sổ ẩn), `BellShake` (3 nhịp 450 ms), `CheckPopMark` (0,6 đến 1). `Kit/Spinner.swift`: `Spinner` quay chỉ khi Full, Reduced / Off là chấm tĩnh + chữ. Shimmer / `StatusIcon` / `SettingsFlash` đọc `theme.motion` thay vì `accessibilityReduceMotion`.
- `OrreryUI/Backdrop.swift`: `SkyTileCache` (rasterize 1 lần mỗi layer + scale, `CGImage` RGBA straight), `SkyPlan.quads` (lát từ `skyTileGrid`), `SkyBackdrop` (Canvas tĩnh, không timer; gắn ở `RootView` trước `kitSurface(.canvas)`, chỉ vẽ khi `starsOn`).

## Nửa win (WIN-04.5-04.14)
- `apps/win/src/ui/motion.rs`: `MotionState` (Global, `MotionPrefs`), `install_from_prefs` (gọi ở `install_globals`), `prefs(cx)`, `mode(cx)`, `set_pref(Option<Mode>)` (ghi `Prefs.motion`, serde `ccm.next.motion`, sanitize bỏ giá trị lạ), `refresh_os` (đọc lại OS khi `ShowMain`), `duration` / `animation(token, ease, cx)` / `animation_for(prefs, ..)` trả `None` khi `dur_ms == 0`, `spinner_plan(prefs, visible)`, `set_visible` (gọi trong `window/visibility.rs` hide / reveal, spinner thành tĩnh khi cửa sổ ẩn).
- OS reduce: windows đọc `SPI_GETCLIENTAREAANIMATION` (cùng nguồn với `UISettings.AnimationsEnabled`, không thêm feature crate `windows`); không phải windows đọc env `ORRERY_WIN_OS_REDUCE_MOTION=1` (fake cho test).
- `ui/kit/spinner.rs`: `Spinner::new(name, label)` + `glyph(name, color, cx)` (Full: icon `Refresh` quay `with_animation` 1200 ms lặp; Reduced / Off: chấm tĩnh). `Button::loading` dùng `glyph`. Toast: fade Entering / Exiting bằng token `Fast` + ease `Enter` / `Exit`. Segmented: segment đang chọn fade nền `Fast` + `Standard` (không có thumb trượt thật, vì mỗi segment tự tô nền).
- `ui/backdrop.rs`: `layers_for(theme)` (`stars_on` = theme có `stars` + dark), `SkyCache` (Global, `rasterize` 1 lần mỗi layer + scale, BGRA `RenderImage`), `plan(layers, w, h, scale)` lát từ `tile_grid`, `sky_layer(layers)` = `canvas` absolute `paint_image`, gắn đầu `Root::render`. Không timer, không blur.
- Cargo: `image` thành dependency thường (cần `Frame` để dựng `RenderImage`; trước chỉ có khi `qa-shot`).
- Chưa làm: hàng Settings đổi motion (chỉ có `set_pref`); đo CPU ẩn 1 phút; so ảnh sao với web (G3). Panel đặc (`surface`) che sao, sao chỉ lộ ở chỗ canvas trống.
