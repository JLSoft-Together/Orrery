# mac-disk: công cụ Disk trên app mac (M6)

Màn `FeatureDisk/DiskView.swift`: `Segmented` 7 tab (`DiskTab`: files, clean, dupes, apps, snapshots, move, memory). `DiskModel.tools` (`Tools/DiskTools.swift`) giữ 6 model suốt đời app, 1 listener `ChannelHub` không gỡ khi rời màn (nếu gỡ, `dupes-done` mất, kẹt "đang chạy").

| File (`Tools/`) | Kênh |
|---|---|
| `CleanModel/View` | `diskclean-categories/scan/delete/cancel/empty-bin/command`, event `diskclean-progress` |
| `DupesModel/View` | `diskmap-dupes(-cancel)`, event `-progress/-done`, xoá qua `diskmap-delete` (chỉ Trash, bản mới nhất mỗi nhóm không chọn được) |
| `AppsModel/View` | `diskapps-list/uninstall/leftovers/delete` (mac: uninstall = chuyển `.app` vào Trash) |
| `SnapModel/View` | `diskmap-schedule-get/set`, `snap-list`, `snap-compare` (chỉ so snapshot với lần quét hiện tại) |
| `MoveModel/View` | `diskmove-list/pick/volumes/plan/run/back/recover/cancel/state`, event `diskmove-progress` |
| `MemoryModel/View` | `sys-sample`, `diskram-snapshot/kill`; không polling, chỉ tải khi mở tab / bấm |
| `ToolCore`, `ToolViews` | `ToolSelection.verify`, `DiskReason`, `DiskOutcome`, `ToolRow`, `DeleteBar`, `FailureList` |

Invariant:
- Core tự hỏi confirm cho mọi xoá / gỡ / chuyển / kill (`host-core/src/disk/**`, xoá hẳn hỏi 2 lần). App KHÔNG thêm confirm; phản hồi `cancelled` = không đổi gì.
- Lựa chọn lưu kèm size lúc tick; trước khi gửi, mục đã đổi / mất thì không gửi, báo `m6.listChanged`.
- Không chọn sẵn kết quả nào (chỉ nhóm quét `preselect` theo core).
- `diskclean-scan` gửi `roots` = thư mục đang mở ở tab File (trừ `/` và home, core từ chối) và `open` = cwd các pane (`Router/AppModel+AgentTools.swift`); app Windows không gửi 2 trường này.
- Event cần có trong `ChannelEventBridge.diskToolEvents`.

Test: `Tests/FeatureDiskTests/DiskToolsTests.swift` (kênh giả), snapshot `disk-clean` trong `DataSceneTests`.

Chưa làm: sunburst, Organize / dữ liệu agent (M7).
