# v117-P2 report: Galaxy stars idle
**Đổi** (chưa commit):
- `apps/web/src/core/stores/settings.ts:121` default `starsFx` = `off` (giá trị đã lưu `twinkle`/`meteors` giữ nguyên; default không ghi storage nên không cần bump key).
- `apps/web/src/style.css`: bỏ animation `.ccm-panel::before` / `.ccm-sky-well::before` (còn lại 1 layer twinkle ở `:root::after`); bỏ `background-attachment: fixed` trên `.ccm-panel`, `.ccm-sky-well`, `::before`; thêm khối `:root.ccm-sky-paused ... animation-play-state: paused` trước `@media (prefers-reduced-motion)`.
- Mới: `core/lib/skyPause.ts` (hidden: pause ngay; blur > 60s: pause; focus/visible: chạy lại), gọi trong `main.ts:21`.
- Mới: scene `dev/scenes/galaxy-idle.scene.ts` (8 panel + 2 sky-well), `scripts/perf/stars-idle.mjs` (`--fx=default|off|twinkle|meteors --secs=60`).
**Đo** (Chrome, Galaxy, 8 panel + 2 well, 1280x800, idle 60s, rAF 144fps do đo; meteors 20s, không đổi CSS meteors):
| | animation chạy | RecalcStyle/60s | RecalcStyleDur | Task ms/s | Layout |
|---|---|---|---|---|---|
| trước, default (twinkle) | 11 | 8641 | 1.59s | 62.1 | 0 |
| sau, default (off) | 0 | 0 | 0 | 30.3 | 0 |
| sau, twinkle đã chọn | 1 | 8640 | 0.60s | 38.1 | 0 |
Task 30 ms/s còn lại là bộ đếm rAF của script. Default: -100% recalc, task -51%. Twinkle: 11 thành 1 animation, recalc duration -62%, task -39%.
**Test**: `JIN_RAW=1 npm test -w @ccm/web -- src/core/lib/skyPause.test.ts src/core/stores` = 6 file / 30 pass (mới: skyPause.test.ts, settings.starsFx.test.ts: default, giữ lựa chọn đã lưu, giá trị lạ, lưu khi đổi). `npm run typecheck -w @ccm/web` sạch.
**Ảnh**: `docs/qa/v117-p2/galaxy-idle-after.png` (đã xem, ổn); so với giả lập attachment fixed cũ: 5376 / 1024000 px khác (0.5%), vị trí sao trong panel lệch do bỏ fixed, sao vẫn tĩnh. Light / Mist không đụng (rule chỉ ở biến galaxy).
**Hot file cần thêm**: không. (Hint i18n `starsFxHint` vẫn đúng.) `docs/qa/v117-p2/` là ảnh tạm, chưa vào git.
**Commit đề xuất**: `perf(stars): default star effect off, single twinkle layer, pause sky animations when hidden or blurred for 60s`
