# Đề xuất đợt 2 cho Orrery (14/12/2026)

Nguồn: `research2/R2-usage.md` (U2-1..10), `research2/R2-release-qa.md` (R-1..11), `research2/R2-power.md` (P-1..11). Không trùng đợt 1 (`chot-2026-12-14.md`, `research/R-settings.md`). Viết ngắn, chi tiết (flow, file, rủi ro) nằm trong popup Chi tiết của trang `round2/de-xuat-dot2.html`.

Tổng: 29 mục, 5 mục cần ngoại lệ nguyên tắc, 9 mục có mockup Codex.

## Mục đã gộp

| Id mới | Gộp từ | Lý do |
|---|---|---|
| G2 | U2-3 + P-7 | Cùng là bản tin tóm tắt gửi Telegram |
| G3 | U2-1 + P-4 | Cùng là chuyển phiên bằng handoff |
| G8 | U2-7 + P-1 | Cùng là bảng pipeline |

## Làm việc đêm và chờ duyệt

| Id | Tên | Mảng | Vì sao | Hướng sửa | Công sức | Cần ngoại lệ | Nguồn | Ảnh |
|---|---|---|---|---|---|---|---|---|
| G1 | Hàng chờ chủ nhân | Desktop | Thời gian chờ chủ nhân khoảng 19 giờ (9 session có số), nhiều hơn thời gian agent làm (16,3 giờ); đỉnh 5 session chạy cùng lúc. | Một danh sách mọi pane đang chờ, xếp theo chờ lâu nhất, có phím nhảy tới pane kế tiếp. | S | không | U2-2 | g1 |
| G2 | Bản tin ca đêm và theo giờ | Telegram + Điện thoại | 76% session bắt đầu từ 22h đến 1h sáng; sáng ra phải đọc lại mới biết đêm qua xong gì. | Lệnh /dem và bản tin theo giờ (1, 2 hoặc 4 giờ, mặc định tắt): chỉ gửi khi có đổi, im khi không đổi. | S | không | U2-3 + P-7 | không |
| G3 | Handoff một chạm | Desktop + Điện thoại | 132 file HANDOFF trên 5 project; /clear 34 lần, /hand-off 11 lần, /compact 8 lần gõ tay; 1 transcript Orrery đã khoảng 50 MB. | Mục Làm tiếp liệt kê handoff mới nhất; bấm là mở pane mới đúng thư mục và điền sẵn câu đọc handoff (không tự gửi). | M | không | U2-1 + P-4 | g3 |
| G4 | Cảnh báo context nặng và chi phí phiên | Desktop | 1 transcript khoảng 50 MB; chi phí tối thiểu $516 trên 66 session; Opus chiếm 62% message; hạn mức chưa từng quá 15%. | Chip trên pane hiện context và chi phí phiên (chỉ khi có số thật), vượt ngưỡng thì gợi ý Chuyển phiên (G3). | S | không | U2-8 | không |
| G5 | Nhịp theo giờ và ngày | Desktop | 202 / 377 session bắt đầu lúc 23h; cuối tuần chiếm khoảng 78%; chưa có chỗ nhìn nhịp của chính mình. | Tab Nhịp trong Usage: bảng nhiệt giờ x thứ, working so với waiting, công tắc ẩn session dưới 2 phút. | S | không | U2-4 | không |
| G6 | Tách session thật khỏi session máy | Desktop | 347 / 377 session dưới 2 phút (median 0,1 phút), phần lớn là E2E, subagent và pane gói việc; jin-workflow có 273 session. | Gắn nhãn nguồn (của tôi, subagent, E2E, gói việc) và mặc định ẩn nhãn máy khỏi History và Usage. | S | không | U2-5 | không |
| G7 | Đồng hồ tài nguyên và slot agent | Desktop + Telegram | Máy giữ max 90% CPU / RAM và max số subagent chạy song song; Orrery chưa cho thấy còn mấy slot hay vì sao agent đứng im. | Dải 3 đồng hồ ở title bar: CPU, RAM, agent 7 / 10 slot; pane bị chặn vì tài nguyên ghi Chờ tài nguyên. | S | không | P-5 | không |

## Điều phối nhiều agent

