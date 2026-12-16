# HANDOFF: Orrery trên máy Windows (win GPUI + Compose Android) (2026-12-17 02:14)

Đọc file này là làm tiếp được trên máy Windows. Trả lời tiếng Việt, gọi "chủ nhân", xưng "con", viết ngắn.
Lệnh chủ nhân sẽ gõ: "đọc handoff window + compose rồi làm liên tục" = làm theo mục 0, không hỏi lại điều đã ghi ở đây.

## 0. Chế độ làm liên tục (chủ nhân giao 17/12 02:14)
- Chạy skill `manager-work-agent`, làm cả 2 mảng song song tới khi hết gói sẵn sàng hoặc bị chặn thật. Không dừng giữa chừng để hỏi.
- Slot: max 3 agent cùng lúc = 2 gói win + 1 gói Compose (win chung `apps/win/target`, nhiều hơn 2 thì build vỡ chéo). Hết gói win thì dồn slot sang Compose và ngược lại.
- Model: sonnet mặc định, haiku việc cơ học, opus chỉ terminal / push / crypto / concurrency (memory "Subagent model cost").
- Tự nghiệm thu: agent báo xong, main chạy test của gói; xanh thì đổi `done` trong `wp-status.json` (hoặc tick PLAN-mobile-compose mục 7) và commit gói đó. Phần cần QA tay ghi `G3-manual-pending`, không chờ chủ nhân.
- Agent được build debug / QA build và chạy E2E của project (`.jin/config.json` `build.agentBuild`). Không build release.
- Sau mỗi gói: append PROGRESS. Viết handoff mới tại mốc (mỗi lượt 3 gói về đủ, bị chặn, sắp hết context): `.planning/HANDOFF-<ngày>-<HHMM>-win-compose.md`, bản này chuyển `.planning/archive/`.
- Chặn thật (cần chủ nhân: QA tay, chọn phương án, push) thì ghi vào mục "Chờ chủ nhân" của handoff, báo `notify_owner` / Telegram 1 dòng, làm tiếp gói khác.
Song song với `HANDOFF-2026-12-17-0210-mac.md` (giữ cho máy mac, không archive). Hai file 2 máy, không gộp.
Nhật ký: `.planning/PROGRESS.md` (mở mục mới `## Phiên 2026-12-17 win (sau HANDOFF-0214-win)`). WP native: `.planning/native-ui/wp-status.json`. Quyết định: `.planning/native-ui/DECISIONS.md`, `.planning/DECISIONS.md`.

## 1. Đang ở đâu
- Chủ nhân chốt 16/12: mac làm trước (đã làm phần lớn); win + Compose Android làm trên máy Windows. 17/12 02:14 chủ nhân chuyển sang máy Windows.
- Git: origin/master = HEAD 62e993fd, đã push hết. Bước đầu trên Windows: `git pull`. Handoff này chưa commit (commit cùng lần commit đầu tiên trên win, khi chủ nhân cho phép).
- Không còn agent / lệnh nền nào chạy trên mac.
- Kiểm cuối trên mac (02:00): `node scripts/qa-fast.mjs --no-e2e --no-cargo` 5/10 pass, toàn lỗi có từ trước (xem mục 3.4). Chưa chạy `cargo test` apps/win trên Windows từ 10/12 (`WIN-tests-1012-report.md`).

### Native win (GPUI, `apps/win`)
- Phase: win=P3, mac=P3. `node scripts/wp-next.mjs --machine win --no-lag` (02:14 trên mac) báo 9 gói sẵn sàng:

| # | WP | Size | Việc |
|---|---|---|---|
| 1 | WP-08.P7.4 | M | Widget DiffView inline (refs=8, gỡ nhiều gói nhất) |
| 2 | WP-03.10W-a | L | Vẽ terminal GPUI |
| 3 | WP-08.P4.7 | L | Rail: danh sách, hàng, menu, chọn, kéo |
| 4 | WP-08.P4.9 | M | Inbox + toast + notification host |
| 5 | WP-08.P5.10 | M | Launch picker, project switcher, layouts dialog, restore picker, close confirm, agent choice |
| 6 | WP-08.P4.5 | M | Board + thẻ + done + menu thẻ |
| 7 | WP-08.P4.6 | M | Compact, command panel, card focus, banner |
| 8 | WP-09.7@win | M | Snapshot win + ui-compare |
| 9 | WP-10.11@win | M | G5 handoff (checkpoint both) |
- 1 WP `any` bị ẩn (Windows chỉ lấy `any` khi hàng đợi win rỗng).

