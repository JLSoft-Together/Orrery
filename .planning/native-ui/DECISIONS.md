# DECISIONS: đổi engine UI sang native

Nguồn: chủ nhân trả lời 2 vòng (09/12/2026). Vòng 2 qua trang `https://orrery.jinvu.vn/migrate-engine/`. Cột "Sửa sau review" ghi chỗ review R1 / R2 / R3 đề xuất sửa (R2A-24, R3-12); câu hỏi ở trang `https://orrery.jinvu.vn/migrate-engine/r3/` (34 câu). Vòng 3 chủ nhân đã trả lời (09/12/2026), cột "Chốt R3" ghi số câu C<n> của `reviews/ANSWERS-R3.md`.

**Ưu tiên số 1 (chủ nhân, 09/12/2026): hiệu năng phải nhanh, mượt và ổn định.** Khi phải đánh đổi giữa hiệu năng / ổn định và tính năng, độ giống bản cũ, tốc độ làm hay độ đẹp code thì chọn hiệu năng / ổn định. Cụ thể: không chặn UI thread (IO, parse, diff, git, FFI chậm đều chạy nền); khung hình ổn định 60 fps khi cuộn, resize, gõ phím; gõ phím tới hiện chữ < 16 ms, mở app < 1,5 s; không rò RAM / handle qua soak 8 giờ; không crash, lỗi phải bắt và hồi phục được; mọi WP chạm đường nóng (terminal, list dài, event stream, render) có test hoặc benchmark đo được, hồi quy hiệu năng là lỗi chặn cổng như lỗi chức năng.

