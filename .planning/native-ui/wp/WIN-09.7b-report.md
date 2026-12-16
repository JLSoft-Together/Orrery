# WIN-09.7b report: snapshot scene win khớp mac (đợt 2)

Trạng thái: DONE phần chụp (24 scene x 3 theme core, vi + en longText = 165 ảnh), còn 5 điểm chưa chụp được (bảng cuối).

## Làm được

- Harness mới `apps/win/tests/scene_shots.rs` + `tests/scene_support/{mod,pages,launch}.rs` (feature `qa-shot`, `#[ignore]`). Không cần adapter `seed`: dựng thẳng `Root` / `ChangesView` / `SettingsView` từ `FixtureSource` + `fixture_peers` (dữ liệu cố định, không mạng). Mỗi scene = 1 hàm `Build`, hook `after` chạy sau frame đầu (menu / note / block hiện tại cần bounds đã paint).
- Cửa sổ GPUI thật nhưng đặt tại x=-30000, y=-30000 nên không hiện trên màn hình, không đụng 4317 / 4419. `show:false` cho ảnh trắng nên không dùng. Ảnh 1280x800 scale 1 (nếu scale khác thì resize về cỡ logic).
- Ma trận đọc từ `scenes.json` (scene có `win` trong `platforms` hoặc không có `platforms`): theme core (galaxy, orrery-light, orrery-dark), vi mọi scene, en chỉ scene `longText`. Tên ảnh `<scene>--<theme>--<locale>--<width>.png`.
- `scenes.json`: 11 scene mac chuyển `platforms: ["mac","win"]` (dialog-jump, settings-general, settings-remote, devices, disk, prompts, git-diff, rail, inbox, orbit-grid, orbit-board), 13 scene mới `win-*`, set `win`. `git-log` giữ mac-only (win chưa có view).
- Node: `lib/shots-win.mjs` (`captureWin`), `shots.mjs --harness` (check / record win không cần exe); `lib/shots.test.mjs` +1 test, sửa 1 assert cũ. `node --test apps/e2e-native/lib/*.test.mjs`: 26/26 xanh.
- Lệnh chụp: `cd apps/win; $env:ORRERY_SCENES_OUT=<dir>; $env:ORRERY_SCENES_ONLY=<tên,tên>; cargo test --locked -j 8 --features qa-shot --test scene_shots -- --ignored --nocapture`; hoặc `node apps/e2e-native/shots.mjs record --platform win --harness --set win`.

## Scene (24)

Cặp mac (16): shell-empty (1280, 375, 2560), shell-monitor (1280, 375), shell-workspace, shell-files, dialog-palette, dialog-jump, settings-general, settings-remote, devices, disk, prompts, git-diff, rail, inbox, orbit-grid, orbit-board.

Chỉ win (8 chụp theo gói cần nhìn):

| Scene | Gói | Nội dung |
|---|---|---|
| win-rail-filter | P4.7 | ô lọc có chữ "rail" |
| win-rail-nomatch | P4.7 | không khớp + nút palette |
| win-rail-project-menu | P4.7 | menu đầu project |
| win-board-menu | P4.5 | menu thẻ board |
| win-board-note | P4.5 / P4.6 | popover ghi chú trên thẻ |
| win-orbit-compact | P4.6 | Orbit chế độ compact |
| win-inbox-reply | P4.9 | thẻ chờ được chọn, ô trả lời |
| win-diff-inline | P7.4 | DiffView inline, block hiện tại sau step |
| win-launch-switcher / layouts / restore / close-confirm / agent-choice | P5.10 | 5 dialog |

Board (P4.5) thẻ, Done, lane có trong `orbit-board`; terminal đã có ở `apps/win/tests/golden/term` (03.10W-a), không chụp lại.

## Ảnh

- 165 ảnh PNG tại `apps/win/tests/shots/baseline/` (~20 MB, dưới mức 30 MB nhưng cộng với mac 6,6 MB sẽ gần ngưỡng Q3). CHỜ chủ nhân duyệt, chưa phải chuẩn.
- Sheet gộp 29 scene dark vi 1280: `docs/qa/native/win/1217-sheet.png` (`img-sheet.mjs` không ra file trên máy này, dùng script pngjs, 5 cột, thứ tự theo tên: devices, dialog-jump, dialog-palette, disk, git-diff, inbox, orbit-board, orbit-grid, prompts, rail, settings-general, settings-remote, shell-empty, shell-files, shell-monitor, shell-workspace, win-board-menu, win-board-note, win-diff-inline, win-inbox-reply, win-launch-agent-choice, win-launch-close-confirm, win-launch-layouts, win-launch-restore, win-launch-switcher, win-orbit-compact, win-rail-filter, win-rail-nomatch, win-rail-project-menu).
- Kiểm tự động: không còn 2 scene cùng nội dung (đã sửa 3 cặp trùng: diff-inline, board-note, agent-choice), không ảnh trống.

## Chưa chụp được / giới hạn

| Mục | Lý do |
|---|---|
| git-log | win chưa có view git log |
| win-inbox-reply có chữ nháp | `InboxState::set_draft` không có hàm pub trên `InboxView` (field TextInput private); chỉ chụp thẻ chọn, ô trả lời rỗng. Cần hook pub nhỏ trong features/inbox nếu muốn |
| card-focus P4.6, popover subagent, Done mở rộng, banner mất kết nối P4.5 | chưa có scene (cần thao tác hover / click); thêm bằng hook `after` khi cần |
| hover / pressed / caret | không chụp được offscreen (cửa sổ không focus) |
| settings-general | chứa số version + build (`about_info`), baseline đổi khi bump version |
| Giờ tương đối ("4m") | fixture lấy `Timestamp::now()`, drift vài giây có thể đổi chữ; chưa tiêm clock (cần sửa fixture ngoài phạm vi) |
| width 375 / 2560 | chỉ shell-empty / shell-monitor theo `scenes.json`, ảnh 375 chưa đảm bảo layout mobile (win desktop, min size bị bỏ qua offscreen) |
| theme cũ (xcode-light, dracula) | chưa làm |

## Test

- `cargo test --features qa-shot --test scene_shots -- --ignored`: 165 chụp, 0 fail, 0 skip.
- Node `shots.test.mjs`: 26/26.
- Không đổi file nào trong `apps/win/src`. Lưu ý: compile `host-core` (agent khác sửa `disk/clean`, `remote/quick`) vỡ nhiều lần trong phiên, phải chờ build lại.

## Commit message đề xuất

`test(win): scene snapshot harness (24 scenes x core themes) matching mac names, win-* scenes for rail, board, inbox, launch dialogs, inline diff; shots.mjs --harness`
