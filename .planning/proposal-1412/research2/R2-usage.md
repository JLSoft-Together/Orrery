# R2: nhịp dùng thật của chủ nhân và chức năng Orrery mới (2026-12-14)

Chỉ số liệu tổng hợp, không chép nội dung prompt / secret. Múi giờ giả định UTC+7 (máy `+0700`). Không gọi LLM, không gửi dữ liệu ra ngoài.

## 1. Bảng số liệu nhịp dùng

| Chỉ số | Giá trị | Nguồn | Ghi chú |
|---|---|---|---|
| Khoảng dữ liệu session | 23/10 đến 14/12/2026, 15 ngày có session | `ccm/history.json` (377 session) | Chỉ có session do Orrery mở; trung bình 25 session / ngày hoạt động |
| Ngày dữ liệu token | 27 ngày, 479 file transcript | `ccm/usage-index.json` | Đủ rộng hơn history |
| Số project | 11 cwd trong history, 7 thư mục `~/.claude/projects` | history.json, `~/.claude/projects` | Phần lớn việc dồn 4 project |
| Project nhiều nhất (message) | Orrery 6056 + `.planning/*` con ~2100; jin-workflow 4898 + `.planning` 1717; poseme 2700; idol-clicker ~2500 | usage-index.json | Thư mục `.planning` bị tính như project riêng (ước lượng: là cwd con) |
| Project nhiều nhất (session mở) | jin-workflow 273, Orrery 57, idol-clicker 28, poseme 7 | history.json | jin-workflow bị kéo lên bởi session E2E / pane gói việc (`wp`), ước lượng |
| Session cực ngắn | 347 / 377 dưới 2 phút; median 0,1 phút | history.json | Phần lớn là session E2E / subagent / pane tạm, không phải việc thật |
| Session dài thật | 16 session trên 60 phút | history.json | Mới là nhịp làm việc thật |
| Thời gian agent làm | 316 session có `workingMs`, tổng ~16,3 giờ | history.json | |
| Thời gian chờ chủ nhân | `waitingMs` chỉ có ở 9 session, tổng ~19 giờ | history.json | Ít mẫu nhưng lớn hơn cả thời gian làm: chờ chủ nhân trả lời là điểm nghẽn |
| Timeline hôm nay (3 lane) | working 156 phút, idle 59, waiting 10 | `ccm/timeline.json` | 1 ngày, 3 lane |
| Giờ làm cao điểm (bắt đầu session) | 23h: 202 / 377; 0h: 83; 22h: 30; 20 - 21h: 37 | history.json | 76% session bắt đầu từ 22h đến 1h sáng |
| Giờ gõ prompt (Claude Code) | 23h: 195; 0h: 124; 22h: 86; ban ngày 8 - 18h: 18 - 32 / giờ | `~/.claude/history.jsonl` (906 dòng) | Nhịp đêm rõ; ban ngày rải đều thấp |
| Ngày trong tuần | T7 111, CN 183, T4 55, còn lại dưới 12 | history.json | Dồn cuối tuần, ước lượng do ngày 12 - 13/12 chạy 289 session |
| Concurrency | Đỉnh 5 session cùng lúc; đỉnh trung bình theo ngày ~1,6 | history.json (chồng lấn start / end) | Ước lượng |
| Subagent | 144 subagent, chỉ 10 session dùng | history.json | |
| Compact | 4 lần ghi nhận | history.json | |
| Model | Opus 13.508 message, Sonnet 8.194, Haiku 237 | usage-index.json | Opus chiếm ~62% |
| Chi phí | $516 trên 66 session có `costUsd` | history.json | Chỉ 66 / 377 có số, là mức tối thiểu |
| Transcript lớn nhất | 1 session Orrery ~50 MB; 2 session khác 5 - 7,5 MB | `~/.claude/projects/-Users-jin-work-web-Orrery` | Session sống lâu, context nặng |
| Hạn mức Claude | 5 giờ max 9%, 7 ngày max 15% (23 / 58 mẫu) | `ccm/limit-history.json` | Chưa từng sát hạn mức, nên cảnh báo hạn mức ít giá trị; Codex 5 giờ 12% |
| Lệnh slash hay dùng | `/clear` 34, `/jin` 31, `/jin-update` 19, `/hand-off` 11, `/exit` 11, `/compact` 8 | `~/.claude/history.jsonl` | `/clear` + `/hand-off` + `/compact` = 53 lần: chu trình reset context lặp tay |
| Lệnh shell trong pane | `git pull`, `clear`, `claude`, `git checkout` (chỉ 3 file cmdhist, 14 lệnh) | `ccm/cmdhist/*.json` | Mẫu quá ít, chỉ dùng làm gợi ý |
| Handoff / progress | Orrery 71 HANDOFF + 23 PROGRESS; jin-tools 24 + 6; idol-clicker 17 + 4; jin-workflow 11 + 4; poseme 9 + 8 | `.planning/` mỗi project | Tổng 132 handoff: handoff là quy trình trung tâm |
| Handoff snapshot nền | `~/.jin/handoff/` có 10+ thư mục project | `~/.jin/handoff` | |
| Hai máy | Mac (`/Users/jin`) và Windows (`F:\work`) cùng project Orrery; pipeline registry có cả hai | `~/.jin/state/pipelines.json`, handoff "MacBook / Windows" | Chuyển máy là nhịp thật |
| Pipeline dài | 2 pipeline (v120-de-xuat đang chạy, v110-modules xong) | `~/.jin/state/pipelines.json` | Phase chạy nền nhiều giờ |
| Tool jin chưa hiển thị trong Orrery | pipeline, kb recall / fact, bugs, lib, jin-commit plan, digest, stats cost, limits, qa-* | `~/.claude/jin/scripts/*.mjs` | Orrery chưa đọc các state này |