### Compose Android (`apps/android`)
- Tạm dừng 15/12, mở lại 16/12, nay chạy song song với win (mục 0). Code P-0 tới P-G đã có trên master: 32 feature (`workspace`, `terminal`, `chat`, `viewers`, `push`, `queue`, `monitor`, `pipeline`...). Report từng gói: `.planning/mobile-compose/WP-*-report.md`, QA máy thật: `G8-QA-report.md`.
- MC-H3 (build phone sang Gradle: `dist-tauri.mjs`, `remote-apk.mjs`, `qa-remote.mjs --gradle`, job CI `android`) code xong, chưa chạy build release.
- Còn: MC-H1 (checklist parity mục 6 trên máy thật + tablet, Roborazzi so `apps/mobile/shots`), MC-H2 (baseline profile, Macrobenchmark, JankStats, soak 8 giờ), MC-H4 (update tại chỗ từ Flutter 4.x cùng key), MC-H5 (cutover xoá Flutter: chỉ sau khi native desktop xong).
- 3 worktree cũ trên mac (`.claude/worktrees/mc-b8`, `mc-c2`, `mc-f1`) đã merge hết (0 commit lệch). Không có trên máy Windows, không cần làm gì.

## 2. Phiên mac vừa xong (để biết bối cảnh)
- 4 gói mac đã commit + push: P7.7/P7.9 (ab380a89), WIRE-2 (4c80cb81), P5.12 canvas (f4a222af), 04.12 a11y (1b8c7f7e). Chi tiết: `HANDOFF-2026-12-17-0210-mac.md` mục 2.
- Contract dùng chung đổi gần đây cần giữ khớp bên win: test id Segmented `kit.segmented.<id>.<value>` (16/12); theme next giữ bo góc cũ (tag 6, control 8, card 12, dialog 18), win `ui/shape.rs::radius` trả `Radius::*` khi `Shape::is_frame()`.

## 3. Việc tiếp (theo thứ tự)
1. Trên Windows (PowerShell, không Git Bash cho cargo vì `link` của Git Bash che `link.exe`):
   `git pull`; `npm install`; `node scripts/wp-next.mjs --machine win --no-lag`.
2. Kiểm nền trước khi giao gói: `cd apps/win; cargo test --locked -j 4` và `cd apps/core; cargo test --locked -j 4`. Ghi số pass/fail vào PROGRESS. Fail mới so với 10/12 thì sửa trước. Lỗi CRLF: xem `WIN-tests-1012-report.md` mục 2, 4 (`.gitattributes` `-text` cho fixtures / golden / `.bin`).
3. Win, lượt 1 (2 slot): WP-08.P7.4 DiffView inline, WP-08.P4.7 rail. Lượt sau theo `wp-next --machine win --no-lag`: 03.10W-a, P4.9, P5.10, P4.5, P4.6, 09.7@win, 10.11@win. Mỗi gói 1 thư mục feature riêng. Brief `.planning/native-ui/wp/`, report `WIN-<tên>-report.md`. Gói `L` (03.10W-a vẽ terminal) chạy khi slot win kia là gói nhỏ.
4. Compose (1 slot), theo thứ tự:
   - Chuẩn bị: kiểm Android SDK / JDK bằng skill `jin-doctor`, thiếu thì cài, build Rust 1 lần, chạy `cd apps/android; ./gradlew :app:testDebugUnitTest :app:verifyRoborazziDebug`. Roborazzi golden ghi trên mac: lệch do font / OS Windows thì KHÔNG record lại, ghi vào PROGRESS và dùng CI mac làm chuẩn.
   - `adb devices`: có máy thật thì MC-H1 (checklist parity `PLAN-mobile-compose.md` mục 6, skill `jin-qa`, chỉ app `.dev`), rồi MC-H2 (baseline profile, Macrobenchmark cold start, JankStats; soak 8 giờ chạy nền). Không có máy thì làm phần không cần máy của H1 (Roborazzi 2 theme x en / vi so `apps/mobile/shots`) + H2 baseline profile, phần máy thật ghi `G3-manual-pending`.
   - MC-H4 (update tại chỗ Flutter 4.x sang Compose cùng key) cần key ký release trên máy: không có key thì ghi chặn, bỏ qua. MC-H5 cutover KHÔNG làm (chỉ sau khi native desktop xong).
