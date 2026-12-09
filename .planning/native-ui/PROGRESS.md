# PROGRESS: đổi engine UI sang native (GPUI Windows, SwiftUI macOS)

## 09/12/2026

- Vòng grill 1 (chủ nhân trả lời): Windows GPUI; strangler có webview fallback; song song 2 nền tảng; giữ webview lâu dài cho Browser pane, Layout / Flutter preview, Disk treemap; "còn lại bỏ" = Office 3D + Agent Map / Quỹ đạo (chờ xác nhận ở C1).
- 4 agent khảo sát xong, tổng hợp ở `research/R0-digest.md`.
- Trang câu hỏi vòng 2 (17 câu): `.planning/site/public/migrate-engine/index.html`, live `https://orrery.jinvu.vn/migrate-engine/`. Deploy: xem `.jin/config.json` `web.deploy`.
- Chờ chủ nhân dán câu trả lời (text bắt đầu "Orrery đổi engine UI, trả lời câu hỏi duyệt:").

- Nhận câu trả lời 17 câu → `DECISIONS.md`. Viết `PLAN-native-ui.md` bản 1.
- Đợt 1 spec đang chạy (agent): SPEC-00 + 01 (opus), SPEC-02 (opus), SPEC-03 (opus), SPEC-04 (sonnet).
- Đợt 2 kế: SPEC-05 Win GPUI, SPEC-06 mac SwiftUI, SPEC-07 webview + strangler, SPEC-09 testing. Đợt 3: SPEC-08 feature port (2 agent chia nhóm), SPEC-10 release + migrate. Rồi review R1 (3 opus), sửa, R2.

## Bước tiếp

1. Nhận câu trả lời, ghi `DECISIONS.md` trong thư mục này.
2. Viết `PLAN-native-ui.md` (mục tiêu, quyết định, kiến trúc, phase + cổng, rủi ro) và `SPEC-00-architecture.md`.
3. Chia spec cho agent: host extraction, typed API + core-vm, terminal, design system + i18n + token, app Windows GPUI, app macOS SwiftUI, webview host + strangler, port từng feature (parity matrix), testing + QA, migration + release.
4. Review 2 đến 3 vòng bằng agent opus độc lập (kiến trúc / rủi ro, test + migrate data, độ phủ so với inventory), sửa theo review.

## Câu hỏi mở gom cho vòng duyệt 3 (từ spec)