Kết luận nhịp: làm đêm 22h đến 2h sáng, cuối tuần dồn, ban ngày rải nhẹ; 2 máy (Mac + Windows); nhiều pane chạy nền (đỉnh 5) trong khi chủ nhân là điểm nghẽn (waiting lớn hơn working); chu trình `/hand-off` -> `/clear` -> đọc handoff lặp tay; 4 project chính; quota chưa bao giờ tới 20%, cái cần là kiểm soát cost và context chứ không phải hạn mức.

## 2. Chức năng MỚI

Không trùng `chot-2026-12-14.md` (U1-U5, F1-F18) và `nf-data.js` (USB, APK, QR, widget, voice, mirror, clipboard...).

## U2-1 Handoff một chạm theo project
- Mảng: Desktop
- Vì sao (số liệu thật): 132 file HANDOFF trên 5 project, `/clear` 34 + `/hand-off` 11 + `/compact` 8 lần gõ tay; 1 transcript Orrery đã ~50 MB.
- Đề xuất: Nút "Chuyển phiên" trên pane: ghi chú pane đang có handoff mới nhất của project (đọc file `.planning/HANDOFF*.md` + `~/.jin/handoff`), đóng pane cũ và mở pane mới prefill "đọc handoff rồi làm tiếp". Chỉ prefill, chủ nhân bấm Enter.
- Flow: 1. Pane hiện badge "context nặng" khi transcript lớn (ngưỡng theo kích thước file). 2. Bấm "Chuyển phiên". 3. Orrery tìm HANDOFF mới nhất theo mtime, hiện tên + giờ. 4. Mở pane mới cùng cwd, prefill câu đọc handoff. 5. Pane cũ gắn nhãn "đã chuyển", giữ lại 1 giờ.
- Dữ liệu có sẵn: kích thước `~/.claude/projects/<slug>/*.jsonl`, `.planning/HANDOFF*.md`, `~/.jin/handoff/<slug>/`, `open_session` MCP đã có.
- Công sức: M ; Rủi ro / nguyên tắc: chỉ prefill không submit (không thêm ngoại lệ core principle); không đọc nội dung handoff vào log.
- Gợi ý mockup: pane Claude có chip vàng "Context 50 MB", nút "Chuyển phiên", popover liệt kê handoff mới nhất với giờ sửa.

