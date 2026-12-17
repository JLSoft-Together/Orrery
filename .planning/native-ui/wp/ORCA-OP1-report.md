# ORCA-OP1: report

Trạng thái: DONE phần code. CHƯA NHÌN ảnh, CHƯA BUILD MAC. `--test arch` còn 1 test đỏ vì file của agent khác (mục Test).

## Đã đổi
| Việc | File |
|---|---|
| Theme `neutral-light` / `neutral-dark` (kind `native`, UI Vue không đọc) | nguồn `ui-base/src/theme/native-themes.json`, `scripts/gen-theme-native.mjs`, `theme/{generated,resolve,mod}.rs` |
| 59 khoá màu phụ, 8 loại bóng nhiều lớp, 3 góc bo riêng. Theme cũ suy ra từ token đang có | `theme/extra.rs`, `theme/elevation.rs` (`LayerSpec`) |
| Con trỏ terminal theo Orca; contrast ANSI kiểm màu sau `minimum_contrast` (4.5) | `term_palette/mod.rs`, `theme/contrast.rs` (`contrast_report_rendered`) |
| Mặc định native = neutral khi chưa lưu theme | `apps/win/src/ui/theme.rs` |
| `layer_shadow`, `Corner::{Menu,Palette,Toast}`, màu scrollbar và link | `ui/{chrome,shape,theme_component}.rs` |
| Font UI Geist, dự phòng Segoe UI, Segoe UI Symbol, Segoe UI Emoji | `ui/{fonts,fonts_data}.rs`, `scripts/gen-fonts-native.mjs` (`--only=`), `assets/fonts/` |
| Số đo SPEC-12b, bậc chữ 10 / 11 / 12.5 / 18 / 20 / 24. Chưa đổi chỗ dùng | `ui/tokens.rs`, `ui/tokens/{shell,parts}.rs` |
| Ghi công | `THIRD_PARTY_NOTICES` |

## Font
Release chính thức `vercel/geist-font` v1.8.2 (font 1.802, trùng bản Orca dùng), TTF giữ nguyên, không subset.

| File | SHA-256 |
|---|---|
| `geist-font-v1.8.2.zip` | 43ffb66912b1c49e40c371d96e86b3b3dab42db83eb2d0c8a17321210394c4c7 |
| `geist.ttf` | 98c7f53f48cb74b8b89e012e3902f0c11d12ae361c67db8da35d5969cfaa610d |
| `geist-mono.ttf` | 4d2bad39b04d4e994500de6d2a70d2a74beb61de24cd127394294258f55e8c7f |

Giấy phép: `assets/fonts/geist-OFL.txt`. `geist-mono.ttf` thay bản 1.701 từ google/fonts, nên người đã chọn Geist Mono (cả mac) cũng đổi bản. Geist nằm ở mục `app` của manifest, không vào danh sách chọn font, vì danh sách đó phải khớp web.

## Test
| Lượt | Kết quả |
|---|---|
| `ui-base` | 80 đạt, 0 đỏ |
| `ffi-swift --lib theme` | 7 đạt |
| `core-vm fonts` | 8 đạt |
| `apps/win --lib` (lọc tên) | 604 đạt, 472 bị lọc, không chạy |
| `apps/win` 17 file test | 96 đạt, 1 đỏ |
| clippy `ui-base`, `ffi-swift`, `apps/win` `-D warnings` | sạch |
| `gen-theme-native --check`, `gen-fonts-native --check` | đạt |
| `native-arch-check` | 1 vi phạm: `generated.rs` dài quá 400 dòng, file sinh, đã vượt từ trước |

- Đỏ: `arch::every_ui_key_in_source_exists_in_both_locales`, thiếu khoá `changes.noStaged.title` ở `features/changes/render_diff.rs` (agent khác đang sửa). Chạy lại vẫn đỏ, cần chạy lại khi bên đó xong.
- `i18n_keys_match_web_snapshot` đỏ ở các lượt đầu, lượt cuối đã xanh; gói này không sửa i18n của `ui-base`.
- `e2e_bridge`, `files_view8_click` báo 0 test (không bật feature), coi như CHƯA CHẠY. Không chạy cả bộ `apps/win`: test khác dùng theme mặc định có thể bị ảnh hưởng.
- 28 biến thể cũ: `theme_frozen.rs` so dấu vân tay mọi token, chrome, shape, bảng terminal với bản dựng từ HEAD.
- Test prefs lặp lại biểu thức chọn theme của `main_win.rs`; `first_start_installs_neutral_and_names_it` gọi `install_globals` thật.

