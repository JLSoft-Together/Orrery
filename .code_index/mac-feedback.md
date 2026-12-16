# mac feedback (WP-04.16 mac)

- `OrreryUI/Kit/Feedback.swift`: `Feedback.phase / shown` (mốc 100 / 1000 / 3000, hoãn 200 ms) port thuần Swift từ `core_vm::feedback`, test khớp mốc 100 / 1000 / 3000 / +200 (`OrreryUITests/FeedbackTests`). `FeedbackPending` (`begin / end / phase / shown / nextChangeMs`), `FeedbackWait` (`@Observable`, `shown` đổi đúng mốc `nextChangeMs`, `run { }`), `KitTimer.delayed / every` (timer duy nhất, feature không tự `Task.sleep`; lint chỉ quét thư mục `Feature*`).
- `KitButton(feedback:)` khoá click từ 100 ms, spinner từ 1200 ms, nội dung `opacity 0` nên bề rộng giữ nguyên. `DialogCard(feedback:step:)` chặn Esc / scrim, spinner + nhãn bước (từ 3201 ms) ở chân. `KitList(feedback:)` mờ, chặn hit-test, spinner góc phải.
- `scripts/lint-feedback.allow`: chỉ còn 2 peek (hover delay, `RailModel+Peek.swift`, `peek.rs`). `SettingsModel` flash dùng `KitTimer.delayed`, `UpdateModel` poll dùng `KitTimer.every`.
- Chưa có feature mac nào truyền `feedback:` (như win: Kit sẵn, feature chuyển dần).

## Pane + elevation (WP-04.15 mac)
- `Kit/PaneKit.swift`: `PaneCard` + `PanePillTab` (tên `PaneTab` đã có ở Router) đọc `paneChrome` / `elevationChrome`.
- `Theme/Elevation.swift`: `ChromeElevationModifier` / `.chromeElevation(_:)` vẽ ring + shadow theo chrome. `Panel` / `ElevationModifier` còn bản cũ: đổi sang chrome làm lệch snapshot cũ (`KitSnapshotTests` Confirm, `KitWidgetSnapshotTests` controls gallery, `ThemeShapeSnapshotTests` theme sáng); chờ chủ nhân duyệt rồi đổi 1 chỗ + record lại.
- Chi tiết `ElevationChrome` / `PaneChrome` / ffi: `mac-appearance.md`.
