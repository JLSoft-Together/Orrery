# R2: Release app, QA thiết bị, chạy app (đề xuất Orrery 14/12/2026)

Nguồn đọc: CLAUDE.md, `.code_index/*` (features, core-desk-devices, core-desk-run, web-run, web-devices, core-desk-telegram), code, skill `release-check`, `jin-qa`, `app-build-scripts`, `android-ads-hardening`, lệnh `~/.claude/commands/jin-release.md`. Nguyên tắc: không gọi LLM, chỉ Observe / Normalize / Broadcast / Render; mọi thao tác phá huỷ qua confirm native.

## 1. Orrery đã có gì (đã kiểm, không đề xuất lại)

| Việc | Đã có | Chỗ |
|---|---|---|
| Release check tĩnh (v75) | 18 rule: version code / name, minify, shrink, debuggable, signing, target / min / compile SDK (Play target 36 từ 2026-08-31), cleartext, exported, permission, AdMob test id, UMP, billing-ack, firebase, cert SHA-256 nhớ lần trước | `packages/shared/src/releaseCheck.ts:10-30`, `apps/core/crates/core-desk/src/release_check/{rules,sign,scan}.rs`, `rules.rs:346,532,640`, dialog `apps/web/src/features/run/components/ReleaseCheckDialog.vue` |
| Cài APK lên máy | `adb install -r -t` | `core-desk/src/devices/install.rs:68`, `run/android/runner.rs:246` |
| Chạy app, log, crash / ANR | Run pane Android / Flutter; logcat stream; gom crash theo `CrashGroup` (android, anr, flutter) | `core-desk/src/run/android/runner.rs`, `web/src/features/run/lib/runCrash.ts:4,38`, `run/parse.rs` |
| Lịch sử log + so 2 lần chạy | 20 lần / project, ghim mốc, so sánh | `run/history.rs`, `RunHistoryDialog.vue` (v112 X6) |
| Quay màn hình, chụp | screenrecord, capture.json | `devices/recorder.rs:54,222,339`, `capture/mod.rs` |
| Perf máy | gfxinfo (jank, p50-p99), meminfo, cold start; 10 mốc lịch sử | `devices/perf.rs:15-19`, `packages/shared/src/devPerf.ts` |
| APK size + so sánh | phân tích APK, manifest, history snapshot | `core-desk/src/apk/{analyze,history}.rs` |
| Dữ liệu app, file, UI tree, UI test | appdata SQLite chỉ đọc, devfs, uidump, ui_tester | `devices/{appdata,devfs,uidump,ui_tester}.rs` |
| MCP cho agent | `run_app`, `run_status`, `run_log`, `device_screenshot`, `telegram_send` (có tham số `file`) | `core-desk/src/mcp/tools.json:400` |
| Điện thoại | Run log page, gửi crash cho agent, checklist, xác nhận reinstall trên điện thoại | `apps/mobile/lib/ui/run/{run_log_page,crash_send}.dart`, `ui/checklist/*` |

## 2. Chỗ chủ nhân vẫn làm tay hoặc ra app khác

- **Build release**: Run chỉ `assemble<variant>` (`run/android/runner.rs:93`). AAB / `bundleRelease`, `flutter build appbundle`, ipa không có; phải mở `Build.html` / `build_gui.bat` / `ios.command` của skill `app-build-scripts`.
- **Bump version + changelog + release notes** (`/jin-release` bước 2-3, `release.mjs plan|bump`): làm ngoài Orrery, Orrery chỉ cảnh báo versionCode chưa tăng.
- **Gom file `build/out/`, SHA-256, gửi Telegram** (bước 4-5): agent tự gọi `telegram_send`, không có luồng bấm; Telegram từ chối file > 50 MB.
- **Upload Play Console / App Store Connect, theo dõi review**: hoàn toàn ngoài Orrery.
- **Lệch ads giữa bản debug và bản store** (`android-ads-hardening`, `release-check`): check tĩnh nguồn, không kiểm file AAB / APK đã build có còn test App ID hay không.
- **QA theo kịch bản `.jin/qa/*.yaml`** (`jin-qa` §4b, `qa-run`): chạy bằng script ngoài, Orrery không có chỗ xem tiến độ, kết quả, ảnh diff.
- **Logcat nền khi QA tay**: logcat chỉ chạy kèm một lần Run; không có "theo dõi máy test" độc lập, không gom crash của app đã cài sẵn.
- **Báo cáo QA.md**: viết tay / agent.