## U2-2 Hàng chờ chủ nhân (Waiting queue)
- Mảng: Desktop
- Vì sao (số liệu thật): `waitingMs` ~19 giờ (9 session có số) lớn hơn tổng working 16,3 giờ; đỉnh 5 session song song, chủ nhân là điểm nghẽn.
- Đề xuất: Một danh sách xếp theo thời gian đã chờ lâu nhất cho mọi pane đang `waiting`, kèm project, câu hỏi (đã mask), nút nhảy tới pane. Phím tắt đi lần lượt pane tiếp theo cần trả lời.
- Flow: 1. Agent chuyển `waiting`. 2. Vào hàng chờ, đếm giờ chờ. 3. Phím `Cmd/Ctrl+J` nhảy pane chờ lâu nhất. 4. Trả lời xong thì rời hàng. 5. Cuối ngày hiện tổng thời gian chờ theo project.
- Dữ liệu có sẵn: trạng thái `waiting` trong core-monitor, `timeline.json`, `history.json` `waitingMs`, Inbox.
- Công sức: S ; Rủi ro / nguyên tắc: chỉ quan sát; câu hỏi phải qua bộ mask secret hiện có.
- Gợi ý mockup: thanh bên phải, 4 thẻ dọc "Chờ 12 phút" kèm tên project và nút "Đi tới".

## U2-3 Ca đêm: tóm tắt phiên 22h đến 2h
- Mảng: Telegram
- Vì sao (số liệu thật): 76% session bắt đầu 22h đến 1h sáng, 195 + 124 + 86 prompt trong khung 22h - 1h; sáng hôm sau chủ nhân phải đọc lại để biết đêm qua xong gì.
- Đề xuất: Lệnh `/dem` (hoặc tự gửi lúc `day-start`) trả 1 tin: số session, project, thời gian working / waiting, file đã sửa, session còn dang dở, pane đang chờ. Khác F12 (chế độ đi ngủ) ở chỗ tổng kết nhịp ngày đã qua, không điều khiển.
- Flow: 1. `day-start.json` ghi mốc đầu ngày. 2. Lúc mở app sáng hoặc nhận `/dem`, gom `history.json` + `timeline.json` từ mốc trước. 3. Gửi 1 tin ngắn có nút "Mở pane đang dở". 4. Có nút xem chi tiết theo project.
- Dữ liệu có sẵn: `history.json`, `timeline.json`, `day-start.json`, bot Telegram có sẵn (`telegram_send`).
- Công sức: S ; Rủi ro / nguyên tắc: không đọc nội dung prompt; chỉ số liệu và tên session đã mask; không token LLM.
- Gợi ý mockup: tin Telegram dạng thẻ "Đêm qua: 6 session, 3 project, working 2h10, 1 pane đang chờ" kèm 2 nút.

## U2-4 Nhịp theo giờ và ngày (Activity rhythm)
- Mảng: Desktop
- Vì sao (số liệu thật): history 15 ngày có session, 202 session ở 23h, cuối tuần chiếm ~78%; chủ nhân chưa có chỗ nhìn nhịp của chính mình.
- Đề xuất: Tab trong Usage: heatmap giờ x thứ trong tuần, working vs waiting, project theo thời gian. Lọc bỏ session dưới 2 phút (nhiễu E2E / subagent) bằng 1 công tắc.
- Flow: 1. Mở Usage, tab Nhịp. 2. Thấy heatmap 7 x 24. 3. Chọn 1 ô thì liệt kê session. 4. Công tắc "ẩn session ngắn". 5. Gợi ý "đỉnh của chủ nhân: 23h".
- Dữ liệu có sẵn: `history.json` (`startedAt`, `endedAt`, `workingMs`, `waitingMs`), `usage-index.json`.
- Công sức: S ; Rủi ro / nguyên tắc: chỉ số có thật, không bịa token khi thiếu `costUsd` (ghi "không có số").
- Gợi ý mockup: lưới heatmap 7 hàng x 24 cột màu theo cường độ, cột 23h đậm nhất, chip lọc "Ẩn dưới 2 phút".

