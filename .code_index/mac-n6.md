# mac: vá vòng soát 2 (MAC-N6)

| Mảng | Chỗ | Bất biến |
|---|---|---|
| Compact / handoff | `FeatureAgentTools/Compact/`, `Router/AppModel+Compact.swift` | chỉ điền chữ, không Enter; đang chạy thì khoá handoff + `/compact`, resume vẫn điền; chữ về muộn sau khi đóng bị bỏ |
| Quét lỗi terminal | `FeatureTerminal/{TermScanCursor,TermProblemScanner,HubTerminalView+Scan}.swift`, `Router/AppModel+TermProblems.swift` | chỉ pane hub, root = tab Files + root Run; max 5000 dòng / 1000 lỗi; bỏ màn alt; hết hạn khi Enter / lệnh mới; kết quả muộn bỏ theo epoch |
| Công cụ dev | `FeatureAgentTools/DevTools/` | logic theo `apps/win/src/vm/devtools.rs`; không lưu, không log chữ nhập |
| Menu rail gộp / tách / chuyển nhóm | `FeatureWorkspace/Model/WorkspaceLayout+Regroup.swift`, `Router/AppModel+RailRegroup.swift` | menu không có submenu: mỗi nhóm đích một dòng |
| Notify từ core về công tắc | `FrameDto.notify` -> `CoreEntities.notify` -> `MonitorState.notify` -> `SettingsPrefStore.mirrorNotify` | chỉ áp khi giá trị core đổi; không gửi ngược (`notifySent`) |
| Công tắc chết | bảng ở `.planning/native-ui/GAP-mac-round2.md` | ẩn khỏi trang + `SettingsIndex`, giữ `PrefDefs` |
| Âm chờ | `Notifier.chime`, `SettingsPrefStore.chimes` | security đã có banner kêu thì không chime thêm |
| Thả tệp không có terminal focus | `Router/AgentChoice.swift`, `Router/AppModel+FileDrop.swift` | 0 agent báo, 1 hoặc agent đang focus điền luôn, nhiều thì hỏi |

Test: `AppShellTests/N6ShellTests`, `FeatureAgentToolsTests/{Compact,DevTools}Tests`, `FeatureTerminalTests/TermProblemScanTests`, `SceneSnapshotTests/N6SceneTests`.