## 3. Đề xuất (10 mục)

## R-1 Bảng Release (một màn cho cả chuỗi)
- Mảng: Desktop
- Vì sao: chuỗi `/jin-release` (check, bump, notes, build, gửi file) nằm rải rác ngoài app; Orrery chỉ có ReleaseCheckDialog (`ReleaseCheckDialog.vue`) cho bước 1.
- Đề xuất: tab "Release" trong Run pane: hiện version hiện tại, tag gần nhất, danh sách commit từ tag (feat / fix), nút chạy lần lượt các bước; mỗi bước là trạng thái ok / warn / fail, không tự commit / tag.
- Flow: 1) Chọn project, thấy `1.4.2+37` và 12 commit từ tag. 2) Bấm Check (gọi rule v75 sẵn có). 3) Bấm Bump patch, xem diff pubspec / gradle. 4) Bấm Build (R-2). 5) Bấm Gửi (R-4).
- Dữ liệu có sẵn: `release_check/mod.rs`, `rules.rs:300` (`parse_pubspec_version`), `rules.rs:232` (`parse_gradle_app`), `core-desk/src/git.rs`, `preview/ipc_git.rs`
- Công sức: L ; Rủi ro: ghi đè file version, phải confirm native và không commit; trùng skill `release.mjs` nên đọc cùng quy ước release-notes `store/release-notes/<version>.md`.
- Gợi ý mockup: cột dọc 5 bước có chấm trạng thái, bên phải log và danh sách commit gom feat / fix.

## R-2 Build AAB / APK release có khoá an toàn
- Mảng: Desktop
- Vì sao: Run chỉ build debug (`runner.rs:93`); chủ nhân mở Build.html để build AAB.
- Đề xuất: nút "Build release" chạy `bundleRelease` / `assembleRelease` / `flutter build appbundle` với `GRADLE_OPTS` theo giới hạn máy, log realtime, kết quả gom vào `build/out/` kèm SHA-256 và size. Chỉ chạy khi chủ nhân bấm (đúng rule không tự build).
- Flow: 1) Chọn variant (release, NO ADS). 2) Preflight R-3 xanh mới cho bấm. 3) Build, log chạy. 4) Hiện file, size, SHA-256, so size với bản trước. 5) Mở thư mục hoặc chuyển R-4.
- Dữ liệu có sẵn: `run/android/runner.rs`, `run/flutter/mod.rs`, `apk/analyze.rs`, `apk/history.rs`
- Công sức: M ; Rủi ro: tốn RAM (cần cờ `JIN_MAX_MEM_MB`), keystore mật khẩu không được đi vào log (dùng mask sẵn của run history).
- Gợi ý mockup: thẻ build với thanh bước (configure, compile, bundle, sign) và bảng file ra.

## R-3 Kiểm file đã build (artifact), không chỉ nguồn
- Mảng: Desktop
- Vì sao: release check đọc nguồn (`release_check/scan.rs`); lỗi như AdMob test App ID còn trong manifest gộp, `debuggable`, ký debug key, `uses-feature required`, version lệch chỉ lộ ở file AAB / APK cuối. `apk/axml.rs` đã đọc manifest nhị phân.
- Đề xuất: mở rộng check cho file `.apk` / `.aab` đã build: đọc manifest gộp, tìm `ca-app-pub-3940256099942544` trong dex / resources, cert SHA-256 so với cert nhớ (`release_check/mod.rs:46`), versionCode so với bản trước trong `apk-history`.
- Flow: 1) Build xong (hoặc kéo file vào). 2) Orrery giải nén, đọc manifest + chuỗi. 3) Hiện bảng ok / warn / fail có đường dẫn. 4) Fail chặn nút Gửi / Upload, có thể bỏ qua kèm ghi nhớ.
- Dữ liệu có sẵn: `apk/{analyze,axml,zip}.rs`, `release_check/sign.rs`, `rules.rs:532,640`
- Công sức: M ; Rủi ro: AAB không phải zip APK thuần (protobuf manifest), chỉ làm phần quét chuỗi + `bundletool`/`apksigner` có sẵn, thiếu tool thì báo "unknown", không đoán.
- Gợi ý mockup: bảng rule với cột "Nguồn" và "File build" để thấy chỗ hai bên lệch.