## U2-5 Tách session thật khỏi session máy (E2E / pane gói việc)
- Mảng: Desktop
- Vì sao (số liệu thật): 347 / 377 session dưới 2 phút; jin-workflow 273 session chủ yếu từ pane gói việc `wp` và E2E; history lẫn rác, số liệu và danh sách khó dùng.
- Đề xuất: Gắn nhãn nguồn cho session (chủ nhân mở, subagent, E2E, pane gói việc `wp`) và mặc định ẩn session máy khỏi History / Usage; có bộ lọc để xem lại.
- Flow: 1. Core đánh nhãn theo cwd tạm (`/private/var/.../ccm-e2e`), tên (`E2E Child`, `jin-workflow-xx`), nhánh `wp/*`. 2. History mặc định ẩn nhãn máy. 3. Chip lọc "Tất cả / Của tôi / Máy". 4. Dọn nhãn máy cũ hơn 7 ngày tuỳ chọn.
- Dữ liệu có sẵn: `history.json` (cwd, title, gitBranch, subagents).
- Công sức: S ; Rủi ro / nguyên tắc: chỉ phân loại, không xoá; nhận diện theo cwd / tên nên cần test để không ẩn nhầm session thật.
- Gợi ý mockup: bảng History có cột nguồn, chip lọc 3 trạng thái, hàng máy mờ.

## U2-6 Mở project theo bộ (Project set)
- Mảng: Desktop
- Vì sao (số liệu thật): 4 project chiếm hầu hết việc (Orrery, jin-workflow, idol-clicker, poseme); đỉnh 5 pane cùng lúc; chủ nhân mở lại cùng nhóm pane mỗi ngày (cmdhist: `git pull`, `git checkout`, `claude`).
- Đề xuất: Lưu "bộ" (vd Orrery + jin-workflow): 1 chạm mở đủ pane (Claude + shell) đúng cwd, nhánh, và chạy `git pull` nếu chủ nhân bật. Bộ gợi ý tự sinh từ các project hay mở cùng ngày.
- Flow: 1. Orrery thấy 2 project mở cùng nhau ≥ 3 ngày. 2. Gợi ý "Lưu thành bộ". 3. Lần sau chọn bộ trên Home. 4. Mở pane theo layout đã lưu. 5. Hiện nhánh và trạng thái git từng pane.
- Dữ liệu có sẵn: `history.json` (cwd, startedAt), layout Workspace đã có, `cmdhist`.
- Công sức: M ; Rủi ro / nguyên tắc: không tự submit prompt; `git pull` chỉ khi chủ nhân bật tuỳ chọn.
- Gợi ý mockup: màn Home có 2 thẻ bộ, mỗi thẻ vài chip project và nút "Mở tất cả".

## U2-7 Pipeline và tiến độ jin trong Orrery
- Mảng: Desktop
- Vì sao (số liệu thật): `~/.jin/state/pipelines.json` đang có pipeline `v120-de-xuat` chạy nhiều giờ; 132 handoff; Orrery chưa hiển thị pipeline / phase.
- Đề xuất: Panel "Pipeline" đọc `.planning/pipeline.json` của project: phase đang chạy, phase đã xong, cổng chờ chủ nhân (`wait`), thời gian từng phase; bấm phase thì mở pane / file tương ứng.
- Flow: 1. Orrery quan sát `pipeline.json` và registry. 2. Hiện thanh phase trong header project. 3. Cổng `wait` thì chuyển sang hàng chờ và thông báo. 4. Bấm "Trả lời cổng" mở prompt chuẩn bị (không tự gửi). 5. Xong thì ghi vào lịch sử.
- Dữ liệu có sẵn: `.planning/pipeline.json`, `~/.jin/state/pipelines.json`, `pipeline.mjs status --json`.
- Công sức: M ; Rủi ro / nguyên tắc: chỉ đọc file; định dạng do jin sở hữu nên coi field lạ là bỏ qua (đúng contract unknown fields).
- Gợi ý mockup: thanh phase ngang R0 đến R5 với phase đang chạy nhấp nháy nhẹ và 1 cổng "chờ chủ nhân" màu cam.

