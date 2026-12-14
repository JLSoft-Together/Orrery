# apps/mobile index, phần cũ (v114 đến F12)

## Nhiều máy (U3 + F9, v114)

- `lib/remote/live_set.dart::liveMachineIds` (active + máy đang mở, bỏ revoked), `diffLive` -> `LiveDiff`.
- `lib/remote/remote_host.dart::RemoteHost.setLive(next)`: xếp hàng tuần tự qua `_liveOp`. Máy không live: `restoreFromCache`.
- `RemoteHost.peek(id, timeout 12s, onFresh)`: nối nhanh, có snapshot tươi thì `onFresh` rồi ngắt.
- `lib/ui/multi_machine_providers.dart`: `openMachinesProvider`, `liveSyncProvider`, `machineLabelsProvider`, `pushedWaitingProvider`, `pushWaitingOverrideProvider(id)`, `machineWaitingProvider(id)`, `allWaitingProvider`.
- `lib/push/waiting_record.dart`: kv `push.waiting.v1`, hạn 7 ngày, tối đa 64 máy; `readPushedWaiting(kv)`, `effectiveWaiting(...)`.

## Chia sẻ vào session (F10)

- Android: intent-filter `ACTION_SEND` (`text/*`, `image/*`), `MainActivity.takeShareIntent` + `ShareIntentReader.kt` (ảnh max 8 MiB, file 1 MiB) -> channel `dev.ccm.orrery.remote/share` (`ready` + `share`). Không package mới.
- `lib/share/`: `share_model.dart` (thuần: `classifyShare`, `findSecrets` / `maskSecrets`, `fitText` max 32 KiB, `planShare`), `share_source.dart`, `share_host.dart`, `share_page.dart`, `share_insert.dart`.
- Chèn = `crashDraftProvider.put` rồi `pushReplacement` ChatScreen (không submit). `pane_picker.dart::PaneRow` public.

## Review diff (F11)

- `ui/viewers/diff_model.dart` (pure): `parseDiff`, `foldRows`, `rowsFor` (gập hunk > 80 dòng), `lineRef` (dòng diff -> số dòng mới, del -> số cũ). `diff_view.dart` nhận `comments` + `onLine`.
- `review_model.dart` (pure): `ReviewDraft` (key `review.draft.v1.<machine>|<root>`), `buildReviewPrompt` (max 2000 ký tự, phần dư `left`). `review_state.dart::reviewProvider((machineId, root))` ghi SecureKv.
- `diff_pager.dart::DiffPager`, `diff_page.dart::DiffPanel`, `review_sheet.dart`, `review_bar.dart`, `review_send.dart::sendReview`: `pickAgentPane` (`run/crash_send.dart`) -> `crashDraftProvider` -> composer `fill`, không submit; xoá draft sau khi chèn.

- U2: `input_bar.dart::ExtraKeysRow`, `terminal_surface.dart` (chụm đổi cỡ chữ, max 28), `terminal_zoom.dart` (key `term.font.v1.<paneKey>`), `read_text.dart`, `read_page.dart`, `read_button.dart`.

## Chế độ đi ngủ (F12)

- `lib/sleep/sleep_rules.dart` (thuần): `SleepConfig` (kv `sleep.cfg.v1`, mặc định 23:00-07:00), `inSleep` / `nightEnd` / `nightKey` theo `offset`, `pushVolume` (security / open / apk / test luôn loud; `keepWaiting` = permission + question + attention), `NightTally`, `summarizeNight`.
- `sleep_digest.dart::SleepDigest`: `note(kind)` đếm done / error (`sleep.log.v1`) rồi `refresh` đặt lịch qua `DigestScheduler` lúc hết đêm; `settle` ghi `sleep.sent.v1` (1 lần mỗi đêm). Waiting từ `push.waiting.v1`.
- `local_digest.dart::LocalDigestScheduler`: `zonedSchedule` id 7012, `tz.UTC`. `initialize: true` chỉ ở isolate nền.
- Quiet: `PushNotice.quiet` -> kênh `attention_quiet`. Tap: `{"k":"sleep"}` -> `pushLink` -> `orrery-remote://sleep` -> `DeepLinkHost._openSleep`.
- UI: `sleep_tile.dart::SleepTile`, `sleep_providers.dart::sleepProvider`. Không đồng bộ `extras.notify.quiet` của desktop.