## R-4 Gửi APK / AAB nhanh (desktop, điện thoại, Telegram)
- Mảng: Telegram
- Vì sao: `/jin-release` bước 5 nhờ agent gọi `telegram_send` (`mcp/tools.json:400`); file > 50 MB Telegram từ chối nên chỉ báo đường dẫn.
- Đề xuất: nút "Gửi" cạnh file build: Telegram vào topic project (nếu ≤ 50 MB, dùng `telegram/doc.rs::send_doc`), nếu lớn thì chia lần: gửi tệp SHA-256 + link LAN / relay tải trực tiếp trên điện thoại, và nút "Cài lên máy đang cắm" (adb `install -r`).
- Flow: 1) Chọn file ở bảng Release. 2) Chọn đích (Telegram, điện thoại, máy cắm). 3) Hiện tiến độ, SHA-256 kèm caption version + changelog. 4) Điện thoại nhận push "APK mới", bấm là cài.
- Dữ liệu có sẵn: `telegram/doc.rs`, `shell/src/remote/install_release.rs` (đã tải / cài APK Orrery Remote), `devices/install.rs`, `apk/history.rs`
- Công sức: M ; Rủi ro: phát APK trên LAN phải có token một lần và hết hạn; không gửi keystore.
- Gợi ý mockup: sheet chọn đích với 3 thẻ (Telegram, Điện thoại, USB), kèm thanh tiến độ.

## R-5 Chạy kịch bản QA `.jin/qa/*.yaml` trong Orrery
- Mảng: Desktop
- Vì sao: `jin-qa` §4b dùng `qa-run` với `waitFor` / `expectLog`, so screenshot baseline; Orrery có `uidump.rs`, `ui_tester.rs`, `recorder.rs` nhưng không có chỗ chạy / xem kịch bản.
- Đề xuất: panel QA liệt kê kịch bản của project, chạy từng bước trên máy chọn, hiện step pass / fail, log đoạn quanh `[QA]`, ảnh baseline và ảnh hiện tại; xem diff chỉ cho mục fail (không tự đọc ảnh bằng LLM).
- Flow: 1) Mở QA panel, thấy 8 kịch bản. 2) Chọn máy, bấm Chạy. 3) Từng bước tick xanh / đỏ, log đánh dấu bên cạnh. 4) Fail thì xem diff, bấm "Gửi cho agent" (đường sẵn có từ `crash_send.dart`). 5) Xuất `QA.md` vào `.planning/qa/<ngày>/`.
- Dữ liệu có sẵn: `devices/{uidump,ui_tester}.rs`, `capture/`, `run/sessions.rs`, `.jin/qa/*.yaml`
- Công sức: L ; Rủi ro: phải chốt schema yaml cùng skill, chạy script có sẵn qua process thay vì viết lại engine; giữ ảnh tạm xoá sau khi chạy.
- Gợi ý mockup: danh sách kịch bản bên trái, timeline bước + thumbnail bên phải.

