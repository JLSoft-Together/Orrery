# ui-shots

`node scripts/ui-shots.mjs --tag v116` (hoặc `npm run shots -- --tag v116`): tự mở Vite dev của `apps/web` trên cổng trống, chụp mỗi scene x theme x width bằng Playwright (chromium, không có thì Chrome / Edge của máy), tắt Vite khi xong.

- Ảnh: `docs/qa/<tag>/shots/<scene>--<theme>--<width>.png`; trang xem gom `docs/qa/<tag>/index.html`; ảnh ghép `docs/qa/<tag>/contact.png`.
- Baseline: `docs/qa/baseline/` (ghi bằng `--update-baseline`). So pixel bằng `pngjs` (sai số 4/255 mỗi kênh); ảnh khác lưu thêm `...--diff.png` (đỏ là điểm khác, git bỏ qua).
- Trạng thái mỗi ảnh: `OK`, `NEW` (chưa có baseline), `CHANGED`, `OVERFLOW` (cuộn ngang), `CONSOLE` (console error hoặc pageerror), `ERROR` (scene lỗi setup). Exit 1 khi có OVERFLOW, CONSOLE hoặc ERROR; scene lỗi không chặn scene khác.
- Cờ: `--scene a,b`, `--changed` (+ `--base=<ref>`), `--tag`, `--update-baseline`, `--themes dark,light`, `--widths 1280,375`, `--jobs <1-4>`, `--url <vite đang chạy>`, `--keep-server`. Cổng được hệ điều hành cấp (không đụng 5173 / 4317). Log Vite: `%TEMP%/ccm-ui-shots/`.
- Gate: `npm run qa -- --no-e2e --shots` chụp scene liên quan file đổi.
- Viết scene: `apps/web/src/dev/scenes/README.md`. Test phần thuần: `node --test scripts/ui-shots/ui-shots.test.mjs`.