| Id | Tên | Mảng | Vì sao | Hướng sửa | Công sức | Cần ngoại lệ | Nguồn | Ảnh |
|---|---|---|---|---|---|---|---|---|
| G8 | Bảng Pipeline và gói việc | Desktop + Điện thoại | Pipeline v120-de-xuat chạy nhiều giờ; chip trên pane chỉ có 1 dòng nên không thấy tổng: gói nào xong, gói nào chờ chủ nhân. | Tab Pipeline đọc pipeline.json và worktree wp/*: pha, gói, pane, kết quả; cổng chờ chủ nhân nổi lên đầu. | M | không | U2-7 + P-1 | g8 |
| G9 | Subagent theo thời gian | Desktop | 144 subagent nhưng chỉ 10 session dùng; Map chỉ là ảnh tức thời, không cho biết cái nào chạy lâu hay chạy chồng. | Dạng Gantt: mỗi subagent một thanh theo thời gian, thanh dài bất thường tô cảnh báo. | M | không | P-2 | không |
| G10 | Cảnh báo đụng file xuyên project | Desktop + Điện thoại | who_is_editing chỉ so pane cùng repo; 2 agent ở 2 project cùng sửa 1 thư viện dùng chung vẫn đạp nhau mà không ai biết. | So theo đường dẫn thật (realpath): chip đỏ trên cả 2 pane và nút mở 2 diff cạnh nhau. | M | không | P-3 | g10 |
| G11 | Mở project theo bộ | Desktop | 4 project chiếm hầu hết việc (Orrery, jin-workflow, idol-clicker, poseme); đỉnh 5 pane cùng lúc; mỗi ngày mở lại cùng nhóm. | Lưu bộ project; 1 chạm mở đủ pane đúng thư mục và nhánh; git pull chỉ khi chủ nhân bật. | M | không | U2-6 | không |
| G12 | Chuyển máy Mac / Windows có trạng thái | Điện thoại | Cùng project nằm ở /Users/jin/work (Mac) và F:\work (Windows); handoff ghi riêng MacBook và Windows. | Điện thoại xem từng máy: pane, commit chưa push, handoff mới nhất, pipeline dở; gửi câu đọc handoff điền sẵn vào máy chọn. | L | không | U2-9 | g12 |

## Release và QA

| Id | Tên | Mảng | Vì sao | Hướng sửa | Công sức | Cần ngoại lệ | Nguồn | Ảnh |
|---|---|---|---|---|---|---|---|---|
| G13 | Bảng Release | Desktop | Chuỗi /jin-release (check, bump, ghi chú, build, gửi) nằm rải ngoài app; Orrery chỉ có hộp Release check cho bước 1. | Tab Release trong Run pane: version, tag gần nhất, commit từ tag, 5 bước ok / warn / fail; không tự commit hay tag. | L | không | R-1 | g13 |
| G14 | Build AAB / APK release | Desktop | Run chỉ build debug; muốn build AAB phải mở Build.html ngoài app. | Nút Build release chạy bundleRelease / assembleRelease với giới hạn máy, ra build/out kèm SHA-256 và size; chỉ chạy khi chủ nhân bấm. | M | CÓ: Build do chủ nhân bấm, Orrery khởi chạy tiến trình build | R-2 | không |
| G15 | Kiểm file đã build | Desktop | Release check hiện chỉ đọc nguồn; lỗi như test App ID AdMob, debuggable, ký debug key chỉ lộ ở file AAB / APK cuối. | Quét file .apk / .aab: manifest gộp, chuỗi test App ID, SHA-256 chứng chỉ, versionCode so với bản trước. | M | không | R-3 | không |
| G16 | Gửi APK / AAB nhanh | Telegram + Điện thoại + Desktop | Gửi file hiện nhờ agent gọi telegram_send; file trên 50 MB thì Telegram từ chối nên chỉ báo đường dẫn. | Nút Gửi cạnh file build: Telegram (tới 50 MB), điện thoại qua link LAN dùng một lần, hoặc cài thẳng lên máy đang cắm. | M | CÓ: Chia sẻ APK trên LAN tới điện thoại | R-4 | không |
| G17 | Chạy kịch bản QA trong Orrery | Desktop | Kịch bản .jin/qa/*.yaml chạy bằng script ngoài; Orrery có uidump, ui_tester, recorder nhưng không có chỗ xem tiến độ và ảnh diff. | Panel QA: chọn máy, chạy từng bước, tick xanh / đỏ, log quanh [QA], ảnh baseline so ảnh hiện tại; xuất QA.md. | L | không | R-5 | không |
| G18 | Phiên QA gói thành một case | Desktop | Quay màn hình, logcat, perf là 3 công cụ rời; khi ra lỗi phải chụp và copy tay. | Nút Ghi QA: quay, logcat, perf cùng lúc, nút Mark đánh dấu lỗi; Stop gom thành thư mục case. | M | không | R-6 | không |
| G19 | Theo dõi crash nền từ máy test | Điện thoại | Crash chỉ được gom khi đang Run; máy test dùng thật cả ngày không ai nghe logcat. | Công tắc Theo dõi cho máy đã nhớ (mặc định tắt): gom crash / ANR theo chữ ký, push điện thoại khi có chữ ký mới. | M | không | R-7 | g19 |
| G20 | So 2 build trong một màn | Desktop | Size, log, perf mỗi thứ có lịch sử riêng, không trả lời được câu bản mới có nặng hơn, chậm hơn, nhiều crash hơn không. | Bảng bản A so bản B: size, quyền, cold start, jank, PSS, crash mới; thiếu số thì để trống. | M | không | R-8 | không |
| G21 | Điều khiển máy test từ điện thoại | Điện thoại | QA hay đi ra xa bàn cầm máy thật, nhưng điện thoại chưa thấy được thiết bị adb của máy tính. | Tab Máy: chụp màn, cài bản mới nhất, mở app, xoá dữ liệu, quay, xem 200 dòng logcat; thao tác phá huỷ xác nhận trên điện thoại. | L | CÓ: Điều khiển máy test (adb) từ điện thoại | R-9 | g21 |
| G22 | Checklist QA theo màn | Điện thoại | Đã có checklist chung nhưng chưa có checklist từng màn của app (ads, IAP, consent) gắn với version đang test. | Checklist theo màn, mỗi mục Pass / Fail / Skip gắn build và máy; Fail tạo todo và xuất QA.md. | S | không | R-10 | g22 |
| G23 | Trạng thái review store (nhập tay) | Desktop | Chủ nhân hay quên bản nào đang In review; Orrery không đọc được store nếu không thêm khoá dịch vụ. | Ô trạng thái nhập tay mỗi bản (Đã upload, In review, Đã duyệt, Rollout), nhắc sau N ngày; chưa gọi API store. | S | không | R-11 | không |

## Telegram

| Id | Tên | Mảng | Vì sao | Hướng sửa | Công sức | Cần ngoại lệ | Nguồn | Ảnh |
|---|---|---|---|---|---|---|---|---|
| G24 | Bảng nhiều project trên Telegram | Telegram | Tin ghim mỗi topic chỉ là chữ; chưa có chỗ nhìn mọi project cùng lúc rồi bấm hành động. | Lệnh /board: 1 tin sống, mỗi project 1 hàng (trạng thái, số pane, phase) với nút Tail, Mở, Stop, Tắt tiếng 2 giờ. | M | không | P-6 | không |
| G25 | Mẫu trả lời nhanh | Telegram + Điện thoại | Khi agent hỏi tự do, chủ nhân phải gõ lại ok tiếp, chạy test đi trên điện thoại cho từng project. | 3 đến 6 mẫu ngắn tự soạn thành nút dưới tin waiting; bấm là gõ nội dung vào pane đó. | S | CÓ: Nút mẫu do chủ nhân soạn gõ vào pane | P-8 | không |
| G26 | Duyệt pipeline qua bot Orrery | Telegram | pipeline.mjs wait gửi nút OK / Sửa bằng bot riêng của jin; hai bot dùng chung token thì đụng nhau (lỗi 409). | Cách S (đề xuất): agent gọi telegram_send kèm nút OK / Sửa / Dừng qua bot Orrery. Cách M (Orrery tự gắn nút) cần ngoại lệ. | S (cách S), M (cách M) | Cách S: không. Cách M: CÓ (Orrery tự gắn nút từ pipeline.json waiting) | P-9 | không |

## Tri thức và tra cứu

| Id | Tên | Mảng | Vì sao | Hướng sửa | Công sức | Cần ngoại lệ | Nguồn | Ảnh |
|---|---|---|---|---|---|---|---|---|
| G27 | Nhắc lỗi này đã gặp | Desktop + Telegram | bug_pool/signatures.tsv đã có chữ ký lỗi và cách sửa 1 dòng, nhưng chỉ hook của Claude tra; Orrery thấy lỗi lặp lại mà không nối được. | Khi lỗi khớp chữ ký thì hiện chip Đã gặp 3 lần kèm cách sửa 1 dòng; bấm mở file bug. | M | không | P-10 | không |
| G28 | Tra thư viện và từ cấm của jin | Desktop | lib.mjs find và glossary.mjs check chỉ chạy từ dòng lệnh, chưa nối với palette và ChangesPane. | Palette Tra thư viện jin điền sẵn lệnh show; ChangesPane có chip Từ cấm cho file .md và i18n vi đang đổi. | M | không | P-11 | không |
| G29 | Lệnh hay chạy cho pane shell | Relay web | Chủ nhân gõ lại git pull, git checkout, claude mỗi ngày trên 2 máy (mẫu nhỏ: 14 lệnh trong 3 file). | Top 8 lệnh theo project, bấm để dán (không chạy), đồng bộ 2 máy qua relay, bỏ lệnh có secret. | S | không | U2-10 | không |

## Mục cần ngoại lệ nguyên tắc

Phải ghi vào `docs/core-principle.md` trước khi làm.

- **G14 Build AAB / APK release** (R-2): Build do chủ nhân bấm, Orrery khởi chạy tiến trình build.
- **G16 Gửi APK / AAB nhanh** (R-4): Chia sẻ APK trên LAN tới điện thoại.
- **G21 Điều khiển máy test từ điện thoại** (R-9): Điều khiển máy test (adb) từ điện thoại.
- **G25 Mẫu trả lời nhanh** (P-8): Nút mẫu do chủ nhân soạn gõ vào pane.
- **G26 Duyệt pipeline qua bot Orrery** (P-9): Cách M: Orrery tự gắn nút từ pipeline.json waiting. Khuyến nghị cách S thì không cần ngoại lệ.

## Ghi chú P-9 (G26): đụng bot, lỗi 409

`tele-bot.mjs` và `pipeline.mjs wait` của jin gửi nút OK / Sửa bằng bot riêng. Nếu dùng chung token với bot Orrery thì 2 nơi cùng `getUpdates` và đụng nhau (409); Orrery đã có banner `pollConflict` (§11an-g). Cách S (agent gọi `telegram_send` kèm nút) dùng thẳng bot Orrery nên tránh được. Chủ nhân cần chốt: bỏ bot riêng của jin hay chỉ dùng bot Orrery khi app đang chạy.

## Độ tin cậy số liệu

- history.json chỉ có 15 ngày hoạt động, 377 session, 347 session dưới 2 phút (nhiễu).
- waitingMs chỉ có ở 9 session, costUsd ở 66 session, cmdhist chỉ 14 lệnh: coi là gợi ý.
- Múi giờ UTC+7, tỷ lệ cuối tuần, đỉnh concurrency là ước lượng.
- Không mục nào gọi LLM.

## Thứ tự làm đề xuất

1. G1 Hàng chờ chủ nhân
2. G3 Handoff một chạm
3. G2 Bản tin ca đêm và theo giờ
4. G26 Duyệt pipeline qua bot Orrery (cách S)
5. G7 Đồng hồ tài nguyên và slot agent
6. G4 Cảnh báo context nặng và chi phí phiên
7. G6 Tách session thật khỏi session máy
8. G5 Nhịp theo giờ và ngày
9. G15 Kiểm file đã build
10. G22 Checklist QA theo màn
11. G19 Theo dõi crash nền từ máy test
12. G8 Bảng Pipeline và gói việc
13. G24 Bảng nhiều project trên Telegram
14. G27 Nhắc lỗi này đã gặp
