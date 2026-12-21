# mac-plan-card (PLAN-CARD-MAC)

Thẻ "Các bước" + khối "Đã đổi N file" cuối lượt chat, chip tiến độ ở Inbox. Hợp đồng DTO: `.planning/PLAN-chat-plan-card.md` mục 9. Chỉ hiển thị, không gửi gì vào session.

## Chat thật

`Router/RootView.swift` (`case .chat`) -> `AppModel.chatItems(ref)` (`Router/AppModel+PlanFeed.swift`): `ChatTimeline.build` từ `MonitorState` rồi `ChatTurnCards.make(turns, activity:, base:)` + `ChatTimeline.inserting`. `.task(id: planStamp)` gọi `refreshPlan` (debounce 400 ms, không polling): chat pane dùng `ccm:chat` op `poll` (reset / gen đổi thì `page`), Inbox scan dùng `page`. Chỉ session local; remote không có thẻ.

## File

- `OrreryBridge/PlanCard.swift`: `PlanCardDTO` / `PlanStepDTO` / `ChangedFileDTO` (mirror hợp đồng FFI), `PlanCardModel.from(dto, id:, stale:)` (max 30 bước, 160 ký tự / bước, recap max 300, status lạ -> pending, bước rỗng -> nil), `PlanProgress` (label "3/6", clamp), `ChangedFilesModel` (thu gọn 3, `hiddenCount`, tổng, `approx` mặc định true), `PlanFocus.shared` (chip Inbox xin focus, `consume(for:)`), `ScrollRequest`.
- `OrreryUI/Kit/PlanCardView.swift`: header + thanh tiến độ + bước (done check đặc / active vòng chấm `symbolEffect(.pulse)` chỉ khi `theme.motion == .full` và không stale / pending nét đứt), dòng subagent dưới bước active, recap, chân thẻ nguồn + trạng thái (Đang chạy / Hoàn tất / Cũ). `Dim+Plan.swift`.
- `OrreryUI/Kit/ChangedFilesView.swift`: header `~+a −r`, hàng file (badge A/M/D + mini bar + số), "Xem thêm N" / "Thu gọn", nút "Xem thay đổi" (callback `viewChanges`).
- `OrreryUI/Kit/PlanChip.swift`: chip vòng tiến độ + "3/6 bước" (+ "Cũ").
- `FeatureWorkspace/Model/ChatTimeline+Turns.swift`: `ChatTurnCards(anchor:plan:files:)`, `ChatTimeline.inserting`, `build(..., turns:)`; thẻ chèn sau item anchor, không anchor thì cuối (trước `needsYou`). `ChatItemKind.plan` / `.changedFiles`.
- `ChatView`: `session:`, `viewChanges:`, `PlanFocus` -> `KitList(scrollTo: ScrollRequest)` cuộn tới thẻ plan cuối.
- Inbox: `InboxMachineInput.plans[terminalId]`, `InboxGroup.plan`, chip ở header nhóm, `InboxActions.openPlan` -> `AppModel.openPlan` (`Router/AppModel+PlanChip.swift`: `openSession` + `PlanFocus.ask`).
- `viewChanges` = `AppModel.viewDiff(ref)` (mở ChangesPane có sẵn).

## Nối dữ liệu (ccm:chat)

- `OrreryBridge/PlanLog.swift`: parse JSON `k:"plan"` / `"files"` / `"me"` (item lạ bỏ qua; id `p:<turn>` / `f:<turn>` ghép chung 1 `PlanTurn`; `rev` mới thay cũ cùng id; gen đổi xoá hết). Files: status luôn "M" (core không có A/D), `more` bỏ qua. `subagents_running` chỉ giữ ở thẻ plan mới nhất. `nextPromptAt` = `at` của `me` kế tiếp.
- `OrreryBridge/PlanFeed.swift`: `PlanRequest` (id, codex, cwd, watch, stamp), `refresh` (debounce + gate stamp + 1 request chạy mỗi session), `scan` (max 12 terminal chưa kết thúc, bỏ log của terminal đã xoá), parse chạy `Task.detached`; `onProgress` -> `refreshInbox`.
- Neo thẻ: `FeatureWorkspace/Model/ChatTimeline+Anchor.swift` = event activity cuối trước prompt kế (không có prompt kế thì cuối list); cùng anchor giữ thứ tự lượt.
- Inbox: `refreshInbox` -> `scanPlans()` + `localPlanProgress` -> `InboxMachineInput.plans` (stale khi session kết thúc / mất kết nối).
- Core giữ max 4 watch `ccm:chat`: bị đẩy ra thì poll trả reset, mac tự `page` lại. Stale = `PlanCardModel.markedStale`.
- Bước active có chữ "Đang làm" (`plan.step.active`) cạnh bước; done = icon check + header tiến độ, pending = nét đứt.

## Test

`OrreryBridgeTests/{PlanCardModelTests,PlanLogTests}` (+ `PlanFeedTests`), `AppShellTests/ChatPlanWiringTests`, `FeatureWorkspaceTests/ChatPlanAnchorTests`, `FeatureWorkspaceTests/ChatPlanCardTests`, `FeatureInboxTests/InboxPlanChipTests`, `OrreryUISnapshotTests/PlanCardSnapshotTests` (+ `PlanCardGeomTests`).
