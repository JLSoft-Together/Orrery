# mac-disk: công cụ Disk trên app mac (M6, M7)

Màn `FeatureDisk/DiskView.swift`: `Segmented` 9 tab (`DiskTab`: files, clean, dupes, apps, snapshots, move, memory, organize, agent; hẹp thì 2 hàng). `DiskModel.tools` (`Tools/DiskTools.swift`) giữ 8 model suốt đời app, 1 listener `ChannelHub` không gỡ khi rời màn (nếu gỡ, `dupes-done` mất, kẹt "đang chạy").

| File (`Tools/`) | Kênh |
|---|---|
| `CleanModel/View` | `diskclean-categories/scan/delete/cancel/empty-bin/command`, event `diskclean-progress` |
| `DupesModel/View` | `diskmap-dupes(-cancel)`, event `-progress/-done`, xoá qua `diskmap-delete` (chỉ Trash, bản mới nhất mỗi nhóm không chọn được) |
| `AppsModel/View` | `diskapps-list/uninstall/leftovers/delete` (mac: uninstall = chuyển `.app` vào Trash) |
| `SnapModel/View` | `diskmap-schedule-get/set`, `snap-list`, `snap-compare` |
| `MoveModel/View` | `diskmove-list/pick/volumes/plan/run/back/recover/cancel/state`, event `diskmove-progress` |
| `MemoryModel/View` | `sys-sample`, `diskram-snapshot/kill`; không polling |
| `OrganizeDTO/Model/Runs/View/ListViews` | `organize-state/settings/add-source/remove-source/plan/run/undo/junk`, event `organize-changed`; rác xoá qua `diskmap-delete` |
| `AgentDataDTO/Model/View` | `agentdata-state/scan/cancel/clean/strip/move/undo/delete-original/discard`, event `agentdata-event` |
| `ToolCore`, `ToolViews` | `ToolSelection.verify`, `DiskReason`, `DiskOutcome`, `ToolRow`, `DeleteBar`, `FailureList` |

Invariant:
- Ai hỏi confirm: core hỏi cho xoá / gỡ / chuyển ổ / kill và mọi `agentdata-*` (`host-core/src/disk/**`, `hosts/confirm.rs`), app không hỏi lại; `cancelled` = không đổi gì. Core KHÔNG hỏi cho `organize-run`, `organize-undo`, bật auto: app hỏi 1 lần (`OrgTicket`, `OrganizeConfirm` gắn ở `DiskView`, dữ liệu đổi sau khi mở hộp hỏi thì không gửi).
- `agentdata-discard` khi bản chép dở không còn trên đĩa: core chỉ bỏ bản ghi, không hỏi (không xoá gì).
- Lựa chọn lưu kèm size (agent: files + bytes) lúc tick; mục đã đổi / mất thì không gửi, báo `m6.listChanged`.
- Không chọn sẵn mục xoá / dọn (khác Windows: rác Organize cũng không tick sẵn). Kế hoạch Organize vẫn theo Windows: gồm mọi file, bỏ tick để loại trừ.
- Khoá session đang chạy nằm ở core (`running` + `procs`: clean nhóm `idleOnly`, move, undo; strip bỏ qua session đang chạy). App khoá mọi nút khi đang chạy việc hoặc `state.busy`.
- `dupes-done` không có id lượt: `DupesModel.stale` đếm lượt đã huỷ, nuốt `done` / `progress` của lượt cũ; `start` trả `started:false` thì lượt đó không có `done`.
- `diskclean-scan` gửi `roots` = thư mục đang mở ở tab File (trừ `/` và home) và `open` = cwd các pane.
- Event cần có trong `ChannelEventBridge.diskToolEvents`.

Test: `Tests/FeatureDiskTests/{DiskTools,DiskRace,Organize,AgentData}Tests.swift` (kênh giả), snapshot `disk-clean`, `disk-organize`, `disk-agent` trong `DataSceneTests`.

Chưa làm: dung lượng theo project / session (core `agentdata-scan` chỉ trả nhóm + mục cấp 1).

Sunburst (chế độ thứ 3 của bản đồ đĩa, MAC-N3): `Sunburst.swift` (bản Swift của `apps/win/src/vm/sunburst.rs`, core-vm chưa có), `SunburstView.swift` (Canvas + legend, VoiceOver dùng bảng thay thế), `DiskModel+Sun.swift` (nạp con của max 6 thư mục lớn, reply cũ bỏ theo `sunEpoch`). Click thư mục thì mở, file hoặc Cmd-click thì chọn.
