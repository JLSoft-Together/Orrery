# mac Orca C2: tab, rail, chat, divider, status mark, terminal (MAC-ORCA-C2)

Report: `.planning/native-ui/wp/MAC-ORCA-C2-report.md`. Đường dẫn tính từ `apps/mac/Sources/`.

| Mục | File | Ghi chú |
|---|---|---|
| 7 tab | `OrreryUI/Kit/Tabs.swift` | `Tab(dividerAfter:)` h26 bo 8 không viền, min 88 max 220, nút đóng hiện khi hover / tab đang chọn, vạch ngăn ẩn khi hover; `TabDivider.between(active:count:index:)` thuần (chỉ giữa 2 tab chưa chọn); `TabStrip` h36 đệm / gap 6 |
| 7 | `FeatureWorkspace/Views/WorkspaceView.swift` | truyền `dividerAfter`, bọc pane `PaneFocusDim.opacity` |
| 10 terminal | `FeatureTerminal/TermFit.swift`, `TermTheme.applyFont`, `TerminalRegistry` | mặc định 14 (`Dim.Terminal.fontSize`); `lineSpacing` = mức nhỏ nhất (1.0 đến 1.3 bước 0.01) mà cụm dấu tiếng Việt chồng (probe `Dim.TermFit.probe`) không bị cắt; con trỏ khối là mặc định SwiftTerm (`blinkBlock`) |
| 10 default | `OrreryBridge/Prefs.swift` (`registered`), `Router/AppModel.swift:122` | `register(defaults:)` cỡ 14: chỉ áp khi key `ccm.mac.term.fontSize.v1` chưa có, giá trị đã lưu giữ nguyên, không ghi ra đĩa |
| 11, 12 rail | `OrreryUI/Kit/ListRow.swift` (`ListRowStyle.rail{Host,Project,Worktree,Agent}`, `ListRowTint.rail`, `.subtitle`), `FeatureRail/Views/RailRowView.swift`, `FeatureRail/Model/RailWidth.swift` | rộng 280 (`Dim.Rail.width`), host 32 / project 28 / session + agent 24, thẻ worktree 2 dòng (tên + `rail.worktree.sessions`, kèm "worktree" nếu linked) bo 10; tint rail chọn 7.5% / 9%, hover 4.5% / 5.5% (`Dim.Tint`); thụt 10 giữ |
| 13 status | `OrreryUI/Kit/StatusMark.swift`, `StatusBadge.swift` (`StatusIcon`), `Icon.swift` | working = vòng cung 12 bước 100 ms (Reduce Motion: vòng tĩnh), waiting = `questionmark.bubble`, done = `checkmark`; luôn kèm nhãn a11y / chữ |
| 24, 25 chat | `FeatureWorkspace/Views/ChatView.swift`, `Model/ChatMetrics.swift`, `OrreryUI/Kit/TextField.swift` (`PromptBox`, `ComposerSendButton`) | cột max 736 (lề 12 / 16 từ 640), chữ 14, dòng 1.625 (`lineSpacing` bù từ 1.2), tin user 80% bo 14 canh phải; composer bo 14 đệm 6 chữ 14; gửi là nút icon tròn 28 có `accessibilityLabel` + `.help` |
| lệch 10 OP10 | `Localizable.xcstrings` | `chat.composer.file` = "file", `chat.composer.command` = "command" / "lệnh" (ký hiệu do icon `at` / `slash`) |
| 26 divider | `OrreryUI/Kit/DividerChrome.swift`, `SplitDivider.swift`, `FeatureWorkspace/Views/Canvas/CanvasDivider.swift` | vạch 1px màu seam (`p.line`), hover trễ 200 ms (`delayedHover`) hiện dải 10 rộng 6% (kéo 14%) + vạch accent 2; cursor đổi ngay; bỏ grip 3 chấm |
| 27 | `FeatureWorkspace/Model/PaneFocusDim.swift` | opacity 0.9 chỉ cho pane terminal (session / shell, mode terminal) của nhóm không focus khi có >= 2 nhóm |
| Token | `OrreryUI/Theme/Dim+Workspace.swift` | `Dim.RailRows`, `Dim.StatusMark`, `Dim.TermFit`, `Dim.ChatSend` |

Test: `OrreryUITests/WorkspaceOrcaMetricsTests`, `FeatureWorkspaceTests/ChatOrcaTests`, `FeatureTerminalTests/TermOrcaTests`, `FeatureRailTests/RailInteractionTests` (`RailWidthTests` chuẩn 280).

MAC-FIX-B4: `DelayedHover` onDisappear reset `shown` + pop cursor (theo cờ `inside`); `PaneFocusDim` không còn `.opacity` (ép offscreen), dùng lớp phủ màu nền terminal `veilAlpha` trong `GroupView.terminalVeil`, tắt khi zoom, khi chỉ 1 group hiện, hoặc không group nào focus (`PaneFocusDim.dimmed`); `TermFit.cachedSpacing` cache theo (fontName, pointSize). Test: `ChatOrcaTests` (PaneFocusVeilTests), `FeatureTerminalTests/TermFitCacheTests`.

## MAC-RESTORE (21/12): khôi phục workspace lần trước (LAY-009 / 010)

- `FeatureWorkspace/Model/RestorePlan.swift`: `RestoreMode` (ask / auto / off, mặc định ask, key pref `ccm.workspace.restoreMode` chung với win, Settings picker `wsRestore.*` có sẵn), `RestoreRun`, `RestoreDecision.decide` (giống `startup_plan`: chỉ lần chạy đầu, có "lần trước", chưa có pane; off thì không; auto khôi phục thẳng, kể cả lần trước crash; ask hiện picker), `RestoreProject`, `SavedLayout.restoreProjects` (gom theo cwd, đếm tab shell / session), `SavedLayout.filtered(choice, gone:)` (bỏ shell project không chọn hoặc thư mục không còn; layoutOnly bỏ shell; changes / files / log luôn giữ; giữ nguyên số group để `restore` tự remap tree), `RestorePicker` (mặc định tick mọi project còn thư mục, khác win là win mặc định bỏ tick nếu không unclean).
- `RestoreStore` (`ccm.mac.restore.last.v1` = `SavedLayout` JSON, `ccm.mac.restore.clean.v1` = cờ tắt sạch): `previous` đọc 1 lần lúc init, `unclean` = có previous mà không có cờ clean, cờ bị xoá lúc init; `note(layout)` gọi từ `pushCoreContexts` (mỗi `refresh`, chỉ ghi khi groups / tree đổi, layout rỗng không ghi đè), `finish` gọi ở `AppModel.stop()` (snapshot + cờ clean).
- `Router/AppModel+Restore.swift`: `offerRestore` (kiểm thư mục tồn tại ngoài main thread, decide, `openLayout(filtered)` hoặc overlay `.restore(RestorePickerModel)`); `scheduleStartLayout` ưu tiên `layouts.startLayout` (layout đặt làm start), không có thì mới hỏi / tự khôi phục lần trước. `RestorePickerDialog` (DialogCard `.lg` 520). Khôi phục không submit prompt, không resume agent: tab session chỉ gắn lại nếu session còn sống, shell mở ở cwd cũ (giống win).
- Test: `FeatureWorkspaceTests/RestoreTests`, scene `SceneSnapshotTests/RestoreSceneTests` (baseline `restore-picker--*`).
