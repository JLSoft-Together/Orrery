# MAC-C2: báo cáo

Năm kịch bản hết bỏ qua trên mac: `toast-reply`, `toast-reply-closed`, `toast-reply-nolog`, `telegram-paired-submit`, `telegram-send-button`. `mcp-open-pane` phủ thêm `submit: true` và dedupe. `remote-host-real` chưa làm.

## Đã đổi

| File:dòng | Nội dung |
|---|---|
| `apps/e2e-native/fixtures/fake-agent.mjs` (mới) | agent giả: ghi file session trong `CLAUDE_CONFIG_DIR` sandbox, vẽ composer, in lại dòng đã Enter |
| `apps/e2e-native/lib/sandbox.mjs` | `claude` / `codex` giả đầu PATH sandbox, `SHELL=/bin/zsh`, tạo sẵn `claude/sessions` |
| `apps/mac/Sources/AppShell/E2E/E2EAgentSeed.swift` (mới) | mở pane claude theo đường thật của app; từ chối nếu `claude` đầu PATH không phải bản giả; `waiting` thì ẩn app trước |
| `apps/mac/Sources/AppShell/E2E/E2ESeed.swift:23,38,63` | `seed workspace {waiting}`, `seed agent {status}`, `seed telegram-route` |
| `apps/mac/Sources/AppShell/E2E/E2ENotices.swift` (mới) | giữ thông báo đã bắt, lệnh `toast-reply {id, text, op}` |
| `apps/mac/Sources/AppShell/E2E/E2EAttach.swift:22,51,60` | nối capture, `toastReply`; `terminal.text` nhận cả id pane hub |
| `apps/mac/Sources/FeatureNotify/Notifier.swift:155,172,255` | `didReceive` gọi `route(action:info:text:)`; `onReply` / `onNoticeReply` trả kết quả; `capture` chỉ `ORRERY_E2E` |
| `apps/mac/Sources/FeatureNotify/PosterCapture.swift` (mới), `CoreNotices.swift:60,73` | bắt thông báo thay `UNUserNotificationCenter` |
| `apps/mac/Sources/OrreryBridge/FfiChannels.swift:110`, `E2EHooks.swift`, `MacUi.swift` | `refusal` trả lý do từ chối; `notify-log` có `id`, `reply` |
| `apps/mac/Sources/E2EBridge/E2ERouter.swift:67`, `E2ECommon.swift` | lệnh `toast-reply`, hook `seed` async |
| `apps/mac/Sources/AppShell/AppController+Notifier.swift` (mới) | tách `installNotifier` (file cũ 399 dòng) |
| `apps/mac/Package.swift` | `e2eFlag` cho `FeatureNotify`; `AppShellTests` thêm `FeatureNotify` |
| `apps/core/crates/ffi-swift/src/e2e_ops.rs:99,157` | `waiting` chuyển cho Swift; `mcp` nhận `e2ePane`, `e2eCwd` để gọi dưới tên pane agent |
| `apps/core/crates/e2e-proto/src/validate.rs:6`, `schema.json` | fixture `agent`, `telegram-route` |
| `scripts/check-no-bridge.mjs` và test | marker `ORRERY_E2E_AGENT_BIN`; test các cửa mới nằm sau `ORRERY_E2E` |
| `apps/e2e-native/lib/runner.mjs`, `scenarios.mjs`, `e2e.test.mjs` | `meta.serial`: kịch bản chạy một mình sau nhóm song song |
| `scenarios/a11y/keyboard-only.e2e.mjs:1`, `scenarios/settings/settings-search.e2e.mjs:1` | `serial: true` |
| Test mới | `fake-agent.test.mjs`, `E2EAgentSeedTests.swift`, `CommonTests.swift`, test `split_caller` |

## Kịch bản sai, đã sửa (không nới điều kiện)

| Kịch bản | Sai | Sửa |
|---|---|---|
| `telegram-paired-submit` | gửi chat riêng, app chỉ nhận topic đã route; không có agent | agent idle + route + tin trong topic; đòi dòng `you said:` (đã Enter) |
| `telegram-send-button` | nút lồng mảng `[[{text,value}]]`, tool nhận `[{label,value}]`; tin có dòng tên project phía trên | đúng hợp đồng tool; so dòng cuối; đòi `you said: <value>` |
| `a11y-keyboard-only`, `settings-search` | cần giữ focus bàn phím, chạy cùng app khác (`--jobs 2`) thì trượt; chạy lại riêng thì qua | `serial: true`, không đổi điều kiện |
| cả hai Telegram | tự mở Bot API giả sau khi app đã chạy nên app không có `CCM_TELEGRAM_URL_OVERRIDE` | `meta.telegram` |