5. Hết gói cả 2 mảng: dọn qa cũ: lint-ui-strings 3 (GitLogTable:74, DeviceMenu:96, FooterChips:81), native-arch 39 (file Rust host-core / win > 400 dòng, tách theo trách nhiệm). own-timer 6 là phía mac, để lại.
Chờ chủ nhân (không chặn việc khác):
- (a) Treo cũ: build QA win (`cargo build --profile qa --features e2e`), ratchet qa-remote, LFS, đo release S7, khoá updater, G3 tay; QA tay mac ghi trong handoff mac mục 3(a).

## 4. Quyết định và ràng buộc
- Chủ nhân đã chốt (đừng đề xuất lại): Windows GPUI + gpui-component, pin `gpui-kit =0.13.0` + `gpui-pre =0.3.16` (`apps/win/GPUI_PIN.md`), toolchain 1.100.1; titlebar hệ thống; updater `cargo-packager-updater` (NSIS); Windows không ký code; bỏ webview (WP 07.2-07.10, 07.12, 07.13, 06.14 skip); bỏ ràng buộc lệch max 1 phase (`--no-lag`); không release trung gian.
- Compose (chốt 15/12): cùng applicationId `dev.ccm.orrery.remote` + cùng cert; minSdk 26; compileSdk/targetSdk 37; chỉ theme sáng + tối; Flutter `apps/mobile` chỉ hotfix tới cutover; release chỉ khi cả Compose và native desktop xong.
- Máy thật Android (nếu cắm): agent tự QA được, chỉ bản debug `dev.ccm.orrery.remote.dev`; app Flutter thật `dev.ccm.orrery.remote` KHÔNG đụng. LG G8 (LMG820UM80eb23c5) cắm ở mac lúc 15/12, trên Windows kiểm lại `adb devices`. QA xong: gỡ `adb reverse`, trả setting, tắt màn hình, xoá ảnh tạm.
- Code: không comment; feature chỉ ghép từ kit (token + component base), pattern dùng chung viết 1 lần; file ≤ ~400 dòng; UI string qua i18n (win `apps/win/i18n`), màu qua token; status = icon + text + màu.
- Commit: xong gói nào commit gói đó, tách theo gói, không trailer. Classifier chặn `git commit` thì dừng báo chủ nhân, không lách. Không push nếu chủ nhân chưa bảo lần đó.
- File dùng chung (`.code_index/_meta.md`, `wp-status.json`, keymap, i18n): stage đúng phần gói (dựng file từ `git show HEAD:<path>` + phần gói, `git hash-object -w` + `git update-index --cacheinfo`).
- Brief agent: không comment, không sửa core-vm ngoài phần gói, chờ khi build vỡ ở file agent khác, không chạy app 4317, không commit (main commit), không build release. Compose: mỗi gói 1 `feature/<f>` riêng, Gradle `-Dorg.gradle.workers.max` theo `JIN_MAX_THREADS`.
- Tên E2E scenario mới phải có `E:<id>` trong SPEC-08a / 08b / 09, nếu không e2e-coverage báo `scenario-no-parity`.
- Hook giới hạn CPU 90% và đọc ảnh (5 / 10 phút): chờ, không ép. Không tự build release; build verify chủ nhân chạy.

## 5. File cần đọc lại
1. `.code_index/lookup-native.md`, `.code_index/win.md` (+ `win-kit.md`, `win-monitor.md`, `win-host.md`, `win-e2e.md`)
2. `.planning/native-ui/SPEC-05-win-gpui.md` (mục của gói đang làm), `SPEC-08a-feature-port-p4-p7.md`
3. `.planning/native-ui/wp/WIN-*-report.md`, `WIN-tests-1012-report.md`
4. Compose (khi mở lại): `.planning/PLAN-mobile-compose.md` mục 5-7, `.planning/mobile-compose/G8-QA-report.md`, `WP-H3-report.md`