- SPEC-04 Q1: "23 theme" thực tế là 7 palette next hiển thị + 15 legacy = 22 (+4 alias nebula, aurora, dawn, console-next). Theme cũ chưa từng chạy trên khung next (`apps/web/index.html:76`): làm mới, chỉ áp màu không áp hình (Q2).
- SPEC-04: TTF upstream thay woff2 (fontsource không có TTF), dung lượng font ước 5 đến 6 MB.
- SPEC-03 Q6: repo MIT (`package.json:4`, `LICENSE`) → không chép code GPL của Zed (terminal_view...), chỉ dùng `gpui` Apache-2.0.
- SPEC-03: client native cần origin riêng trong `init` PTY (`ws.rs:40`, `apps/shell/src/pty.rs:311`).
- Đã xong: SPEC-03 (516 dòng, 19 WP), SPEC-04 (593 dòng, 12 WP). Đang chạy: SPEC-00/01, 02, 07, 05.
- SPEC-02 xong (566 dòng, WP-02.1 đến 02.17e). Main tự chốt 7 câu kỹ thuật: (1) tách `core-prefs` riêng: có; (2) type hoá kênh theo phase (JIT): có, P1 chỉ 37 kênh + prefs; (3) prefs > 2 MB: init script nạp phần chính, phần lớn (cache) lấy qua `ccm:prefs-get` lazy; (4) `ccm.http.env:<dir>` có thể chứa secret: chuyển vào vault (keyring) ngay khi migrate, không để trong `prefs.json`; (5) giữ tên key cũ vĩnh viễn, không đổi tên ở P12; (6) golden chỉ lấy test model thuần trong `workspace.test.ts` (split tree, tab, undo), phần UI không; (7) commit file TS sinh từ ts-rs + test kiểm không lệch.
- Xong thêm: SPEC-00 (313), SPEC-01 (563, 14 WP), SPEC-07 (610, WP-07.0 đến 07.14), SPEC-09 (697, 15 WP). Đang chạy: SPEC-05, SPEC-06, SPEC-10, SPEC-08a (P4 đến P7). Kế: SPEC-08b (P8 đến P11).
- Câu hỏi vòng 3 thêm: (a) SPEC-07 Q1: Layout preview là ảnh PNG từ preview server, Flutter preview là danh sách + điều khiển device, không cần engine web → đề xuất port native (tiết kiệm 60 đến 150 MB mỗi lần mở), ngược V1-3; (b) SPEC-09 Q1: host-core chung process với UI nên "UI ≤ 250 MB" cần định nghĩa: tổng process app hay trừ phần host; (c) mac Preview bundle id khác thì không đọc localStorage cũ (đã có prefs ở P1 nên chỉ ảnh hưởng nếu migrate chưa chạy).
- `docs/perf/README.md` nhắc `scripts/perf-bench.mjs` nhưng file không có (WP-09.8a viết lại).
- SPEC-05 xong (492, WP-05.0 đến 05.14 + 05.U). Câu vòng 3: (d) không pin git rev Zed được như V1-1: gpui-kit 0.13.0 dùng crate `gpui-pre =0.3.16` (snapshot zed@344bcda 06/12/2026) → đề xuất pin cặp gpui-kit 0.13.0 + gpui-pre 0.3.16, vá IME qua `[patch.crates-io]`; (e) toast hiện chỉ có nút, ô reply bằng chữ có thêm không (SPEC-05 Q4); (f) bản chính Windows chưa ký code, có mua cert Authenticode không (Q5). `terminal_view` Zed là GPL-3.0 → không dùng; `cargo deny check licenses` ở WP-05.0.
- Đang chạy: SPEC-06, SPEC-10, SPEC-08a, SPEC-08b.
- SPEC-06 xong (699, 22 WP). Câu vòng 3: (g) có tài khoản Apple Developer (Developer ID) chưa (bản mac hiện ký ad-hoc, không notarize, `tauri.release.json:34-37`); (h) STTextView là GPLv3 hoặc thương mại 25 EUR → mua hay tự viết TextKit 2; (i) Preview mac bundle id riêng `dev.ccm.monitor.preview`?; (j) reattach PTY sau sleep/wake (đổi hành vi); (k) feed Sparkle / updater ở orrery.jinvu.vn hay GitHub Releases. Rủi ro: đổi ad-hoc sang Developer ID có thể mất quyền đọc Keychain vault (SPEC-10). Xung đột RAM: 6 pane × 25 MiB + host 100 MB > 250 MB. Đường dẫn Swift lệch giữa SPEC-00/03/04, chốt theo SPEC-06 mục 1.2.
- SPEC-10 xong (444, 14 WP). Sửa chốt main (4): `ccm.http.env:<dir>` chỉ là tên môi trường (`HttpPanel.vue:32-36,66`), không phải secret → giữ trong `prefs.json`. Phát hiện: updater tự viết hỏi GitHub `releases/latest`; `semver.rs:5-12` cắt `-preview.N` (WP-10.3 sửa trước Preview); updater 4.0/4.1 không kiểm OS tối thiểu → user macOS 11 đến 14 có thể bị nâng lên 5.0 cần macOS 15 (đề xuất 4.2.0 kiểm `minOs` + chờ 45 ngày). Câu vòng 3: (l) ký Windows bằng gì (Azure Trusted Signing / OV / EV); (m) ngưỡng ngày trước khi 5.0.0 thành latest; (n) sau G5 Preview còn dùng thử P6 đến P11 không.
- R1 kiến trúc xong: `reviews/R1-architecture.md` (36 finding: 9 Cao, 14 TB, 13 Thấp). Top: PTY không sống qua crash UI (`core-pty/src/server.rs:64,98`, `jobs/windows.rs:36`); ranh giới crate bị phá 5 chỗ (đề xuất crate lá `ui-base`); ~15 dịch vụ nền `App.vue:70-117` chưa có phase; `WorkspaceHost` cài 2 lần → 1 `WorkspaceService` Rust; nhiều instance Vue cùng localStorage; C15 đo 3 kiểu. Câu mới cho chủ nhân: giữ terminal khi crash, dời mốc thay bản chính G5 → G7.
- SPEC-08b xong (1038 dòng, 49 WP; parity P8 136, P9 79, P10 119, P11 90). Settings thật 10 trang (`core/lib/uiTypes.ts:13`). Q8.2 main đã kiểm: hàng đợi prompt chỉ điền, không Enter (`features/workspace/composables/term/useTermQueue.ts:22,29`) → không thêm ngoại lệ. Q9.1 preview A/B chờ chủ nhân (đề xuất B port native).
- Đang chạy: SPEC-08a, R1 test + dữ liệu. Kế: R1 độ phủ (sau 08a), rồi agent sửa gộp theo R1, rồi trang duyệt vòng 3, rồi R2.
- SPEC-08a xong (1 671 dòng; parity P4 118, P5 200, P6 186, P7 133; 62 WP; 42 câu hỏi). Lệch cần sửa gộp: SPEC-07 thiếu `embed=view&view=workspace`/`chrome=none`, bridge thiếu `workspace.snapshot`/`menu.queue`, bảng 44 dialog xếp sai phase (AgentChoice, TextCompare, pane log về P7, sót ProjectSwitcher/WorktreeCleanup/WorktreeCompare/DiscardConfirm); SPEC-02 B1 thiếu module P4 đến P7; SPEC-04 thiếu code editor/minimap/code view ảo; SPEC-09 QA-MON-10 sai (share mode chỉ che tooltip, QR, notification); Mission Control không còn trong next (chỉ PaneOverview). Câu chủ nhân: Q4-2 chỗ rename/note session sau khi bỏ AgentMap (đề xuất Sheet chi tiết); Q6-1 ExplorerDrawer P5 hay P6. Đề xuất crate `core-syntax` (tree-sitter Rust).
- Đang chạy: R1 test + dữ liệu, R1 độ phủ.
- R1 test + dữ liệu xong: `reviews/R1-testing-data.md` (32 finding: 10 Cao). Main đã kiểm R1B-01: bug có sẵn `apps/shell/src/vault.rs:172-180` (đọc Keychain lỗi → tạo master key mới đè, mất secret `o1:`) → sửa ở 4.2.0.
- Main viết `reviews/RESOLUTIONS-R1.md` (X1 đến X22) làm chuẩn chung cho vòng sửa. Chờ R1 độ phủ rồi giao 3 agent sửa: A (PLAN, SPEC-00..04), B (SPEC-05, 06, 07, 10), C (SPEC-08a, 08b, 09).
- R1 độ phủ xong (`reviews/R1-coverage.md`: 392/395 component, 404/404 kênh). RESOLUTIONS thêm X23 đến X26.
- Đang chạy 3 agent sửa: A (PLAN, SPEC-00..04), B (SPEC-05, 06, 07, 10), C (SPEC-08a, 08b, 09). Ghi kết quả `reviews/R1-applied-{A,B,C}.md`.
- Trang vòng 3 (21 câu): `.planning/site/public/migrate-engine/r3/index.html`, live `https://orrery.jinvu.vn/migrate-engine/r3/`, text copy bắt đầu "Orrery đổi engine UI, trả lời vòng 3:". Đã báo Telegram.
- Kế: sửa xong → review vòng 2 (2 agent: kiến trúc + nhất quán, test + độ phủ) → áp câu trả lời vòng 3 → bản cuối.
- 08a/08b: đường dẫn Swift đổi theo SPEC-06 1.2 (main, sed).
- Fix A xong (`reviews/R1-applied-A.md`): SPEC-00 bảng phụ thuộc mới (ui-base, core-prefs, term-proto, core-syntax), SPEC-01 WP-01.V vault + WP-01.17 giữ session + mục 13 P4.0 22 dịch vụ, PLAN mục 11 'Chờ chủ nhân'. Đã chuyển 6 điểm khớp cho agent B.
- Fix B xong (`reviews/R1-applied-B.md`). Main duyệt 4 thay đổi ngoài bảng: app mac nghe socket plugin Tauri `/tmp/dev_ccm_monitor_si.sock`; asset 5.x đổi tên dạng `_` để updater 4.0/4.1 chỉ khớp asset cầu 4.2.N (cả Windows); login item mac giữ LaunchAgent plist (không SMAppService); SPEC-07 1 webview fallback vẽ nhiều vùng pane (`SetWindowRgn` / mask, spike S5.13). Còn lệch cho vòng sau: SPEC-08a `embed=pane` nhiều webview, SPEC-09 thêm lệnh `vm`/`menu`/`status-item`/`answer`/`notify-log` + tên cấu hình E2E vs QA.
- Chủ nhân bảo sửa bug vault ngay: agent opus đang sửa `apps/shell/src/vault.rs` + test.
- Review R2 đang chạy: `reviews/R2-consistency.md`, `reviews/R2-testing-coverage.md`. Xong → gom câu hỏi mới vào trang duyệt (chủ nhân dặn) → sửa vòng 2.
- 09/12: commit + push nhánh feat/new_engine_ui: 41545980 fix vault, a709ce1f planning, 5a41528a site. Chủ nhân dặn commit push dần: mỗi đợt xong (R2, sửa R2, bản cuối) commit + push tiếp.
- R2 xong: `reviews/R2-consistency.md` (29: 8 Cao), `reviews/R2-testing-coverage.md` (22: 4 Cao). Trang r3 thêm 9 câu (tổng 30), đã deploy. `reviews/RESOLUTIONS-R2.md` (Y1 đến Y18). Đang chạy 3 agent sửa R2 (A: PLAN + 00..04, B: 05/06/07/10, C: 08a/08b/09).
- Chủ nhân 09/12: làm thật kỹ plan / spec / phase để sau chỉ code + test + review một mạch. Thêm sau khi sửa R2:
  1. R3 review: nhất quán cuối + "sẵn sàng thực thi" (mỗi WP đủ file chạm, bước, test, điều kiện xong, phụ thuộc, nền tảng, S/M/L).
  2. `WP-INDEX.md` + `wp.json` (mọi WP mọi spec, đồ thị phụ thuộc, script kiểm vòng / tham chiếu treo).
  3. `EXECUTION.md`: thứ tự chạy từng phase, mẫu prompt giao agent code, lệnh cổng, nhịp commit / push, pipeline.json cho pha code.
  4. Áp 30 câu trả lời vòng 3 khi chủ nhân gửi.
