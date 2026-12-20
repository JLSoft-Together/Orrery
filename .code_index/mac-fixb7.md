# mac FIX-B7 (2026-12-20, sửa review batch 7)

Report: `.planning/native-ui/wp/MAC-FIX-B7-report.md`. Liên quan: `mac-launch-tabs.md`, `mac-settings-theme.md`.

- Provider resume: `FeatureDisk/ResumeProvider.swift` (`infer(model:)`: chứa opus / sonnet / haiku / fable hoặc bắt đầu `claude` = claude; bắt đầu `gpt` / `o3` / `o4` / `codex` = codex; còn lại nil; `resolve(live:model:)`: session live thắng, chỉ claude / codex resume được). `HistoryRow.model` đọc từ `FeedRecord.model`. `AppModel.resumeProvider(for:)` nil thì `resumeList` bỏ hàng, `resumeHistory` toast `history.resume.noProvider`. Không đổi core, không mặc định claude.
- Cache resume: `NewSessionModel.cachedResume` theo `(project, hooks.stamp())`, stamp = `HistoryModel.revision` (tăng khi feed / data / hasTerminals đổi). Shimmer resume timeout 5s (`LaunchResume.loadTimeout`, `resumeTimedOut`) rồi `InlineNote` lỗi + nút thử lại (`retryResume` gọi `history.appeared` + `askIfNeeded`).
- Tab strip: `OrreryUI/Kit/Tabs.swift` đo width bằng `Color.clear` nền (không phụ thuộc nội dung), tab + trailing vẽ trong `overlay` + `.clipped()`; `onWidth` = vùng cho tab (trừ pad + nút `+`). `TabOverflow.plan` giữ thứ tự gốc: cửa sổ liền kề kết thúc ở tab active khi active >= capacity. Chip `+N` có `StatusIcon` khi waiting / error, a11y label nối tone, menu có "Đóng <tab>" cho từng tab ẩn. Width 0 (chưa đo) vẫn trả hết tab: strip đã clip nên không đẩy layout.
- F2: `KeyRouter.decide` chỉ `.renameTab` khi không `terminalFocused`; terminal đổi tên bằng double click / menu tab.
- Inbox: `InboxPanel` focus bằng `@FocusState` + `onAppear`; `inboxDismissed` gộp 1 toast (`ToastCenter.inboxUndo`), Undo khôi phục hết số đã gộp (`inbox.toast.dismissedN`); `restore` chỉ select khi card còn.
- Key look 1 nguồn: `AppearancePrefs.*Key` trỏ `Density.key` / `ThemeStore.clearTermKey` / `ThemeStore.starsPanelsKey`.
- starsPanels mặc định TẮT (key = "1" mới bật), theo rule panel solid; `.planning/native-ui/DECISIONS.md` 2026-12-20 FIX-B7.
- Không sửa: `dismissed` không prune (cần build lần 2 không lọc, lợi nhỏ); sortKey `*10` giữ, test khoá `kind.rank < 10`.