| # | Câu hỏi | Chốt | Hệ quả cho plan | Sửa sau review | Chốt R3 (`reviews/ANSWERS-R3.md`) |
|---|---|---|---|---|---|
| V1-1 | Engine Windows | **GPUI** + gpui-component, pin theo cặp phiên bản | Rust thuần, gọi crate core trực tiếp | X21: không pin được git rev repo Zed; đề xuất pin cặp **gpui-kit 0.13.0 + `gpui-pre =0.3.16`**, vá IME qua `[patch.crates-io]` (SPEC-05 WP-05.0, `GPUI_PIN.md`). câu `gpui` | C8: pin cặp gpui-kit 0.13.0 + `gpui-pre =0.3.16` |
| V1-2 | Chiến lược | **Strangler có webview fallback** | Phần chưa port mở trong webview; port xong gỡ | | C9: webview fallback strangler giữ tạm tới P12 |
| V1-3 | Phần giữ webview lâu dài | **Browser pane, Layout / Flutter preview, Disk treemap** | Cần webview host bền vững trên cả 2 nền tảng | Câu `preview`: đề xuất port native Layout / Drawable / Flutter preview, treemap vẫn webview | C3, C9: **chỉ còn Browser pane**; Layout / Drawable / Flutter preview và Disk treemap / sunburst port native |
| V1-4 | Thứ tự nền tảng | **Song song Windows + macOS mỗi phase** | Mỗi gói việc có 2 nửa Win / mac, nghiệm thu cùng lúc | Câu `gateSplit`: đề xuất nền tảng xong trước được làm tiếp phase sau, lệch max 1 phase | C34: lệch max 1 phase |
| C1 | Office 3D, Agent Map / Quỹ đạo | **Bỏ hẳn** | Không port; gỡ khỏi app ở P12; BoardCard vẫn sống trong Monitor | Câu `rename`: đổi tên / ghi chú session ở sheet chi tiết session | C4: đổi tên bấm tên trên card Monitor / rail, ghi chú qua menu chuột phải; bỏ Sheet chi tiết. C26: chip tài khoản ở footer / rail |
| C2 | Giao diện | **Chỉ next (Mist)** | classic không có trên native | |  |
| C3 | Theme | **Giữ đủ theme đang có**: 7 palette next (mist, graphite, mono, galaxy, orrery, random, custom) + 15 theme cũ = 22 theme chọn được + 4 alias (nebula, aurora, dawn, console-next trỏ về theme gần nhất) | Xuất token mọi theme từ CSS sang JSON; theme cũ áp lên khung next | X26: bản chốt ban đầu ghi "23" (8 palette next + 15 cũ), đếm code ra 22 + 4 alias. câu `themes` (đề xuất 22 + 4 alias) và câu `legacyShape` (đề xuất chỉ áp màu) | C1: 22 + 4 alias. C2: **15 theme cũ áp cả màu + hình** (bo góc, mật độ, khoảng cách, viền), token có nhóm shape theo theme |
| C4 | Hiệu ứng | **Bỏ lottie, giữ sao tĩnh** | Icon + animation native ngắn thay lottie; sao Galaxy vẽ tĩnh, dừng khi ẩn | |  |
| C5 | Font | **Giữ đủ ~20 họ OFL bundle** | Đóng font vào app, không tải mạng | Đếm thật 19 họ (SPEC-04 mục 2) |  |
| C6 | macOS tối thiểu | **macOS 15 Sequoia** | Dùng Observation, SwiftUI 6 API mới nhất | |  |
| C7 | Terminal macOS | **SwiftTerm** | 2 emulator khác nhau → logic phân tích terminal (menu, shell marks, problems, link) dời về Rust chạy trên stream PTY, không phụ thuộc renderer | | C7: không tự gắn lại terminal sau sleep / wake |
| C8 | Code editor macOS | **Spike rồi chọn** (STTextView vs TextKit 2) | Cổng ở P0 | Câu `editor`: đề xuất mua license thương mại STTextView nếu S7 đạt, không thì TextKit 2 | C9: **TextKit 2 tự viết bằng Swift**, bỏ STTextView; S7 chỉ còn TextKit 2 |
| C9 | Titlebar | **Titlebar hệ thống** | Bỏ caption tự vẽ trên Windows, bỏ overlay mac | |  |
| C10 | Menu bar macOS | **Menu đầy đủ** | Mọi lệnh có phím tắt có trong menu | |  |
| C11 | Đọc màn hình | **Bàn phím đủ, đọc màn hình cơ bản** | VoiceOver đủ trên mac; Narrator mức GPUI cho phép | |  |
| C12 | Phát hành trong lúc port | **Kênh Preview riêng, tới P4 mới thay bản chính** | App "Orrery Preview" cài song song | PLAN giữ mốc G5 (Monitor + Workspace native); review R1A đề xuất cân nhắc G7. câu `switch` (đề xuất G5) và `previewAfter` | C12: giữ G5. C13: sau G5 **dừng Preview**, P6 đến P11 phát thẳng bản chính. C23: không gắn chéo kênh PTY, đóng terminal cũ, khôi phục `--resume` |
| C13 | App id + data dir | **Giữ nguyên** (`dev.ccm.*`, `ccm`, "Agent Monitor") | Không migrate thư mục; Preview phải chia sẻ data an toàn với bản Tauri đang chạy | Câu `bundle`: đề xuất bundle id Preview mac riêng `dev.ccm.monitor.preview`, data dir và keyring dùng chung | C14: bundle id Preview mac `dev.ccm.monitor.preview`. C28: login item trỏ sang Preview |
| C14 | Update Windows | **cargo-packager-updater** (NSIS) | mac Sparkle 2 | | C18: **không Sparkle**, mac giữ updater tự viết (`update_host.rs`), ký ad-hoc, không notarize. C17: Windows **không ký** code. C19: GitHub Releases |
| C15 | Ngưỡng thay bản chính | **UI ≤ 250 MB, CPU khi ẩn < 1%** + gõ phím tới hiện chữ < 16 ms, mở app < 1,5 s | Đo 8 giờ, 6 pane terminal, cửa sổ ẩn | X7: một định nghĩa ở SPEC-09 mục 6.1, đo private bytes process app (host + UI); đề xuất A ≤ 350 MB, phần UI (A1) ≤ 250 MB, webview tính riêng, không tính `orrery-core` và CLI agent; Y9: soak 2 lượt QA / release. câu `ram` | C11: A ≤ 350 MB (host + UI), A1 ≤ 250 MB |
| C16 | Test UI trên CI | **Chỉ chạy trên máy** | `npm run qa` mở rộng cho native; CI chỉ build | Câu `agentBuild`: đề xuất agent được tự build debug / QA và chạy E2E nhóm của WP trên máy; câu `machines` | C31: **agent tự build debug / QA + E2E nhóm WP**. C20: `--os-input` chạy đêm. C29: đủ máy. C32: duyệt ảnh từng màn khi xong |
| C17 | Thứ tự port P4 đến P11 | **Theo đề xuất** | Monitor + rail, Workspace + terminal, Files, Git, Agent tools + palette, Run + Devices, Settings + Telegram + Remote, Disk + Usage + History | Câu `buildCleanPhase`: đề xuất dời BuildClean lên P9 cùng Run | C33: BuildClean dời lên P9 |