- Fix R2 C xong (`reviews/R2-applied-C.md`), Fix R2 B xong (`reviews/R2-applied-B.md`). Chờ Fix R2 A. Việc dồn cho R3: SPEC-09 ghi tên build QA ở 4.5 + cột `applies_embed` trong CSV WP-09.0; câu mới cho chủ nhân: bỏ đường nâng cấp thẳng 4.0/4.1 lên 5.0 (SPEC-10 Q11), `bridgeAgent` (08a/09, có thể trùng câu `e2eAgent`). Vault đã sửa (41545980) → WP-01.V xong.
- Fix R2 A xong (`reviews/R2-applied-A.md`): SPEC-01 mục 13 D1 đến D25 (cột id camelCase), WP-02.0f khung ffi-swift, façade SPEC-00 5.3. Còn: 08a SVC-004→D23, SVC-007→D24, SVC-020→D25; DECISIONS R2A-24.
- R3: `reviews/R3-readiness.md` (57 WP chấm, 17 dưới 8, 4 Cao), `WP-INDEX.md` + `wp.json` + `scripts/wp-index.mjs` (267 WP, 31 lỗi). Trang r3 thêm 4 câu (34). `reviews/RESOLUTIONS-R3.md` (Z1 đến Z10). Đang chạy: sửa R3 A/B/C + viết EXECUTION.md.
- Fix R3 B xong (`reviews/R3-applied-B.md`). EXECUTION.md xong (474 dòng). Dồn cho lượt chốt cuối: script `wp-index.mjs` nhận `win, mac` → `both`; EXECUTION thêm `app/web/{host,pool,slot,region,bridge,keys,stats}.rs`, `app/overlay/*.rs` (SPEC-05 1.2); WP-07.10 trùng WP-08.P5.15 (Browser pane): 07.10 giữ WebHost, 08.P5.15 phần UI; pipeline cũ v110-modules còn running (hỏi chủ nhân).
- 09/12: Sửa R3 A/B/C + đồng bộ cuối xong. `node scripts/wp-index.mjs --quiet`: 269 WP, 0 lỗi (any 176, win 38, mac 43, both 12). `EXECUTION.md` 474+ dòng sẵn sàng.
- TRẠNG THÁI: plan / spec / phase đã sẵn sàng thực thi. Chờ chủ nhân: 34 câu trang r3 (đặc biệt `agentBuild`), đóng pipeline cũ v110-modules. Có câu trả lời → áp vào DECISIONS + spec (agent), chạy lại wp-index, rồi `pipeline.mjs init native-ui` theo EXECUTION mục 8 và bắt đầu P0.
- 09/12: Chủ nhân trả lời 34 câu r3 (`reviews/ANSWERS-R3.md`), áp xong (`ANSWERS-applied-A/B/C.md`). Ngoại lệ #10 toast reply vào `docs/core-principle.md` + CLAUDE.md; `.jin/config.json` `build.agentBuild=true`. Pipeline cũ v110-modules đã finish. `wp-index`: 0 lỗi (P4.0 6, P4 19, P9 11 WP).
- Còn chờ: C10/C22 mâu thuẫn (crash không giữ terminal / buộc thoát giữ), đã hỏi Telegram kèm nút. Rủi ro: mac ký ad-hoc có thể bị chặn notification (`UNErrorDomain error 1`) nên ô reply mac phải đo ở WP-06.9 trước. Đề xuất chưa chốt: updater mac kiểm thêm Ed25519, feed `latest.json` `darwin-*`.
- 09/12: Chốt C10/C22: bỏ giữ session PTY (`reviews/C10-C22-applied.md`), bỏ S8 + WP-01.S8, WP-01.17 thu gọn. Không còn câu chờ. 269 WP, 0 lỗi. Pipeline `native-ui` init (27 pha). Bước kế: P0 theo EXECUTION mục 9.
- [x] 2026-12-09 16:12 Handoff mới: `.planning/HANDOFF-2026-12-09-1612.md` (HANDOFF cũ chuyển `.planning/archive/`).
- 09/12: P0 bắt đầu (pipeline start P0). Lượt 1 mac đang chạy: WP-06.S6 (opus), WP-03.S2 (sonnet), WP-09.17 (sonnet). Lượt 2: WP-07.0@mac, WP-06.S7, WP-09.8a.
- WP-09.17 ĐẠT sonnet, test gate.test.mjs 12 pass, G0 --dry đúng (MISSING chờ spike). Spec sai ghi trong report: tên file kết quả theo EXECUTION 6.1; tên CLI e2e/perf là giả định, sửa gates.json khi WP đó xong.
- 09/12: keychain gộp 1 item (9c061bda) + ký mac cert tự ký (539cab6e), secret GitHub MAC_SIGN_P12_* đã đặt. Lượt 2 P0: WP-07.0@mac, WP-06.S7 đang chạy; WP-09.8a chờ slot.
- WP-03.S2 ĐẠT sonnet (phần agent), bench đủ; đề xuất C ABI + CG + feed trực tiếp IO thread; SPEC SAI SPEC-06 2.5 / SPEC-03 4.2 (gom display link vượt 16 ms), chờ duyệt G0.
- WP-06.S6 ĐẠT opus, cargo 9 pass, xcodebuild 11 pass, 6/7 kịch bản; huỷ async cần CancelToken (UniFFI 0.33 không drop future); SPEC SAI SPEC-06 2.4, 2.6; chờ duyệt G0. Trace 11 MB không commit.
- WP-09.8a PARTIAL sonnet: apps/e2e-native/perf (sampler, soak, report), test 15/15, chạy thử 2 phút trên 4.1.x mac host idle 109 MB. Còn: crate perf-probe (sau WP-01.0), soak 1 giờ baseline Win + mac, sampler Windows chạy thật.
- Hàng đợi mac kế (chủ nhân 09/12: chạy tiếp các gói còn lại): WP-EX.1 wp-next.mjs, WP-EX.2 native-arch-check.mjs, WP-02.6 golden, WP-03.S3@mac IME; sau WP-01.0: WP-02.1, WP-02.5, crate perf-probe (09.8a). Push khi working tree có file agent đang sửa: fetch, kiểm không ahead/behind rồi push thẳng.
- WP-01.0 ĐẠT opus: crate host-core (HostUi 27 hàm, WorkspaceAction 38) + layer-rules, 22 test, clippy sạch; shell 2 fail có sẵn (shim run_auth, pty_tests) không do WP. Spec sai nhỏ: run.reinstall ở remote/confirm.rs:8; file chạm thiếu host-core/tests, apps/shell/Cargo.lock.
- WP-06.S7 phần agent ĐẠT sonnet: 26 test + bench 7/7 (mở 20k dòng 9 ms, gõ p95 5,8 ms, cuộn max 13,8 ms); cần QA tay IME ở G0; phát hiện: width container cố định, multi-cursor tự viết, editor còn ~22 người-ngày.
- WP-10.3 ĐẠT sonnet: updater prerelease, min-macos (sysctl, fail-closed), asset 5.x exact, feed-* + kiểm host từng redirect; core-desk update 31 + shell update 12 xanh; review sonnet 2 MED đã sửa. 3 fail có sẵn preview::wt_sweep.
- WP-EX.1 ĐẠT sonnet: scripts/wp-next.mjs (12 test), chọn WP sẵn sàng theo máy, parse file chạm từ SPEC. WP-01.V đánh done (41545980).
- WP-01.1 (CP) chờ WP-02.1 xong (cùng Cargo.lock); lưu ý 01.1 dời vault.rs phải dời kèm secret_store.rs (9c061bda).
- WP-02.1 ĐẠT sonnet: crate ui-api, 37 test, registry 404 kênh (2 typed cmdhist, 402 legacy). Spec sai: SPEC-02 A4 ApiError vs SPEC-00 UiError (theo SPEC-00, alias); cmdhist-remove + glue register thuộc WP-02.3. WP-01.1 giao opus.
- WP-07.0@mac PARTIAL sonnet: harness + 8 test, 11/13 kịch bản có số (S5.1 frame max 16,9 ms, S5.4 overlay SwiftUI đủ, không cần cách a). Chờ lần chạy nền S5.8 invoke p50/p99, S5.10 RAM; cần quyền Screen Recording cho kiểm ảnh, S5.9 cần 2 màn. SPEC SAI SPEC-07 S5.12 cổng 4317 vs 4399.
- WP-03.S3@mac phần agent ĐẠT sonnet: 21 test, mô phỏng Telex/VNI khớp 100% trên SwiftTerm/TextKit 2/NSTextField; vá 3 lỗi SwiftTerm (unmarkText đổi bộ gõ, mất focus giữa composition, Enter trước preedit) cần port WP-03.10M + PR upstream. Chờ QA tay G0.
- WP-02.6 phần web ĐẠT sonnet: spike proxy asserted 45/45, truth độc lập precision 97,8%, recall 100%; review sonnet 3 MED đã sửa; golden --check ok, vitest golden 6/6, web 3741 xanh. Còn golden.rs khi có crate core-vm.
- WP-EX.2 ĐẠT sonnet: scripts/native-arch-check.mjs (8 test), repo 53 file 0 vi phạm; --all 34 vi phạm crate cũ (không sửa). WP-04.1 giao sonnet.
- WP-01.1 PARTIAL opus: dời 24 file sang host-core, shell 705 + host-core 88 test (= 797 baseline), E2E t1 24/33 bằng baseline. Vault/secret_store/legacy dời ở WP-01.7. Sự cố: commit be2e2b2e (07.0@mac) gom nhầm 24 rename đã stage, HEAD không build tới commit này; từ nay main chạy git diff --cached trước mỗi commit.
- WP-04.1 ĐẠT sonnet: tokens-export (22 id + 4 alias, 230 khoá x 24 tập), verify CDP 2943 token khớp ±1/255, test 15/15. Spec sai SPEC-04 1.4 (type scale, accent-hi, frame.z/size), script theo CSS. WP-02.5 giao opus.
- WP-02.4 ĐẠT sonnet: 9 kênh P4 typed (contract_p4 14 test), inventory legacy 393, ResourceReport core-store + parity TS. Glue register + ResourceReport làm response thuộc WP-02.3.
- [x] 2026-12-09 tối: HANDOFF mới .planning/HANDOFF-2026-12-09-2000.md.
- Chủ nhân 09/12 nhắc: luật code chia module theo feature + tầng, clean, reuse trước khi viết (CLAUDE.md "Cấu trúc code"); mọi prompt giao WP code từ nay ghi rõ.
- 09/12 tối (sau /clear): WP-02.5 agent cũ bị ngắt, crate core-prefs dở 1309 dòng; giao lại opus làm tiếp. Song song: WP-09.12 (sonnet, tài liệu), WP-10.13 lượt P1 (sonnet, tài liệu). Luật chung giao agent lưu bền ở `.planning/native-ui/wp/_common-rules.txt`. Chờ 02.5 xong: WP-02.2, 03.1, 09.1, 04.2, 04.6, perf-probe (cùng Cargo.lock). WP-09.0 để máy Windows.
- 09/12: WP-09.12 + WP-10.13 (P1) phần agent xong, commit d40a7f20 đã push. Chủ nhân nhắc lại 09/12 tối: gói đạt cứ tự commit + push. S5Mac final đang chạy nền (S5.2 no_frame_reply=100, số đo hỏng, cần chạy lại trước G0).
- 09/12: WP-02.5 PARTIAL opus commit 2865ab51 (core-prefs 41 test, shell 707/1 fail sẵn, E2E prefs 8/8 mac). Còn (d) toast > 4 MB, (e) vitest, Replace backup ở Rust. Kênh prefs vào channels.tsv giao WP-02.2. Lượt kế đang chạy: WP-02.2, 03.1, 09.1, 04.2 (sonnet, cùng thêm member apps/core/Cargo.toml).
- 09/12: bug chip 'CLI lệch bản' báo cả khi CLI mới hơn bản verify (claude 2.1.340 > 2.1.289, codex 0.163.0 > 0.162.0). Sửa: chỉ báo khi cũ hơn (core/lib/version.ts isOlderVersion), cả thẻ session. qa 2/2 pass. Chưa commit: chờ chủ nhân.
- 09/12: WP-02.2 ĐẠT sonnet (793442ac): ts-rs 18 type vào packages/shared/src/gen, ts-gen --check trong qa-fast, kênh prefs vào inventory (406). WP-03.1 ĐẠT sonnet (9a154218): crate term-proto 18 test, core-pty 52. Mỗi commit tách Cargo.toml/lock riêng qua worktree tạm + update-index (vì 4 agent cùng sửa lock).
- 09/12: WP-09.1 ĐẠT sonnet (1d643f12): e2e-proto 7 test + schema.json, e2e-host 11 test (token, Origin/Host loopback, sandbox, 1 client), layer-rules 14. Spec sai: test bảo mật ở e2e-host; e2e-host optional dưới feature e2e của app; mask_str tạm chờ ui-base.
- 09/12: WP-04.2 ĐẠT sonnet (1c9cac83): crate ui-base theme 20 test, golden khớp web ±1 kênh. SPEC SAI SPEC-04 1.7 '24 tập pass contrast': theme cũ trượt 58 ô / 11 tập, mono light 6 ô syn-*; chốt contrast_known.json, cần sửa token nguồn trước G2. Đang chạy: WP-03.3, 09.3, 04.6.
- 09/12: WP-09.3 ĐẠT sonnet (2d1e83b0): apps/e2e-native runner (sandbox, WS client, báo cáo, flaky.lock), 15 test, mẫu --stub pass 2 skip 1. package-lock thêm workspace @ccm/e2e-native.
- 09/12: WP-03.11 PARTIAL sonnet (9b89fdf2): ui-base::term_palette 10 test (26 id x 2 scheme, contrast >= 4,5). SPEC SAI vị trí term-core/src/palette.rs; nối term-core sau khi WP-03.3 xong (main làm: dep ui-base + pub use ui_base::term_palette as palette).
- 09/12: WP-04.6 PARTIAL sonnet (621aa80b): ui-base::i18n 16 test, i18n-export --check 8452 khoá x 2, golden 4381 case vue-i18n 11.4.13, lint-ui-strings. Còn owners.json; main nối check vào qa-fast. Còn chạy: WP-03.3.
- 09/12: WP-03.3 ĐẠT sonnet (97b2c15d): crate term-core 22 test, bench LineCounted +0,4%, TermModel +4,9% (16 MiB). Bug upstream vte 0.15.0 advance_partial_utf8 mất byte khi UTF-8 cắt giữa 2 chunk: TermModel::feed giữ đuôi; WP-03.2 phải feed qua TermModel. SPEC SAI SPEC-03 2.4 (cuộn nội bộ không qua Handler). WP-03.11 nối term_core::palette (444cdc5d) → done.
- [x] 2026-12-09 khuya: HANDOFF mới .planning/HANDOFF-2026-12-09-2200.md.