## R-6 Phiên QA: quay màn hình + logcat + perf gói thành một "case"
- Mảng: Desktop
- Vì sao: recorder (`recorder.rs`), logcat (`runner.rs`), perf (`perf.rs`) là ba công cụ rời; khi QA ra lỗi chủ nhân phải chụp, copy log, ghi lại thủ công.
- Đề xuất: nút "Ghi QA": một lần bấm bắt đầu quay + logcat lọc theo package + lấy mốc gfxinfo; Stop thì gom thành thư mục case (video, log đã che secret, crash gom nhóm, jank, ghi chú, build + máy). Bấm "Bug" để đánh dấu mốc thời gian trong video.
- Flow: 1) Chọn máy + app, bấm Ghi. 2) Dùng máy bình thường, bấm Mark khi thấy lỗi. 3) Stop. 4) Case hiện timeline với mốc, crash / ANR cùng giờ. 5) Gửi case (R-4) hoặc đưa cho agent.
- Dữ liệu có sẵn: `devices/recorder.rs`, `run/history.rs`, `devices/perf.rs`, `runCrash.ts`, `capture/`
- Công sức: M ; Rủi ro: screenrecord max 3 phút mỗi đoạn (xem `REC_LIMIT_S`), phải nối đoạn; dung lượng video trong ngân sách thư mục capture.
- Gợi ý mockup: timeline ngang có thumbnail video và các vạch đỏ cho crash / mốc bug.

## R-7 Theo dõi crash / ANR nền từ máy test
- Mảng: Điện thoại
- Vì sao: crash chỉ được gom khi đang Run (`runCrash.ts`); máy test để dùng thật cả ngày không có ai nghe logcat.
- Đề xuất: watch tuỳ chọn cho máy đã nhớ: `adb logcat -b crash` (và dropbox ANR) chạy nền nhẹ, chữ ký = loại + exception + 3 frame đầu (đã có `keyOf`), đếm lần và máy; đẩy push điện thoại "App X crash 3 lần trên Pixel 7" khi có chữ ký mới.
- Flow: 1) Bật "Theo dõi" ở thẻ máy. 2) Ứng dụng crash trên máy. 3) Orrery gom theo chữ ký, tăng đếm. 4) Push điện thoại kèm 3 dòng, mask secret. 5) Bấm mở Run log, gửi cho agent.
- Dữ liệu có sẵn: `runCrash.ts:118` (`keyOf`), `run/parse.rs`, `shell/src/remote/run_log.rs`, `phone/send.rs`, `host_devices.rs`
- Công sức: M ; Rủi ro: tránh polling cao tần (dùng stream logcat một process); phải có công tắc, mặc định tắt; ghi pin máy tăng nhẹ.
- Gợi ý mockup: danh sách chữ ký crash với đếm và máy, huy hiệu đỏ ở tab Devices.

## R-8 So 2 build (APK / AAB) và 2 lần chạy trong một màn
- Mảng: Desktop
- Vì sao: size có `apk/history.rs`, log có so sánh (v112 X6), perf có 10 mốc, nhưng chúng tách riêng nên không trả lời "bản 1.4.2 so với 1.4.1 nặng hơn, chậm hơn, nhiều crash hơn không".
- Đề xuất: bảng "Bản A so Bản B": size tổng + theo nhóm, số method / dex nếu có, quyền thêm / bớt, cold start, jank %, PSS, số chữ ký crash mới. Chỉ dùng dữ liệu đã đo, thiếu thì để trống (không bịa).
- Flow: 1) Chọn hai bản trong lịch sử. 2) Bảng delta, tô đậm mục xấu đi. 3) Bấm vào dòng để mở chi tiết (diff manifest, file mới). 4) Đưa vào ghi chú release.
- Dữ liệu có sẵn: `apk/history.rs`, `devices/perf.rs:151`, `run/history.rs`, `packages/shared/src/apk.ts`, `devPerf.ts`
- Công sức: M ; Rủi ro: số perf phụ thuộc máy, phải gắn nhãn máy và chỉ so cùng máy.
- Gợi ý mockup: hai cột bản + cột delta có mũi tên màu theo token.

