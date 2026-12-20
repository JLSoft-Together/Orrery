# MAC-1221 batch 8 review: commit 9a0442f7 và fec56cb0

Phạm vi: chỉ đọc, không build, không sửa code. Nguồn: `git show` từng file Rust, Swift, TS.

Kết luận: không có HIGH. 4 MED, 6 LOW. Khối Rust (ffi, serde, provider, facade) sạch. Rủi ro nằm ở `Notifier.grouped` (Swift).

## Đã kiểm, không có lỗi

- Cửa sổ 8s: `GROUP_WINDOW_MS = 8000`, `join_group` dùng `at - started_at <= 8000`, cửa sổ cố định từ member đầu, đúng spec. Test Rust có ca `window_closes_and_same_member_counts_once`.
- Không có timer nào trong cách làm này: cửa sổ chỉ được xét lười khi có event kế tiếp. Vì vậy không có timer rò khi app tắt hay khi nhóm đổi (xem LOW-1).
- security / error không gom: `grouped` chỉ nhận `.done` và `.waiting`, còn lại đi `policy.decide`.
- Tag thông báo nhóm `ccm-group|<startedAt>` giữ nguyên trong cả cửa sổ nên các lần join thay thế nhau, không chồng.
- Mask và độ dài: title và body nhóm đều qua `NotificationText.sanitize` (mask secret, bỏ ký tự điều khiển, max 120 ký tự).
- i18n: `notify.group.done / waiting / more` có đủ en và vi. Không thấy "·" hay em dash trong phần thêm. Không có comment nào trong diff (Rust, Swift, xcstrings).
- `SessionRecord.provider`: macro `record!` đã sinh `#[serde(default, skip_serializing_if = "Option::is_none")]`, record cũ đọc được, record codex mới serialize có `provider`. `parse_record` đọc lại bằng `text(r, "provider")`, có test round trip và test record cũ. `FIELDS` khớp TS (`shared_ts.rs`), TS `provider?: Provider` khớp. Không file golden nào bị đổi trong diff.
- FFI: `count()` chặn NaN, âm, tràn trước khi ép `u32`. Không có `unwrap` hay `expect` ngoài test trong `notify_group_ffi.rs` và `head_actions_ffi.rs`. `pinned_limit` xử lý `None`, NaN, `<= 0`. Kiểu uniffi (`Record`, `Enum`, `Option<f64>`, `Vec`) hợp lệ.
- `fec56cb0`: `facade::install_preview_ipc` bọc đúng một dòng `preview::ipc::install`, đã vào danh sách `FACADE` của layer-rules và bảng SPEC-00 mục 5.3. `ffi-swift` không còn gọi `host_core::preview` trực tiếp.
- File ≤ 400 dòng: `Notifier.swift` 222, `PaneHead.swift` 211, `history.rs` 184, các file ffi mới 88 và 119.

## HIGH

Không có.

## MED

1. `apps/mac/Sources/FeatureNotify/Notifier.swift:88-93, 101-110`: `grouped()` chạy trước `policy.decide` nên từ event thứ 2 trở đi trong nhóm bỏ qua limit perProject và bộ đếm `held` (coalesced). Event đầu bị `policy` giữ (`.hold`) vẫn được đếm vào nhóm. Sửa: gọi `policy.decide` trước, chỉ cho event `.deliver` vào `grouped()`; event `.hold` thì không join.
2. `Notifier.swift:44-50` (`OutgoingNotification.group`): thông báo nhóm đặt `reply = false`, `viewChanges = false`, rồi `replaces` xoá các thông báo lẻ của session đang `waiting`. Chủ nhân mất nút reply trên toast (ngoại lệ 10 trong CLAUDE.md: reply từ thông báo OS cho pane waiting). Sửa: nhóm có session waiting local thì không xoá thông báo lẻ của session waiting đó, hoặc giữ `reply = true` gắn vào `lead` khi `lead` waiting và local.
3. `Notifier.swift:100` và `UserNotificationPoster.post` (`center.removeDeliveredNotifications`): mỗi thông báo `post` chạy trong một `Task` riêng, không có thứ tự. Trong cùng một lần `observe`, thông báo lẻ của event 1 và thông báo nhóm của event 2 chạy song song. `authorize()` là `await` nên lệnh xoá có thể chạy trước khi thông báo lẻ được gửi, thông báo lẻ còn lại bên cạnh nhóm. Sửa: post tuần tự trong một `Task` duy nhất theo thứ tự `out`, hoặc nhóm `out` thành một task.
4. `apps/core/crates/core-monitor/src/monitor/publish.rs:136`: `find(|a| a.role == AgentRole::Main)` trên `store.agents_of(id)` chưa lọc. Một terminal có thể giữ cả Main claude và Main codex (dòng 122 chủ ý giữ agent codex khi gỡ stale). Lấy cái đầu theo thứ tự chèn có thể cho provider sai khi chạy codex sau claude trong cùng pane. Chưa có test nào phủ `record_of` với session codex. Sửa: chọn Main theo thứ tự rõ ràng (cái cập nhật gần nhất, hoặc `rfind`), thêm test `record_of` codex.

## LOW

1. `Notifier.swift:101-110`: `group` và `groupRefs` không bao giờ bị xoá khi hết cửa sổ, tên session (title) nằm lại trong bộ nhớ tới event kế. Không rò timer, nhưng nên `group = nil` khi `now - startedAtMs > windowMs`. `NotifyGroup.windowMs` hiện chưa được dùng ở đâu trong Swift.
2. `apps/core/crates/ffi-swift/src/notify_group_ffi.rs:50`: `notify_group_names_shown` được export nhưng Swift không gọi (code chết). Bỏ export hoặc dùng.
3. `apps/mac/Sources/FeatureWorkspace/Model/PaneHeadPlan.swift:37-45` và `PaneHead.swift:139-148`: core `menu_keys` luôn đẩy `Prompts` cho agent, mac map thành `more.queue`. Slot `.queue` ở thanh (pinned hoặc hover) đã có sẵn, nên menu `...` hiện thêm mục Queue trùng. Sửa: chỉ map `.prompts` khi slot queue đang không hiện, hoặc bỏ map `.prompts`.
4. `PaneHeadPlan.swift:22`: `HeadActions.plan` nhận `agent: tab.sessionId != nil`, trong khi `agent` cục bộ gồm cả `source == .shell`. Tab shell không được core tính là agent, menu trống. Nên giữ, nhưng ghi vào `.code_index/` để không lệch về sau. `phone` luôn `nil`, mục Phone chưa nối.
5. `Localizable.xcstrings` key `notify.group.waiting`: en `"%d need you"` sai ngữ pháp khi N = 1 ("1 need you"). Sửa: en `"%d waiting for you"`.
6. `apps/win/src/vm/core_source.rs:217`: win vẫn gọi `host_core::preview::ipc::install` trực tiếp, không qua `facade::install_preview_ipc` vừa thêm. SPEC-00 5.3 ghi chủ ý như vậy, nhưng nên đổi sang facade cho đồng nhất khi win được chạm lần sau.