### Test cũ bị sửa
| Test | Đổi | Vì sao |
|---|---|---|
| `theme_generated` | 24 thành 26 (2 chỗ), 22 thành 23, 28 thành 30 | thêm 1 theme, 2 biến thể |
| `theme_generated` shape | tách nhóm `Native`, kiểm shape khớp JSON | neutral có shape riêng |
| `pane_chrome_follows_shape...` | neutral kiểm đúng (24, 26), theme khác vẫn `head_h >= tab_h` | SPEC-12 mục 3: header Orca thấp hơn tab. Đây là ngoại lệ, main xem lại |
| `theme_resolve` | 22 thành 23, 24 thành 26; theme native kiểm contrast màu đã chỉnh | quyết định 6 ngày 18/12 |
| `term_palette` | 26*2 thành 27*2 | thêm 1 theme |
| `ui/theme.rs`, `ffi-swift/theme.rs` | 28 thành 30 | thêm 2 biến thể |
| `ui/fonts.rs` | mặc định là Geist | đổi font |
| mac `ThemeStoreTests`, `ThemeSnapshotTests` | 28 thành 30 | chưa chạy; mac cần ảnh baseline cho 2 theme mới |

## Lệch Orca có chủ ý
- Theo SPEC-12a 1.3: `error`, `diff-add`, `diff-del`, `focus`.
- `diff-add-soft` light 7% thay 13% để chữ đạt 4.5; `diff-add-bg` giữ đúng 13%.
- `syn-*`: màu theme `orrery`, chỉnh độ sáng để đạt 4.5 trên nền terminal mới.
- Viền trong của popover và dialog là vạch sáng 1px ở mép trên (`inset 0 1px 0`), theo mã nguồn Orca, không phải viền cả khung như SPEC-12a 1.5 ghi.

## Ngoài phạm vi đã chạm
- `ffi-swift/src/theme.rs`: thêm nhánh `Kind::Native` (bắt buộc để compile) và số đếm.
- `apps/win/i18n/{,p10/}{en,vi}.json`: tên và mô tả 2 theme. 2 file test mac: số đếm.
- Codegen Swift không đổi nội dung. CHƯA BUILD MAC.

## Rủi ro
- Hàng 28, tab 26, header pane 24 đã có hiệu lực ngay, trong khi nút kit vẫn 28: header pane có thể chật cho tới khi OP2 và OP5 xong.
- Ai chưa lưu theme sẽ chuyển từ Galaxy / Orrery Light sang Neutral.
- Pref `ui_font = system` bị lưu thành trống, nên cũng ra Geist (`vm/prefs.rs`, thuộc OP5).
- Độ đậm Geist (trục `wght`) qua DirectWrite chưa kiểm bằng mắt.
- Chưa đối chiếu Tailwind 4.3.5 với 4.3.3 (SPEC-12a nhắc).

## Ảnh: CHƯA NHÌN
`.jin/shots-op1/`: 8 ảnh `shell-empty`, `shell-workspace`, 2 theme, en + vi, rộng 1280. Chụp bằng bản sao tạm của `scene_shots.rs`, đã xoá. `scenes.json` chưa có 2 theme mới (OP10).

## Cho OP2 và gói sau
- Màu: `theme(cx).extra.<khoá>` (đã là `Hsla`). Bóng: `chrome::layer_shadow(th, Layer::Menu)`; `kit::shadow()` vẫn là bóng cũ 1 lớp.
- Góc: `Corner::{Menu,Palette,Toast}`; `Corner::Dialog` = 10, `Corner::Card` = 14 ở neutral.
- Số đo: `tokens::parts::{Button,Field,Toggle,Menu,Dialog,Tip,Toast,...}`, `tokens::shell::*`. Giá trị % là `f32` từ 0 đến 1.
- OP4: chữ `ink-muted` trên hàng đang chọn (`rail-selected`) bản light chỉ đạt 4.30, phải dùng `ink`.
- OP5: `PaneChrome.tab_radius` vẫn là nửa chiều cao tab, muốn bo 8 thì dùng `Corner::Control`.
- OP6: nền diff dùng `diff-*-bg`, `diff-*-gutter`, `diff-*-word`.

## Đề xuất index
`ui-base-theme.md`: theme native ở `native-themes.json`, `theme/extra.rs`. `win-kit.md`: `extra`, `layer_shadow`, `tokens/{shell,parts}`. `fonts.md`: Geist từ release vercel, mục `app`, `--only=`.

## Commit message
feat(win,ui-base): neutral light/dark themes as the native default, Geist UI font, layered shadows and measured size tokens