Ngoài bảng: C5 Settings 10 trang, cửa sổ riêng 1040x760; C6 thêm ô gõ chữ trả lời trên notification (ngoại lệ #10 `docs/core-principle.md`, chữ gõ vào pane + Enter qua cùng đường input như nút Send của Inbox); C15 bắt buộc qua 4.2, chờ 45 ngày; C16 hạ về 4.2 không tự động; C21 vault (commit `41545980`) phát hành trong 4.1.x kế tiếp; C24 share mode giữ như 4.1.x; C25 E2E không gõ vào pane Claude / Codex; C27 chip Inbox đầu Monitor + chân rail; C30 fixture chỉ trên máy.

**Chốt C10 / C22 (09/12/2026):** C10 `grace` mâu thuẫn C22 `forceQuit`; chủ nhân chốt: **PTY không giữ terminal khi app crash lẫn khi buộc thoát, bỏ hẳn chế độ giữ session**. `orrery-core` chết theo app như bản Tauri hiện tại (stdin EOF thì đóng mọi PTY); mở lại app khôi phục bằng `--resume` như 4.1.x. Bỏ spike S8, 01.S8, `CCM_PTY_GRACE`, `pty-session.json`; WP-01.17 thu gọn thành "PTY đóng cùng app, khôi phục `--resume`". `instance.json` / single instance (`core-instance`) giữ nguyên. Không còn câu chờ.

## Lịch sử sửa

- R3, 09/12/2026: áp R2A-24 + R3-12 (Z5): thêm cột "Sửa sau review"; V1-1 đổi "pin git rev repo Zed" thành pin cặp phiên bản, trỏ X21 + câu `gpui`; C3 đổi "23 (8 palette next + 15 theme cũ)" thành 7 palette next + 15 theme cũ = 22 + 4 alias, trỏ X26 + câu `themes`, `legacyShape`; C12 trỏ câu `switch`, `previewAfter`; C15 trỏ X7, Y9 + câu `ram`; thêm dấu câu chờ cho V1-3, V1-4, C1, C8, C13, C16, C17.
- Áp trả lời R3, 09/12/2026: thêm cột "Chốt R3" (C1 đến C34 của `reviews/ANSWERS-R3.md`), đoạn câu ngoài bảng, dòng còn chờ C10 / C22; bỏ nhãn chờ của các câu đã trả lời.
- Chốt C10/C22, 09/12/2026: không giữ terminal khi crash lẫn buộc thoát, bỏ chế độ giữ session (`reviews/ANSWERS-R3.md` mục "Chốt C10 / C22", chi tiết `reviews/C10-C22-applied.md"): đoạn "Còn chờ" thành "Chốt C10 / C22".
- Ưu tiên hiệu năng, 09/12/2026: chủ nhân chốt ưu tiên số 1 là hiệu năng nhanh, mượt, ổn định; thêm đoạn ưu tiên + mục review "Hiệu năng / ổn định".

## 2026-12-15 (chủ nhân)
- Hoàn tất bỏ webview: app không còn webview. Layout / Flutter preview và Disk treemap port native. Browser pane bỏ, link mở bằng trình duyệt hệ thống. Thay quyết định cũ "giữ webview lâu dài cho Browser pane, Layout / Flutter preview, Disk treemap".
- Giữ nền tảng: Windows GPUI, macOS SwiftUI (không đổi mac sang GPUI).
- Tham khảo Orca (`.planning/research/orca/`, plan `.planning/PLAN-orca-ui.md`): chỉ áp vào bản native (GPUI / SwiftUI), không sửa UI Vue nữa.
- Desktop ghép desktop (nhiều máy trong 1 cây máy > project > worktree > session), ghép như điện thoại (QR / mã, LAN hoặc relay E2E). Cần ghi ngoại lệ core principle mới trước khi code.
- Giữ các theme hiện có (chủ nhân trả lời "giữ"). Phong cách đơn sắc kiểu Orca chỉ áp cho chrome / mật độ / elevation, không xoá theme.
- Session: mặc định terminal, 1 phím chuyển sang chat view của cùng session (composer dưới).
- 2026-12-15 (O11): chủ nhân duyệt ngoại lệ core principle số 16, desktop ghép desktop (`docs/core-principle.md`, `SPEC-11-desktop-pairing.md`). Spec sửa theo `.planning/PLAN-orca-ui.md`: SPEC-04 (O4 O5 O6), SPEC-08a (O1 O2 O3 O8 O10 O13), SPEC-08b (O7 O9), SPEC-09 (O6 O14). Ý tưởng từ Orca (MIT), không lấy code. Giữ: theme, terminal mặc định, role view / chat / full, relay tự dựng không tài khoản.
- SPEC-11 chốt 3 câu (2026-12-15): máy desktop mới ghép mặc định role `full`; bản đầu cho mở session agent mới trên máy kia (host picker, chỉ role full); dùng chung relay của điện thoại.
- Chủ nhân 2026-12-15: cần thiết cứ fork cách làm của Orca (MIT, giữ notice, ghi nguồn), port sang Rust / GPUI / SwiftUI / Flutter.
- Chủ nhân duyệt wireframe Orca bản đầu (2026-12-15): làm theo đúng 4 màn wireframe-orca.
- 2026-12-15 Nhãn "thiếu MCP" + nút "Nạp lại MCP": chỉ làm ở native, ghi vào SPEC-08a P5.5a (PHD-015, PHD-014), gói WP-08.P5.6/P5.9/P5.13.
- 2026-12-15 Chủ nhân: dựng sớm khung app native mac (SwiftUI) theo wireframe Orca, chạy song song P1, để xem UI mới sớm; dữ liệu tạm qua core-serve dev + demo-fixture, FFI thay sau.
- 2026-12-15 Chủ nhân: dựng khung app Windows GPUI (apps/win) theo wireframe Orca song song với khung mac; dev + chụp QA trên mac qua backend gpui macos, kiểm Windows sau.
- 2026-12-15 Chủ nhân: theme galaxy bản native nền đen thuần #000, không sao, không trang trí.
- 2026-12-15 Chủ nhân: thu nhỏ thụt lề (indent) mỗi tầng cây rail để tên session rộng hơn; token chung treeIndent; thiếu chỗ thì ẩn tag model trước, giữ tuổi.
- 2026-12-15 Chủ nhân: panel danh sách file bên trái của diff chiếm nhiều chỗ, phải kéo chỉnh được: mặc định hẹp ~220, min 160, max 45%, nhớ độ rộng, thu gọn được; áp cả cây Files; component kit ResizableSplit dùng chung.
- 2026-12-15 Native: lượt xong có file sửa thì chỉ hiện nút Xem thay đổi (toast + chip pane header + card Inbox), không tự mở tab Changes / file.
- 2026-12-15 Chủ nhân: dòng diff tô màu phải full width (gutter tới mép phải), bo góc 0, các dòng liền nhau không khe; áp cả dòng chọn / highlight.
- 2026-12-15 Chủ nhân: nút bo góc bị 2 vạch thẳng ở hai đầu; mọi control bo góc dùng 1 shape cho nền + viền + clip, không border chữ nhật / thanh chỉ báo rời.
- 2026-12-15 Sự cố: agent mac lượt 6 chạy `defaults delete dev.ccm.orrery.shell` = trùng bundle id app Tauri thật -> pref NSUserDefaults của app thật (nếu có, vd vị trí cửa sổ) bị xoá. Từ nay: app mac native bản Debug dùng bundle id riêng `dev.ccm.orrery.shell.dev`; cấm agent chạy `defaults delete` cả domain.
- 2026-12-16 · Chủ nhân chốt: KHÔNG release 4.2.0 / Preview trung gian; làm xong toàn bộ native (bỏ webview, mọi WP P0 đến P12) rồi mới release một lần, vì là bản mới hoàn toàn · thay lộ trình kênh trong SPEC-10 mục 1 · .planning/PLAN-native-continue-1216.md
- 2026-12-16 · Chủ nhân (trước khi ngủ): được release 5.0.0 khi và chỉ khi xong hết (mọi WP P0 đến P12 native mac + win, Compose apps/android theo handoff 2230, release-check xanh, CI xanh). Chưa xong hết thì không release, không tag. G8 cắm lại nhưng chưa chốt mở lại Compose: giữ tạm dừng tới khi chủ nhân trả lời.
- 2026-12-16 · Chủ nhân: G8 sẵn sàng, agent tự test trên G8 (chủ nhân ngủ). Mở lại Compose: làm nốt worktree mc-b8 / mc-c2 / mc-f1 rồi WP còn lại, QA trên G8 bản .dev; không đụng dev.ccm.orrery.remote.

## 16/12 sáng: release sớm
Chủ nhân: xong hết WP P0 đến P12 sớm thì cứ release (5.0.0), không chờ hỏi. Báo dần từng việc qua Telegram.

## 16/12: bo góc theme next giữ 12 / 8
Chủ nhân chọn qua Telegram: theme next (galaxy, orrery, mist...) trên cả win và mac giữ bo góc cũ (tag 6, control 8, card 12, dialog 18), không dùng `FRAME_SHAPE` card 18 / control 12. Theme cũ có khối shape riêng vẫn lấy radius từ shape. Win `ui/shape.rs::radius` trả `Radius::*` khi `Shape::is_frame()`.

- 2026-12-16: core-syntax giữ map scope cũ (Keyword/String/Number/Comment/Type/Func/Var/Punct), không bám shiki; golden shiki chỉ làm sàn hồi quy (FLOORS), không đòi 85%.

- 2026-12-16: editor mac giữ TextKit 1 (NSTextView); S7 đo trên TextKit 1, không bắt buộc TextKit 2 (lệch R3 C9).
- 2026-12-16: Panel mac giữ elevation cũ, không đổi sang chrome WP-04.15 (giữ snapshot cũ); .chromeElevation chỉ dùng cho view mới.
- 2026-12-16: test id Segmented thống nhất kind `kit.segmented.<id>.<value>` cả win và mac (win đổi từ `kit.segment.*`).
- 2026-12-16 · Chủ nhân: làm xong mac trước, win + Compose Android làm sau trên máy Windows. Bỏ ràng buộc lệch max 1 phase giữa 2 nửa (`wp-next.mjs --no-lag`). Manager max 6 agent; nhiều agent cùng apps/mac được, mỗi agent 1 thư mục Feature riêng (đĩa còn ~106 GB, không tách worktree build riêng). WP webview 07.2 đến 07.10, 07.12, 07.13, 06.14 đánh skip theo quyết định bỏ webview.
- 2026-12-16 · Chủ nhân: YAML trong `parse_json_tree` (core-vm) giữ nguyên, không thêm crate yaml. Đừng đề xuất lại.
- 2026-12-17 · Chủ nhân duyệt ảnh: 66 baseline SceneSnapshotTests mac (86e1cb6d), git.diff.inline (733c8a12), git.log (2d724623).

## 2026-12-18 (chủ nhân, trước khi đi ngủ)
- "nhớ UI làm giống hệt Orca cho anh" (https://github.com/stablyai/orca). Nâng từ "hướng Orca" lên GIỐNG HỆT cho bản native: token màu, font, cỡ chữ, khoảng cách, bố cục, trạng thái, chuyển động. Nguồn đối chiếu: mã nguồn Orca commit `d58d4e16` ở `D:\work\ref\orca` (chỉ đọc, không chạy), không đo bằng mắt.
- Main quyết (chủ nhân giao "em tự quyết định đi"), đổi được khi chủ nhân xem:
  - Áp cho Windows native trước, mac theo sau cùng token. UI Vue giữ nguyên như chốt 15/12.
  - Thêm 2 theme `mono-dark` / `mono-light` lấy đúng token Orca, làm MẶC ĐỊNH cho bản native khi người dùng chưa tự chọn; mọi theme cũ vẫn giữ và chọn được (quyết định 15/12). Ai đã tự chọn theme thì không đổi.
  - KHÔNG chép: tên, logo, icon thương hiệu, ảnh, thú cưng, chữ quảng bá của Orca. App vẫn là Orrery. Chép token / cấu trúc / logic thì ghi công MIT trong `THIRD_PARTY_NOTICES`.
  - Tính năng Orrery có mà Orca không có (Quỹ đạo, Disk, Telegram, Remote role...) giữ lại, mặc theo ngôn ngữ giao diện Orca. Tính năng Orca có mà Orrery không có (Bots, Automations, Tasks, browser pane...) KHÔNG làm trong đợt này.
  - Khác nhau giữa Orca và luật cũ (wireframe 15/12, mật độ rail, diff full width, màu trạng thái luôn kèm icon + chữ): phần hình thức theo Orca; luật dữ liệu, an toàn, tiếp cận và các góp ý riêng của chủ nhân (thụt lề hẹp, dòng diff full width) giữ.
- 18/12 main chốt 8 câu của SPEC-12 (chủ nhân giao tự quyết, đổi được):
  1. Theme mới id `neutral-dark` / `neutral-light` (sửa chỗ ghi `mono-*` ở trên: `mono-*` đã tồn tại với màu khác, giữ nguyên). Mặc định chỉ đổi ở bản native, khi người dùng chưa lưu theme.
  2. Titlebar tự vẽ h36: làm thử trước ở OP3; hỏng kéo / snap / DPI thì giữ titlebar Windows tô màu khung.
  3. Changes / Files / Git log vào sidebar phải, vẫn mở thành tab được.
  4. Settings thành trang trong cửa sổ chính.
  5. Terminal 14px, con trỏ khối, dòng 1.0: chỉ cho người chưa chỉnh; dấu tiếng Việt bị cắt thì tăng dòng lên mức nhỏ nhất không cắt.
  6. Contrast terminal giữ 4.5; ANSI giữ màu gốc Orca, test đổi sang kiểm màu SAU `minimum_contrast` (màu người dùng thật sự thấy), không hạ ngưỡng.
  7. Thụt lề cây giữ 10. 8. Màu cú pháp Monaco để sau.
  - Màu chữ Orca không đạt 4.5: dùng màu thay ở SPEC-12a 1.3.
  - LƯU Ý: câu 2 và 4 trái với C9 (titlebar hệ thống) và C5 (Settings cửa sổ riêng 1040x760) chủ nhân chốt trước đó. Main hiểu "giống hệt Orca" (18/12) là yêu cầu mới hơn nên theo Orca; CHƯA được chủ nhân xác nhận riêng. Làm 2 phần này ở commit tách riêng để gỡ được, và hỏi lại khi chủ nhân thức.
- 18/12 chủ nhân nhắc lại: "anh đang đổi hết sạch sang native gpui mà (macos thì swift)". Main áp dụng: app Tauri (`apps/shell`) + UI Vue (`apps/web`) ĐÓNG BĂNG, không thêm tính năng, không làm đẹp; chỉ vá lỗi mất dữ liệu / lộ secret vì đây là bản đang dùng hằng ngày. Gỡ hẳn ở G12 (SPEC-10 mục 1 và danh sách xoá), sau khi bản native dùng hằng ngày được và chủ nhân xác nhận. CHƯA xoá gì. Core Rust còn đọc file của web / packages trong test và token (`themes.json`, `palettes.css`, `keys.en.txt`, `fonts.ts`): phải dời sang nguồn native trước khi xoá.
- Chủ nhân 18/12: "anh có bản build sẵn rồi nên cứ làm đi k cần phải verify tauri với web". KHÔNG chạy test / typecheck / build / QA cho `apps/shell` (Tauri), `apps/web`, `packages/*`; không chờ chúng xanh mới merge hay push. Không thêm tính năng, không sửa giao diện ở đó. Chỉ kiểm native (`apps/win`, `apps/mac`) và core Rust (`apps/core --workspace`). Hệ quả: sửa core có thể làm hỏng bản Tauri mà không ai biết; đổi kênh `ccm:*` hoặc DTO thì ghi vào report. Chưa xoá code.
- 18/12 chủ nhân chốt: "sẽ không build lại tauri nữa em nhé, làm đến khi hoàn toàn thay sang native gpui". Áp dụng: không còn bản Tauri nào nữa, kể cả 4.2.x và bản cầu trong SPEC-10; core được đổi kênh / DTO theo nhu cầu native, không phải giữ cho Tauri (vẫn giữ cho điện thoại và mac). Đích đợt này: app Windows native đủ việc để thay hẳn bản đang cài. Xoá `apps/shell`, `apps/web` vẫn hỏi chủ nhân trước khi làm.
- 18/12 main tự quyết (FIX11A, chủ nhân bảo "em tự quyết"): sidebar phải mặc định ĐÓNG (Orca mở sẵn), vì mở sẵn làm workspace 1280 hẹp từ 954 còn 604; đổi 1 dòng default `RightSide` trong `vm/prefs.rs` nếu chủ nhân muốn giống Orca. Phím: Windows `Ctrl+Alt+B` (KHÔNG dùng Ctrl+B như bản agent đầu, vì Ctrl+B là prefix tmux / phím shell; Orca `Mod+L` = Ctrl+L cũng là phím xoá màn hình của shell), macOS `Cmd+L` đúng Orca. Ctrl+B trong Files / Changes vẫn ẩn hiện danh sách bên trong view.

## 2026-12-18 17:10 xoá Tauri + web

- Chủ nhân: "xoá luôn, git vẫn giữ lịch sử, giờ anh build hoàn toàn bằng native gpui, không maintain bản cũ". Xoá `apps/shell`, `apps/web` (và phần chỉ chúng dùng); không vá 4.1.x nữa. Crate native còn cần thì dời ra trước khi xoá. Đừng đề xuất giữ lại.

## 2026-12-18 tối: không cần asset cầu 4.2.N

- Main quyết (chủ nhân cho tự quyết, Tauri bỏ hẳn): máy 4.1.x lên native bằng bộ cài native (G2 cài đè tại chỗ, giữ dữ liệu); bỏ yêu cầu asset cầu 4.2.N trong release stable. Khoá updater stable: chờ chủ nhân tạo (`cargo packager signer generate`), con không tự tạo.

## 2026-12-20 chủ nhân: Settings thành trang

- "ok settings thành trang luôn đi em": xác nhận câu 4 của SPEC-12 (18/12), thay C5 (Settings cửa sổ riêng 1040x760). Settings là trang trong cửa sổ chính, cột max 720, nav 256, cho cả mac và win.
- Chủ nhân 20/12: "Tối ưu lại UI/UX cho hợp lý, dễ dùng, tránh quá rối (Setting ý)". Trang Settings: gom nhóm theo việc người dùng hay làm, mục nâng cao gập lại, có ô tìm, mỗi hàng 1 nhãn + 1 mô tả ngắn, không trùng mục. Làm ở mac (gói D2) rồi áp cấu trúc nav giống cho win.

## 2026-12-20 main (FIX-B7)

- starsPanels mặc định TẮT theo rule panel solid của CLAUDE.md, chỉ bật khi key `ccm.starsPanels` = "1"; chờ chủ nhân chốt giữ tắt hay bật lại (bật thì phải ghi lại baseline galaxy kit và kiểm bằng mắt).
- 2026-12-22 · Chủ nhân: bài chạy lâu đo RAM / CPU hạ từ 8 giờ xuống **1 giờ** (G5, G12, G14 của GAP win). Dùng `node apps/e2e-native/perf/soak.mjs --hours 1`: ngưỡng RAM và CPU giữ nguyên, độ dốc RAM theo ngưỡng bản ngắn ≤ 4 MB/giờ. Thay mọi chỗ ghi "soak 8 giờ" ở PLAN, SPEC, EXECUTION. Đánh đổi: rò RAM chậm (dưới 4 MB/giờ) sẽ không bị phát hiện.
- 2026-12-22 · Khoá ký bản cập nhật stable: chủ nhân cho con làm khi tới lúc release 5.0.0. Con làm: cài `cargo-packager` 0.11.8, đưa khoá công khai lên biến `ORRERY_UPDATER_PUBKEY_STABLE`, kiểm và chạy build. Chủ nhân tự làm: tạo khoá + đặt mật khẩu, đưa 2 secret `ORRERY_UPDATER_KEY_STABLE` và `ORRERY_UPDATER_KEY_PASSWORD_STABLE`. Con không đọc hay ghi log khoá bí mật.
- 2026-12-23 · Chủ nhân chọn "#2": bỏ yêu cầu khoá ký, updater native kiểm gói bằng SHA-256 như bản 4.1.1 (tin GitHub Releases + digest; ai chiếm được tài khoản GitHub thì thay được cả file lẫn mã). Thay quyết định khoá ký ở dòng trên. Kênh nào có khoá công khai lúc build thì vẫn đòi cả chữ ký (không hạ cấp); không có khoá thì chỉ SHA-256, thiếu SHA-256 vẫn từ chối. dist-native ghi `latest.json` có `sha256` dù không ký.
- 2026-12-24 · Chủ nhân chốt: 4.x trên Windows tự cập nhật lên 5.x từ trong app. Release stable đăng thêm bộ cài dưới tên 4.x `Orrery-Setup-<ver>.exe` (cùng byte, `release-assets-check` bắt trùng sha256), thử bằng workflow `upgrade-check`. macOS vẫn cài tay vì 5.x cần macOS 15. Thay quyết định 18/12 "không cần asset cầu".
- 2026-12-30 · Chủ nhân chốt: mọi máy Windows đã lên 5.x, bỏ bộ cài tên 4.x `Orrery-Setup-<ver>.exe` khỏi release stable; `release-assets-check` coi tên đó là lỗi. Máy 4.x còn sót phải tải `Orrery_Setup_<ver>.exe` cài đè. Thay quyết định 24/12 ở trên.
