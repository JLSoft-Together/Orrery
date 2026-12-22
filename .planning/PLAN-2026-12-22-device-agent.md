# PLAN: agent Android + adb của jin-tools vào Orrery, và mục win còn thiếu (2026-12-22)

Nguồn: brief của session jin-tools (chủ nhân giao: "tích hợp vào orrery luôn", "nếu máy có cả orrery và jin-tools thì orrery ưu tiên dùng orrery"). Repo nguồn `/Users/jin/work/tools/jin-tools` tại `5eb3156`, chỉ đọc.

## Chốt

- Code đưa hẳn vào Orrery, chạy được khi không cài jin-tools. "Ưu tiên Orrery" = app Orrery dùng agent của Orrery; session trong Orrery ưu tiên tool MCP `orrery` hơn tool cùng chức năng của jin-tools (ghi trong mô tả tool + instructions của server).
- Tên riêng, không trùng jin-tools: socket `orrery_agent_v1`; `/data/local/tmp/orrery-agent.{dex,token,log}`; class `dev.orrery.agent.Main`. `kill_pattern` của mỗi bên không khớp process bên kia (có test).
- Agent chỉ start khi có lệnh cần nó (lazy), không start lúc cắm máy. UiAutomation nhả sau 30 giây không dùng và trước mọi `uiautomator dump`, `perf`, `ui_tester`, kịch bản QA.
- Dự phòng: agent lỗi thì đi đường adb đang có. Input đã gửi thì không gửi lại, chỉ `NotSent` mới đi đường khác.
- Cổng cho agent điều khiển thiết bị: pref "Cho agent chạm và gõ trên thiết bị", mặc định bật (giống `allow_input` của jin-tools; agent vốn đã gọi được `adb shell input` từ terminal). Không có tool MCP chạy shell trên thiết bị. Mỗi lệnh input ghi log: thời điểm, pane, serial, loại lệnh; không ghi nội dung chữ.
- Phone đã ghép (Orrery Remote) không được thêm quyền mới: các channel mới không nằm trong danh sách phone gọi được.
- Clipboard / chữ gõ không vào log.

## Gói

| WP | Nội dung | Model | Chờ |
|---|---|---|---|
| D1 | crate `core-adb`: Java agent, script build dex, client 5037, deploy, API blocking, fake, chọn node / điểm chạm | sonnet | - |
| D2 | `core-desk`: dịch vụ agent theo serial, screencap / uidump đi agent, channel input / màn hình / clipboard, tool MCP, pref + UI win, mac | opus | D1 |
| D3 | so phần adb còn lại, danh sách lấy / bỏ; làm phần lấy (dự kiến XAPK / APKS split) | sonnet | D1 |
| W1 | win: problem bar đọc `ccm:check-run` + output terminal | sonnet | - |
| W2 | win: bản nháp khôi phục khi tắt autosave mà app / máy tắt | sonnet | - |
| W3 | core + win: "Include content" từ desktop, Console / Job popover, Shots build + cài | sonnet | - |

Không làm được ở đây: đo trên máy thật (chưa cắm điện thoại), đường `FrameUiShot`, hai agent chạy cùng lúc trên một máy.
