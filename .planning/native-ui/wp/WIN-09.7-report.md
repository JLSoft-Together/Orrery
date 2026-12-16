# WIN-09.7 report: snapshot L4 + ui-compare (nửa win)

## Làm được

- Scene chung win + mac (dữ liệu): `apps/e2e-native/scenarios/shots/scenes.json`. 5 scene (`shell-empty`, `shell-monitor`, `shell-workspace`, `shell-files`, `dialog-palette`), theme `core` (galaxy, orrery-light, orrery-dark), `legacySample` (xcode-light sáng, dracula tối nhiều màu), `swatchOnly` (12 theme còn lại, chưa chụp), locale vi / en, width 1280x800 / 375x812 / 2560x1440. Set: `sample` (3 theme x `shell-empty` x vi x 1280), `core`, `legacy`, `full`.
- Luật ma trận (SPEC-09 5.3): vi mọi scene, en chỉ scene `longText`; width theo từng scene; theme cũ chỉ vi + 1280. Tên ảnh `<scene>--<theme>--<locale>--<width>.png`.
- `apps/e2e-native/lib/shots.mjs`: `expandMatrix`, `pixelDiff` (sai số 4/255 mỗi kênh), `compareAll`, `judge`, `recordBaseline`, report.
- `apps/e2e-native/lib/shots-capture.mjs`: mỗi shot `prefs.set theme/locale`, `window resize`, `seed`, steps (key / click / type), `waitFor {idle:300}`, `screenshot`.
- CLI `apps/e2e-native/shots.mjs`: `list | record | check` (`--set --scene --theme --locale --width --stub --exe --platform --baseline --out --threshold --pixel-pct`). Report `apps/e2e-native/out/shots/report.json` (`out/` đã git ignore). Baseline win mặc định `apps/win/tests/shots/baseline/`.
- Nhóm `shots` cho `run.mjs`: `scenarios/shots/shots-sample.e2e.mjs` (skip khi chưa có baseline).
- Test `lib/shots.test.mjs` (9 test): tên, ma trận, ngưỡng, PASS ảnh giống, FAIL ảnh lệch (có ảnh diff), `new` khi thiếu baseline, drift nhỏ dưới sai số PASS, mảng nhỏ trắng FAIL ở cổng pixel, lệch kích thước FAIL, record, CLI, capture trên stub.

## Ngưỡng `ui-compare.py` (đã đọc script)

- Ảnh thu về 180x320 (hoặc 180 x theo tỉ lệ ref nếu lệch tỉ lệ > 0,25). Điểm 0-100 = 50% SSIM theo khối 8x8 (ảnh xám) + 30% tương quan bản đồ cạnh + 20% giao histogram màu (4 bin mỗi kênh). `--threshold` mặc định 70, mặc định so `ours-<tên>` với `ref-<tên>`; exit 1 khi có cặp dưới ngưỡng; sinh `diff-<tên>.png` (vùng lệch > 40/255 tô đỏ).
- Hệ quả: ảnh bị thu nhỏ rất mạnh nên chỉ bắt lệch bố cục / màu lớn; lệch 1-2 px hay đổi chữ nhỏ gần như không đổi điểm. Do đó dùng 2 cổng: pixel (<= 0,3% pixel khác với sai số 4/255, đúng SPEC 5.3) VÀ `ui-compare` score >= 97 (native vs native, đặt trong `scenes.json` `thresholds.uiCompareScore`; ngưỡng 70 mặc định của script quá lỏng cho native vs baseline cùng nền tảng). Ảnh giống từng byte-pixel thì PASS 100 không gọi python. Cần Pillow (có sẵn trên máy này, 13.0.0); thiếu thì report ghi `error`, không PASS giả.
- Kích thước khác baseline: FAIL ngay (không so).

## Test

- `node --test apps/e2e-native/lib`: 24/24 xanh (15 cũ + 9 mới).
- `node apps/e2e-native/run.mjs --stub --group shots --platform win`: skip `no baseline yet` (đúng, chưa có baseline).
- `apps/win`: `cargo test --locked -j 3` xanh; `cargo clippy --locked -j 3 --all-targets -- -D warnings` xong exit sạch ở crate win (1 warning có sẵn ở `host-core`, ngoài phạm vi, không sửa). Không đổi file Rust nào trong `apps/win`.
- `node scripts/index-check.mjs`: ok, 0 lỗi.

## Lệch spec

- SPEC nói `compare-shots.mjs --self-test`; file đó nằm ngoài phạm vi giao, nên self-test tương đương nằm ở `lib/shots.test.mjs` (PASS / FAIL / ngưỡng). Chưa có bảng swatch 22 theme, trang diff HTML, `baseline-changes.tsv` (ngoài phạm vi, để mac / main).
- Bảng theme thực của native hiện 18 (3 + 15 cũ, `ui-base/theme/start.rs`), không phải 22; `swatchOnly` theo 18 đó.
- Steps của scene mới dùng seed (`monitor`, `workspace`, `files`) + phím `Ctrl+K`; adapter win hiện chưa cài lệnh `seed` (kiểm `exec.rs`), shot có seed sẽ ra `error: unsupported` trong report cho tới khi cài. Scene `shell-empty` (không seed) chụp được ngay. Chưa invent id click cho điều hướng trang; feature WP thêm `steps` vào `scenes.json`.
- `window resize` bị bỏ qua khi `unsupported` (chỉ ở stub); app thật bắt buộc hỗ trợ.

## Chờ chủ nhân

1. Build QA: `cargo build --profile qa --features "e2e qa-shot"` trong `apps/win` (Windows, hoặc `qa-shot` render offscreen), không có binary trên máy này nên chưa chụp được ảnh thật, không tạo baseline giả.
2. Chạy `node apps/e2e-native/shots.mjs record --exe <exe> --set sample` rồi duyệt 3 ảnh theo lô (SPEC 5.5), sau đó `node apps/e2e-native/shots.mjs check --exe <exe> --set sample`.
3. Cài lệnh `seed` ở adapter win (nếu muốn scene có dữ liệu) trước khi `record --set core`.
4. Nếu repo vượt 30 MB ảnh (Q3), chuyển LFS / thư mục ngoài.