## R-9 Điều khiển máy test từ điện thoại (Orrery Remote)
- Mảng: Điện thoại
- Vì sao: điện thoại đã chạy lệnh, xác nhận reinstall, xem Run log, nhưng chưa thấy thiết bị adb; QA hay ở xa bàn (cầm máy thật đi thử).
- Đề xuất: tab "Máy" trên điện thoại: danh sách thiết bị adb của máy tính, nút Chụp màn (xem ảnh), Cài lại bản mới nhất, Mở app, Xoá dữ liệu app, Bắt đầu / dừng quay, xem 200 dòng logcat gần nhất. Thao tác phá huỷ xác nhận trên điện thoại (đường sẵn có).
- Flow: 1) Mở tab Máy, thấy Pixel 7 online. 2) Bấm Cài bản mới nhất, xác nhận. 3) Bấm Mở app, xem log đổ về. 4) Bấm Chụp, ảnh về điện thoại. 5) Có crash thì sang Run log gửi agent.
- Dữ liệu có sẵn: `shell/src/remote/run_log.rs`, `core-desk/src/devices/ipc.rs`, `host_devices.rs` (`devices.confirm`), `apps/mobile/lib/ui/run/run_log_page.dart`
- Công sức: L ; Rủi ro: remote control mặc định tắt (§11au); ảnh chụp màn đi qua kênh mã hoá, thiết bị xác nhận owner trước khi dùng; không stream video liên tục.
- Gợi ý mockup: thẻ thiết bị với 5 nút hành động và bản xem ảnh chụp gần nhất.

## R-10 Checklist QA theo màn gắn với build
- Mảng: Điện thoại
- Vì sao: có `ui/checklist/*` trên điện thoại và checklist merge (G3), nhưng chưa có checklist theo từng màn của một app / game (ads, IAP, consent) gắn với version đang test.
- Đề xuất: checklist trong `.jin/qa/checklist.md` hoặc json (màn, bước, kỳ vọng), mỗi mục có pass / fail / bỏ qua, gắn với version + máy; fail thì tạo todo (`todo_add`) và đính mốc thời gian video / log của phiên R-6. Mục ads / IAP lấy mẫu từ `android-ads-hardening` (no-fill, offline, đang premium không thấy ads).
- Flow: 1) Mở checklist của build 1.4.2. 2) Đi từng màn trên máy thật, tick. 3) Fail thì chụp + ghi chú một dòng. 4) Cuối phiên xuất `QA.md`, báo số fail.
- Dữ liệu có sẵn: `apps/mobile/lib/ui/checklist/*`, MCP `todo_*`, `capture/`, `run/history.rs`
- Công sức: S ; Rủi ro: định dạng file cần chốt cùng skill `jin-qa`; phải khớp i18n en / vi.
- Gợi ý mockup: danh sách màn có thanh tiến độ trên cùng, mỗi dòng ba nút pass / fail / skip.

## R-11 (bổ sung) Trạng thái review store, nhập tay có nhắc
- Mảng: Desktop
- Vì sao: không có API công khai dùng được mà không lưu khoá dịch vụ; chủ nhân hay quên bản nào đang "In review". Orrery không thể quan sát trực tiếp mà không thêm khoá.
- Đề xuất: ô trạng thái nhập tay mỗi bản (Đã upload, In review, Đã duyệt, Rollout 20 %) có ngày, hiện trong bảng R-1 và chip nhắc "bản 1.4.2 In review 3 ngày". Không gọi Play / App Store API trong bước đầu.
- Flow: 1) Upload xong chủ nhân bấm "Đã upload". 2) Chọn trạng thái. 3) Nhắc sau N ngày nếu chưa đổi. 4) Khi Approved, đánh dấu tag.
- Dữ liệu có sẵn: `core-desk/src/git.rs` (tag), lưu cùng file cài đặt project (cách `release_check` nhớ cert)
- Công sức: S ; Rủi ro: dữ liệu nhập tay có thể lệch; cần ghi rõ nguồn "nhập tay".
- Gợi ý mockup: chip trạng thái màu theo token cạnh mỗi version trong bảng Release.

## Thứ tự gợi ý

1. R-3, R-7, R-10 (nhỏ hoặc vừa, ít rủi ro, dùng sẵn parser).
2. R-6, R-8, R-4.
3. R-2, R-1, R-5, R-9 (lớn, phụ thuộc nhau; R-1 gói R-2, R-3, R-4).

Ngoại lệ nguyên tắc cần ghi vào `docs/core-principle.md` trước khi làm: R-2 (build do chủ nhân bấm, không tự chạy) và R-9 (điều khiển máy từ xa), R-4 (phát APK trên LAN). Không mục nào gọi LLM.