## `host-core/src/workspace/service/telegram.rs`

Không có thay đổi. Dòng main thấy là dòng ghi log tạm để tìm lý do nút báo "session is closed", đã xoá; `git diff` của `host-core` rỗng. Lý do thật: agent giả đổi `startedAt` mỗi lần ghi nên monitor coi là process mới.

## Số đo

Đo trên nhánh đã rebase (`0e7c134f6`), app QA build lại.

| Lệnh | Kết quả |
|---|---|
| e2e đủ bộ `--jobs 2`, 2 lượt liền | mỗi lượt pass 22, fail 0, flaky 0, skip 5 |
| test Node `e2e-native` (glob) | 60 pass, 0 fail |
| `check-no-bridge.test.mjs` | 7 pass |
| `cargo test` `ffi-swift` (feature `e2e`), `e2e-proto`, `e2e-host`, `layer-rules` | 208 pass, 0 fail |
| `cargo clippy --all-targets -D warnings` 3 crate đổi | sạch |
| `full-test.sh` | 20/20 bundle, 2556 test, 0 fail |
| `native-arch-check` | 0 vi phạm |
| `lint-test-ids` / `e2e-coverage` | 0 lỗi (127 / 10 cảnh báo) |
| `index-check` | 2 lỗi vượt cỡ: `CLAUDE.md`, `.code_index/_meta.md` (không thuộc gói này) |
| `mac-arch-check` | 6 vi phạm ở file gói này không sửa |

Trước khi thêm `serial`, 2 lượt đủ bộ có fail ở `a11y-keyboard-only` (2 lần) và `settings-search` (1 lần).

Kịch bản còn skip:

| Kịch bản | Lý do |
|---|---|
| `remote-host-real` | mac chưa có `seed phone` |
| `shots-sample` | chụp nhưng không so: baseline mac 1x offscreen, ảnh cửa sổ app 2x |
| `sample-disabled-click`, `sample-menu`, `sample-rail-filter` | chỉ chạy với stub |

## CHƯA KIỂM

- Chưa thử bấm thông báo thật của macOS (kịch bản đi qua `route`, không qua `UNUserNotificationCenter`).
- `route` và `capture` không có unit test: `UserNotificationPoster` không dựng được trong `xctest` (`bundleProxyForCurrentProcess is nil`), chỉ phủ bằng e2e `toast-reply*`.
- Chưa chạy gì trên Windows.
- `remote-host-real` còn skip. Thiếu: (1) `seed phone` trên mac (bật remote, mở listener loopback, lấy mã pair, duyệt); (2) điện thoại giả nói Noise: client có sẵn là 773 dòng TS ở `apps/pwa/src/remote/{dialer,handshake,session,wire,noise,pairing}.ts` cộng bản wasm `core-remote-wasm`, fixture `phone.mjs` hiện là JSON trần; (3) `seed workspace {menu}` trên mac. Vượt mức khoảng 300 dòng.

## Thấy khi làm, chưa sửa

- `host-core/src/monitor/inbox_feed.rs:63`: `terminal_of_pid` lấy terminal đầu tiên trùng pid, kể cả bản `stale`. Chỉ xảy ra khi 2 bản ghi cùng pid khác `startedAt`.
- Thư mục `sessions` chưa có lúc core khởi động thì watcher không gắn được, lùi về poll 4s.
- `node --test` không kèm glob trong `apps/e2e-native` treo; `npm test` (có glob) chạy bình thường.

## Báo Windows

- `e2e-proto` thêm fixture `agent`, `telegram-route`; adapter Windows chưa làm nên `telegram-paired-submit` skip (trước đó cũng skip vì `seed telegram` chưa có).
- `telegram-send-button` đổi hợp đồng nút cho đúng tool; `e2ePane` chỉ gửi khi seed trả `agent`.
- `toast-reply*`: Windows chưa có lệnh `toast-reply`, vẫn skip.
- `lib/sandbox.mjs`: phần agent giả chỉ áp cho darwin; `claude/sessions` tạo sẵn cho cả hai.
- Không sửa `apps/win`.

## Commit message đề xuất

```
test(e2e): fake agent panes and notification replies on the mac build

Unskips the three toast reply scenarios and the two Telegram submit
scenarios, and covers submit and resume dedupe in mcp-open-pane. All new
doors stay behind ORRERY_E2E.
```
