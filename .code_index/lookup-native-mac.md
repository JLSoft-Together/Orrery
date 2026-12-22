# lookup-native-mac: việc -> chỗ bắt đầu (app mac SwiftUI)

Tách từ `lookup-native.md`. Path tính từ gốc repo.

| Việc | Bắt đầu ở |
|---|---|
| Khung app mac SwiftUI, kit OrreryUI, nguồn WS dev | `apps/mac/Package.swift`, `apps/mac/Sources/OrreryUI/Kit/`, `apps/mac/Sources/OrreryBridge/SessionSource.swift` (`mac.md`) |
| Kit mac QR / Markdown / Chart (`kit_geom.rs` FFI), shape theo theme, zoom chung | `apps/core/crates/ffi-swift/src/{kit_geom,shell}.rs`, `apps/mac/Sources/OrreryUI/Kit/{QR,Markdown,Chart,ChartSmall}.swift`, `Theme/{Shape,ShadowCss,ZoomStore}.swift` (`mac-kit-widgets.md`, `mac-appearance.md`) |
| Diff inline / split mac | `mac-git-diff.md` |
| Số đo Orca Changes / diff 3 mức / Files / graph / chip palette mac | `mac-git-orca.md` |
| Git Log mac + watcher FSEvents cho Changes / Log (bảng, graph, diff; mở Cmd+Shift+L, `AppModel+GitLog.swift`, `RepoWatcher.swift`) | `mac-git-log.md` |
| Snapshot scene mac | `mac-scene-snapshots.md` |
| Mirror workspace mac -> host-core (`ccm.workspace.panes`, `ws_save_panes`, `ws_wake`) | `Router/WorkspaceMirrorWriter.swift`, `host-core/.../pane_life.rs` (`mac-app-wire.md`) |
| Devices mac (thanh kết nối, QR, hàng, menu máy giả lập, `devices_ffi.rs`) | `apps/mac/Sources/FeatureRun/{DevicesModel+Connect,DeviceConnectBar,DeviceRowView,DeviceMenu}.swift`, `ffi-swift/src/devices_ffi.rs` (`mac-devices.md`, dialog công cụ `mac-devices-tools.md`) |
| Code view / minimap / syntax mac (`syntax_spans`, `SyntaxHighlighter`) | `ffi-swift/src/syntax.rs`, `mac/Sources/OrreryUI/{Kit/CodeView,Kit/Minimap,Syntax/CodeSyntax}.swift` (`mac-syntax.md`) |
| List lớn mac (NSTableView / NSOutlineView bọc, ngưỡng 2 000, nối Files / Disk / History / LogList), update-event đẩy Swift | `apps/mac/Sources/OrreryUI/Kit/{KitTable,KitTableCore,KitOutline,KitBigList}.swift`, `apps/core/crates/ffi-swift/src/event_tap.rs` (`mac-lists.md`) |
| Board Monitor mac (thẻ, monogram, Done, jump) | `apps/mac/Sources/FeatureOrbit/{Model/BoardCardInfo,Views/BoardCardParts}.swift` (`mac-monitor-board.md`) |
| Card signals mac | `FeatureOrbit/Views/CardSignalsView.swift` (`mac-monitor-board.md`) |
| Inbox mac phím J/K/E/S, snooze, Esc toast, section, popover chip, Hoàn tác (P4.14) | `mac/Sources/FeatureInbox/Views/{InboxView,InboxSections}.swift`, `mac/Sources/Router/{Shell/InboxChip,AppModel+InboxUndo}.swift` (`native-toasts.md`) |
| Rail + footer mac (P4.12-13) | `mac/Sources/FeatureRail`, `Router/Shell` (`mac-rail-shell.md`) |
| Terminal mac input + overlay: policy phím, link Cmd+hover / click, gutter, find (WP-03.10M-b) | `apps/mac/Sources/FeatureTerminal/{TermKeys,TermLinks,TermOverlay,TermFindBar,HubTerminalView+Input}.swift`, `apps/core/crates/ffi-swift/src/term_links.rs` (`mac-core.md`) |
| Terminal mac vẽ SwiftTerm, byte C ABI thẳng IO thread, theme / font (WP-03.10M-a) | `apps/mac/Sources/FeatureTerminal/{PaneFeed,TermTheme,HubTerminalView}.swift`, `OrreryBridge/HotBytes.swift` (`mac-core.md`) |
| Canvas workspace mac: cây layout, stage 1 / 2 / lưới, divider, group frame, drag + compass, layout menu (P5.12) | `apps/mac/Sources/FeatureWorkspace/Views/Canvas/WorkspaceCanvas.swift`, `Model/WorkspaceLayout+Tree.swift`, `apps/core/crates/ffi-swift/src/{ws_geom,ws_drag}.rs` (`mac-workspace-canvas.md`) |
| Settings mac: Appearance 22 theme + custom + random, Shortcuts dialog + rebind, What's new, Update, menu rebind (P10.5 + P10.13) | `mac/Sources/FeatureSettings/{Theme,Shortcuts,Update}/`, `AppShell/Menu/`, `ffi-swift/src/{appearance,shortcuts,update}_ffi.rs` (`mac-settings-theme.md`) |
| Disk mac: dọn rác, file trùng, app + file sót, snapshot + lịch, chuyển ổ, RAM / tiến trình (M6) | `apps/mac/Sources/FeatureDisk/DiskView.swift`, `apps/mac/Sources/FeatureDisk/Tools/` (`mac-disk.md`) |
| Usage + History + Recap mac: hero, chart ngày, models, project table, picker, plan limits stale; history feed, heat / tool stats core, search, recap + CSV / MD (P11.8-9) | `apps/mac/Sources/{FeatureUsage,FeatureDisk/History*}`, `ffi-swift/src/{usage_ffi,history_ffi}.rs` (`mac-usage-history.md`) |
| History tool MCP / skill chưa dùng 30 ngày (HIS-007), feed lịch sử core đã nối | `apps/mac/Sources/FeatureDisk/{HistoryUnusedView,HistoryModel}.swift`, `ffi-swift/src/history_ffi.rs` (`mac-history-unused.md`) |
| App mac nối terminal / tips / dialog / INB-010: `wireAppHooks`, parked + onOpenFile, tips toast, dialog overlay chính, Ctrl+Opt+Q (MAC-WIRE) | `apps/mac/Sources/Router/AppModel+{Terminal,Tips}.swift`, `AppShell/Menu/KeyMonitor.swift` (`mac-app-wire.md`) |
| Jump palette Cmd+J mac (session / worktree / project / máy, tách Cmd+K) | `apps/mac/Sources/FeaturePalette/{Jump,PaletteModel,PaletteView}.swift`, `Router/AppModel+Palette.swift::jumpModel` (`mac-palette.md`) |
| App rail 40 + sidebar phải 350 (Changes / Files / Git log, Cmd+L) + header pane 24 mac (MAC-ORCA-C1) | `apps/mac/Sources/FeatureRail/Views/AppRailView.swift`, `FeatureWorkspace/Model/RightSide.swift`, `FeatureWorkspace/Views/{RightSidePanel,PaneHead}.swift`, `Router/AppModel+{AppRail,RightSide}.swift` (`mac-orca-shell.md`) |
| Tab h26 / rail 280 / mark trạng thái / chat 736 + composer / divider trễ 200 / terminal 14 + line fit mac (MAC-ORCA-C2) | `apps/mac/Sources/OrreryUI/Kit/{Tabs,StatusMark,DividerChrome,ListRow}.swift`, `FeatureWorkspace/Views/ChatView.swift`, `FeatureWorkspace/Model/{ChatMetrics,PaneFocusDim}.swift`, `FeatureTerminal/TermFit.swift` (`mac-orca-workspace.md`) |
| Thẻ Các bước / Đã đổi file cuối lượt chat, chip "3/6 bước" Inbox (PLAN-CARD-MAC) | `apps/mac/Sources/OrreryBridge/PlanCard.swift`, `OrreryUI/Kit/{PlanCardView,ChangedFilesView,PlanChip}.swift`, `FeatureWorkspace/Model/ChatTimeline+Turns.swift`, `OrreryBridge/{PlanLog,PlanFeed}.swift`, `Router/AppModel+PlanFeed.swift` (`mac-plan-card.md`) |
| a11y nhãn / value Git Log refs, History, Usage, Inbox (MAC-B12C) | `FeatureGit/Log/GitLogRefTree.swift`, `FeatureUsage/UsageA11y.swift`, `FeatureDisk/HistoryA11y.swift`, `FeatureInbox/Views/InboxA11y.swift` (`mac-a11y-b12c.md`) |
| Sửa + lưu file mac, tự lưu, conflict, cổng đóng tab / áp layout / thoát app khi còn chữ chưa lưu (M1a) | `apps/mac/Sources/FeatureFiles/Model/{FileEdit,EditorDesk,FilesModel+Edit}.swift`, `Router/AppModel+Editor.swift`, `AppShell/Core/QuitFlow.swift`, `ffi-swift/src/editor_ffi.rs` (`mac-files-edit.md`) |
| Nháp khôi phục, tạo / đổi tên / xoá trong cây file, xin quyền thư mục trên mac (M1b) | `apps/mac/Sources/FeatureFiles/Model/{DraftQueue,FileDraft,DraftCenter,FilesModel+Entry,FilesModel+Access}.swift`, `ffi-swift/src/files_ffi.rs` (`mac-files-drafts.md`) |
| So sánh chữ / worktree, tìm trong thư mục + TODO, outline, F12, xem trước Markdown / JSON trên mac (M8) | `apps/mac/Sources/FeatureFiles/Model/{FinderModel,CodeOutline,DocPreview,TextCompareModel}.swift`, `FeatureGit/Worktree/WorktreeCrossModel.swift` (`mac-code-nav.md`) |
| Setup / cleanup worktree, checklist merge, incoming / outgoing, so ảnh commit, chip CI, gỡ rồi cài lại, file trong log Run (M12a) | `apps/mac/Sources/FeatureGit/Worktree/WorktreeModel+Config.swift`, `FeatureRun/{DeviceReinstall,RunLogRefs}.swift` (`mac-git-remote.md`, `mac-run.md`) |
| Backup pref mac, turn review theo session, che secret diff, problem bar config custom, hoàn tác xoá checklist (M13a) | `apps/mac/Sources/FeatureSettings/Recovery/PagePrefs.swift`, `FeatureGit/Checkpoints/{TurnReviewDialog,DiffMask}.swift`, `FeatureRun/RunModel+Scan.swift`; `mac-git-checkpoint.md`, `mac-run.md`, `mac-settings-setup.md` |
| Xem trước layout / drawable Android, ảnh, Flutter trong pane Files mac (M13b) | `apps/mac/Sources/FeatureFiles/Model/{RenderRules,RenderPreviewModel,PreviewImage,FlutterPreviewModel}.swift`, `FeatureFiles/Views/{RenderPreviewPane,RenderResultViews,FlutterPreviewPane}.swift` (`mac-preview.md`) |
| Run: công cụ dự án, panel HTTP (MAC-N1) | `FeatureRun/ToolDialogs.swift` (`mac-run.md`) |
| MAC-N3: sunburst, F12, YAML, chụp máy, đính kèm | `mac-{disk,code-nav,run,agent-tools}.md` |