## U2-8 Cảnh báo context nặng và chi phí phiên
- Mảng: Desktop
- Vì sao (số liệu thật): 1 transcript Orrery ~50 MB; $516 tối thiểu trên 66 session; Opus 62% message; quota max 9% / 15% nên hạn mức không phải vấn đề, chi phí và context mới là.
- Đề xuất: Chip trên pane hiện kích thước context ước lượng và chi phí phiên (chỉ khi có `costUsd` thật); vượt ngưỡng thì gợi ý Chuyển phiên (U2-1) hoặc compact. Thay cho cảnh báo hạn mức.
- Flow: 1. Core đọc `costUsd`, kích thước transcript. 2. Chip xanh / vàng / đỏ theo ngưỡng chủ nhân đặt. 3. Bấm chip mở chi tiết. 4. Gợi ý nút "Chuyển phiên". 5. Tổng chi phí ngày ở Usage.
- Dữ liệu có sẵn: `history.json` (`costUsd`, tokens, `compactions`), `usage-index.json`, `limit-history.json`.
- Công sức: S ; Rủi ro / nguyên tắc: tuyệt đối không hiện số khi thiếu dữ liệu tin cậy (Hard rule); ghi "ước lượng" khi suy từ kích thước file.
- Gợi ý mockup: header pane có chip "Context nặng, $1,9" màu vàng và popover 3 dòng.

## U2-9 Chuyển máy Mac / Windows có trạng thái
- Mảng: Điện thoại
- Vì sao (số liệu thật): cùng project ở `/Users/jin/work` và `F:\work`; pipeline registry có cả hai máy; handoff ghi "MacBook / Windows" riêng. Khác U3 (chuyển máy nhanh, đã chốt) ở chỗ cho xem trạng thái máy kia từ điện thoại.
- Đề xuất: Trên điện thoại thấy mỗi máy: session đang chạy, nhánh git chưa push, handoff mới nhất, pipeline dở; nút "Mở handoff trên máy này" gửi lệnh prefill vào pane máy được chọn.
- Flow: 1. Điện thoại liệt kê 2 máy đã ghép đôi. 2. Mỗi máy hiện project + git ahead/behind. 3. Chọn handoff mới nhất. 4. Gửi prefill vào pane máy đó (qua kênh Remote hiện có). 5. Chủ nhân bấm Enter trên máy.
- Dữ liệu có sẵn: Orrery Remote (§11au), `list_sessions`, git state trong ChangesPane, `.planning/HANDOFF*.md`.
- Công sức: L ; Rủi ro / nguyên tắc: remote control mặc định tắt; prefill chứ không submit; không gửi nội dung handoff, chỉ tên file và giờ.
- Gợi ý mockup: điện thoại 2 thẻ máy "MacBook" và "Windows", mỗi thẻ có chip "2 pane, 3 commit chưa push".

## U2-10 Lịch sử lệnh chung cho pane shell
- Mảng: Relay web
- Vì sao (số liệu thật): `cmdhist` chỉ 14 lệnh / 3 file nhưng lặp `git pull`, `clear`, `claude`, `git checkout`; chủ nhân gõ lại mỗi ngày trên 2 máy.
- Đề xuất: Danh sách lệnh hay chạy theo project, xếp theo tần suất, bấm để dán vào pane (không chạy). Đồng bộ qua relay giữa 2 máy, bỏ lệnh có secret (token, key).
- Flow: 1. Core gom `cmdhist` theo project. 2. Lọc secret bằng bộ mask. 3. Hiện top 8 lệnh trong pane shell. 4. Bấm thì dán, Enter do chủ nhân. 5. Máy khác lấy cùng danh sách qua relay.
- Dữ liệu có sẵn: `ccm/cmdhist/*.json` (`cmd`, `code`, `ms`, `at`), `sensitive.json`.
- Công sức: S ; Rủi ro / nguyên tắc: không đồng bộ lệnh có biến môi trường / token; chỉ dán không chạy.
- Gợi ý mockup: pane shell có thanh chip lệnh phía dưới "git pull x4", "git checkout master".

## 3. Ghi chú độ tin cậy
- Mẫu nhỏ: history.json chỉ 15 ngày hoạt động, 377 session, 347 trong đó dưới 2 phút (nhiễu); `waitingMs` chỉ 9 session; `costUsd` 66 session; `cmdhist` 14 lệnh.
- Con số ước lượng: múi giờ UTC+7, đỉnh concurrency, tỷ lệ cuối tuần, nhãn project con `.planning`.
- Không có chức năng nào cần gọi LLM; U2-1, U2-6, U2-9, U2-10 chỉ prefill hoặc dán, không submit, nên không thêm ngoại lệ vào `docs/core-principle.md`.
