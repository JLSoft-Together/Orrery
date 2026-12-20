# MAC-1221 review bản sửa FIX-B9 (commit 4b9ec554)

Chỉ đọc code, không build, không chạy app. Kết luận: 15/16 mục review cũ đã sửa đúng (mục 15 report nói "sai", con đồng ý không cần đổi code). Không có HIGH mới. 1 MED, 5 LOW.

## Xác nhận từng mục

| # | Mức | Kết quả | Chỗ |
|---|---|---|---|
| 1 | HIGH | Đạt. Gate chỉ `idle / done / stale / error`, status nil rơi vào `busy`. Có confirm, kiểm lại gate lúc xác nhận | `McpReloadGate.swift:8-14`, `AppModel+Mcp.swift:164-190`, `PaneHead.swift:149` |
| 2 | HIGH | Đạt. `terminate()` đã bỏ; `restart` chặn bằng `isSpawned` (spawned && phase != ended); menu disabled + tooltip attach; `reloadMcp` và `performReloadMcp` đều kiểm `isSpawned` | `TerminalRegistry.swift:103,197`, `HubTerminalView.swift:13,144`, `RootView.swift:193` |
| 3 | MED | Đạt. `mcp_pane_facts` trả `None` khi pty không có entry, `missing(_, None) = false`, test đổi | `facade.rs:216`, `mcp_ffi.rs:7-9,38` |
| 4 | MED | Đạt. Hết `while`. Grace 31s mỗi pane (huỷ khi `restarted` / `forget` / `prune`), throttle 2s có 1 trailing Task, `cancelAll` trong `stopCore` | `AppModel+Mcp.swift:99-153`, `AppModel+Core.swift:38` |
| 5 | MED | Đạt. `begin()` / `commit(ticket:)`, `restarted` bump epoch | `AppModel+Mcp.swift:21-26,156-160` |
| 6 | MED | Đạt. `resumeId` bóc `codex:`, `isUuid` 8-4-4-4-12 hex, sai thì `reopen` nil và toast lỗi, không mở agent mới | `AppModel+Mcp.swift:65-80,171-175` |
| 7 | MED | Đạt. Debounce 1s, `finish` flush ngay. Mất tối đa 1s thay đổi layout nếu crash: chấp nhận được (restore chỉ gợi ý, đã không có cờ clean thì vẫn mở layout trước đó) | `RestoreStore.swift:31-60` |
| 8 | MED | Đạt. `sawPanes` phân biệt thoát từ đầu và đóng hết pane | `RestoreStore.swift:61-66` |
| 9 | MED | Đạt | `AppModel+Start.swift:60` |
| 10 | MED | Đạt | `RestorePickerDialog.swift:50,62` |
| 11 | MED | Đạt | `Notifier.swift:96` |
| 12 | LOW | Đạt một phần: không còn head-of-line, nhưng xem LOW 2 | `BoundedPost.swift`, `Notifier.swift:112-121` |
| 13 | LOW | Đạt (`prune` / `forget`) | `AppModel+Mcp.swift:40-46` |
| 14 | LOW | Đạt, Task chỉ giữ `weak self` | `AppModel+Mcp.swift:104-110,140-150` |
| 15 | LOW | Đồng ý "không cần đổi" | `RestorePicker` |
| 16 | LOW | Đạt. Parse lỗi xếp cuối (`is_none()` true), hoà theo id; có test offset `+07:00` | `publish.rs:64-67,245-250` |

Facade `None`: header không hiện nhãn sai (pane attach, pty chưa reserve đều không bị đánh dấu). Kiểm chung đạt: không comment mới (kể cả `///`, test), không "·" / em dash mới, en + vi đủ 6 khoá `ws.mcp.reload.*`, `AppModel.swift` 295, `AppModel+Mcp.swift` 191, các file khác < 260 dòng, màu qua token (không màu cứng mới).

## Mục mới

### MED

1. `apps/mac/Sources/Router/AppModel+Mcp.swift:157,29-33`: `restarted()` và mỗi `begin()` bump epoch, probe đang bay bị bỏ nhưng không có refresh nào chạy lại. Reload 1 pane trong lúc probe của pane khác đang chạy thì nhãn `missing` của pane kia giữ trạng thái cũ tới lần đổi signature kế tiếp (có thể nhiều phút nếu mọi pane idle). Sửa: khi `commit` bỏ vì ticket cũ thì gọi `requestMcpRefresh()` (throttle sẵn), hoặc `restarted` chỉ xoá tab đó chứ không bump epoch chung.

### LOW

2. `apps/mac/Sources/FeatureNotify/BoundedPost.swift:7-14`: sau timeout Task `post` không bị huỷ (post treo thì rò vĩnh viễn), và Task `sleep` 5s không bị huỷ khi post xong sớm (mỗi thông báo còn 1 sleeper 5s). Post trễ vẫn gửi sau khi nhóm tiếp theo đã gửi: không trùng (cùng 1 thông báo), nhưng có thể đảo thứ tự. Sửa: giữ 2 handle, `fire()` thì huỷ Task còn lại; chấp nhận đảo thứ tự và ghi vào `.code_index`.
3. `apps/mac/Sources/Router/AppModel+Mcp.swift:166-168,186-188`: pane attach (`notOwned`) và `restart` trả false đều hiện toast `ws.mcp.reload.help.busy` ("chỉ dùng khi idle / done..."), sai nghĩa với pane attach. Sửa: chọn toast theo `gate.helpKey`; `restart` false thì toast riêng hoặc `unavailable`.
4. `apps/mac/Sources/Router/AppModel+Mcp.swift:117-122`: signature gồm status nên mỗi lần pane claude / codex đổi `working` / `idle` kích 1 probe (tối đa 1 lần / 2s). Không phải timer, nhưng vẫn là vòng gần polling khi agent chạy liên tục. Sửa: chỉ đưa vào signature cờ "đã quá grace" thay vì status, hoặc throttle 10s.
5. `apps/mac/Sources/Router/AppModel+Mcp.swift:105-109`: Task grace sau khi qua guard tự `graces[tabId] = nil`, có thể xoá nhầm Task mới thay thế khi `mcpPaneReady` gọi lại đúng lúc. Rất hiếm. Sửa: so Task identity hoặc bỏ dòng gán nil (đã có `forget`).
6. `apps/mac/Sources/Router/AppModel+Mcp.swift:171-182`: `open` tính trước confirm (cwd, resume id) rồi dùng lại sau khi chủ nhân xác nhận; nếu tab đổi cwd / session trong lúc dialog mở thì resume theo dữ liệu cũ. Sửa: tính lại `reopen` trong `performReloadMcp`.
