# shell-remote: gateway Orrery Remote (điện thoại / PWA)

Đường vào: `apps/shell/src/remote/mod.rs`. Giao thức Noise: `apps/core/crates/core-remote-proto/src/lib.rs` (wasm cho PWA: `core-remote-wasm`).

## File chính

| File | Vai trò |
|---|---|
| `apps/shell/src/remote/host.rs` | cầu nối tới desktop (confirm trên điện thoại `ask_device`) |
| `apps/shell/src/remote/session.rs` | phiên Noise, request / event / keepalive |
| `apps/shell/src/remote/viewer.rs`, `viewer_map.rs`, `viewer_events.rs` | điện thoại làm viewer của pane (`Own` / `View`) |
| `apps/shell/src/remote/lan.rs`, `mdns.rs` | LAN cổng 4320 + mDNS |
| `apps/shell/src/remote/relay.rs`, `relay_setup.rs`, `cf_api.rs` | relay Cloudflare tự dựng (`apps/relay`) |
| `apps/shell/src/remote/pair.rs`, `keys.rs`, `link.rs` | pair QR, khoá, link mở pane |
| `apps/shell/src/remote/guard.rs`, `guard_ip.rs`, `alerts.rs` | chặn IP (`block` / `block_now` bỏ kiểm `live`), cảnh báo bảo mật; `Guard.access` giữ nhật ký |
| `apps/shell/src/remote/access_log.rs` | F16 nhật ký truy cập: vòng 500 dòng lưu `access.json`, gộp trùng 600 s, dòng không `dev` max 300, `mask_ip`, lệnh phone `access.mine`; test `access_log_tests.rs` |
| `apps/shell/src/remote/guard_hooks.rs`, `guard_ops.rs` | ghi dòng (`record`, `log_row`, `session_opened` trả `Seen` cho `session_closed` ghi `closed`); IPC `ccm:remote-guard` op `not-me` = `Ctx::revoke` + `block_now` |
| `apps/shell/src/remote/push.rs`, `push_content.rs`, `push_seal.rs`, `push_setup.rs` | push FCM (nội dung niêm phong cho từng máy) |
| `apps/shell/src/remote/webpush.rs`, `push_web.rs` | Web Push RFC 8291 + VAPID |
| `apps/shell/src/remote/chat.rs`, `chat_src.rs` | chat điện thoại: đọc transcript Claude / Codex |
| `apps/shell/src/remote/pty_bridge.rs`, `phone_pty.rs`, `fit.rs` | terminal bytes + resize claim |
| `apps/shell/src/remote/workspace.rs`, `patch.rs`, `dashboard.rs` | state workspace / dashboard gửi điện thoại |
| `apps/shell/src/remote/install.rs`, `install_ops.rs` | cài app điện thoại (APK); `pick_with`: Custom > Bundled > Release > Dev |
| `apps/shell/src/remote/install_release.rs` | APK ký sẵn từ GitHub Release `remote-apk-v<ver>`, cache `<remote dir>/apk/`, tải nền (`ensure`, `busy`), fallback tag mới nhất (`latest_tag`) |
| `apps/shell/src/remote/scope.rs`, `limits.rs`, `confirm.rs` | quyền theo nguồn, giới hạn, xác nhận |

## Bất biến

- Điều khiển từ xa tắt mặc định; env, secret, app key, PTY token không bao giờ rời máy.
- Hành động nguy hiểm xác nhận trên điện thoại (`remote/confirm.rs`); prompt từ điện thoại submit ngay (ngoại lệ docs §11au).
- Push mang nội dung đã mask secret, bỏ ký tự điều khiển / bidi, cắt 120 ký tự; cảnh báo bảo mật không bao giờ mang IP hay tên.
- Phone chỉ nhận FCM có nội dung khi đã chứng minh giải mã được trong 48 giờ gần nhất.
- Ghép không hộp duyệt (14/12/2026, giảm guard): quét QR hợp lệ là ghép, `PAIR_TTL` 600 s, relay `ttl` max 300 nên `relay.rs` gửi lại `pair.open` mỗi ping; lỗi ghép (`guard_hooks.rs` `PAIR_WHYS`) và IP LAN nhà (`is_home_lan`) không bị strike / chặn tự động.
- Danh sách pane: Board trống lúc hello → `phone_ws.rs` `refresh_summary` hỏi page `remote.summary.get`; `ws.get` luôn hỏi page, lỗi thì dùng cache; chỉ publish giá trị có `tabs` (`is_summary`).

- `renew.rs`: lệnh `relay.renew` (cấp token relay mới trong kênh Noise; `no_relay` khi chưa đăng ký, `denied` khi thiết bị đã gỡ, `rate` khi token cấp trong `RENEW_GAP` 60 s); `Ctx::relay_token` không cấp cho device không còn trong danh sách; test `renew_tests.rs`. Hello vẫn tự gửi `relay.token` khi < 7 ngày.
- `session.rs::serve`: phone đóng socket trước msg1 (`rx` trả `None`) thì thoát im lặng, không `refuse` / strike; chỉ hết `deadline` mới strike `timeout` (test `relay_tests::a_phone_that_leaves_before_its_first_frame_is_not_struck`).

## Liên kết

- Docs: `docs/orrery-remote.md`, `docs/remote-integration.md`. Web: `web-remote.md`. Khách: `pwa.md`, `mobile.md`, `relay.md`. Plan: `.planning/PLAN-v97-mobile.md`, `PLAN-v98-ios-pwa.md`.

- Chống throttle WebView2 (`awake.rs` `AWAKE_ARGS`): luôn gắn cho mọi webview (main + guest cùng args, WebView2 bắt buộc). Thiếu cờ thì cửa sổ ẩn xuống tray làm web UI chậm, `host.ask` (`ASK_WAIT` 4s) trả `Offline`.

- F14 quyền theo thiết bị: `role.rs` (`Role` view / chat / full, bảng duy nhất `NEEDS` lệnh → `Read` / `Chat` / `Full`, `PTY_INPUT` cho frame PTY), `role_gate.rs` (`Phone::allowed` trước dispatch trong `dashboard.rs::command`, `confirm_answer`, `pty_input`; `Ctx::record_denied` ghi nhật ký `denied/role` max 1 / phiên / 30 s; `send_role` khi `Control::Role`). `devices.json` `role` mặc định `full`, chỉ ghi khi khác; kênh `ccm:remote-device-role` (`revoke.rs::set_device_role`). Lệnh mới phải thêm vào `NEEDS`, thiếu thì bị từ chối và `role_tests.rs` fail.
- F14 review: `Ctx::nudge` (ctx.rs) gửi control (vd `Control::Role`) chỉ khi hàng control của phiên còn > 1 chỗ, để `Revoked` / `Off` luôn có chỗ; `role::runs_shell` (role.rs) = text bắt đầu bằng `!` (bỏ khoảng trắng, ký tự điều khiển, BOM), `role_gate.rs::shell_text_denied` chặn với role không `full`.
- F16 nhật ký truy cập: `record_denied` không còn giới hạn theo phiên (đã bỏ `denied_at`), gộp theo thiết bị trong `access_log.rs`. IP chỉ lưu trên máy, phone nhận IP che; không in IP ra log. Lệnh mới `access.mine` (Need::Read) trong `NEEDS`.
- G21 máy test (ngoại lệ 14): `qa_dev.rs` (nạp qua `viewer_map.rs` `#[path]`, kênh giả `ccm:remote-qa-*` xử lý trong `viewer.rs::viewer_call`; `list` / `act` / `shot`, `Phone::note_qa` ghi access log `qa_*` từ `viewer_after`), `qa_rules.rs` (thuần: args, `devices_of`, `apps_of` theo session Run mới nhất, `install_needs` confirm gateway, `slim` bỏ detail adb), `qa_shot.rs` (PNG sang JPEG max 300 KiB). Cap `qadev`. Test `qa_dev_tests.rs`. Docs §4.8.
- F18 link xem (ngoại lệ 11): `guest_link.rs`, `guest_filter.rs`, `guest.rs`, `guest_ops.rs`; chi tiết + invariant ở docs `remote-integration.md` §5.4.
  - Invariant: `serve` sau `admit_guest` kiểm lại `Book::holds` (thu hồi giữa bắt tay và `hello`) rồi `drop_live` + 4401; `safe_line` mask trước, `scrub_paths` sau, `cut` cuối; `guest_create` chỉ nhận pane `shareable`; `revoke_all` xoá cả `Book`.
- G16 gửi APK (ngoại lệ 13): `offer_apk.rs` `offer_file` (host `remote.offerFile` từ core-desk `release_build/send.rs` to `phone`) cạnh `offer_apk` session; push `apk` thêm `ticket` / `version` / `notes`. `apk_relay.rs` `Book` vé 1 thiết bị 600 s, lệnh `apk.chunk` khúc 256 KiB qua phiên Noise. Docs §4.9.
- G12 `machine_state.rs` (viewer `machine.state`: project từ pane cwd, git, handoff, pipeline, không path) + `ws.handoff` (Full, page prefill không Enter). Docs §4.10.
- G10 / G19 push `clash` / `crash`: `push_alert.rs` (`parse_clash`, `parse_crash` bỏ tên giống serial, `alert_text`, `AlertGate` 60 s / kind + 10 phút / file, `Ctx::push_alert`), kênh `ccm:remote-push-clash`, host `remote.crash` (`hosts.rs`), FCM channel `alerts`; test `push_alert_tests.rs`. Docs §7.8.
- G8 `pipeline_state.rs` (nạp qua `viewer_map.rs` `#[path]`, lệnh `pipeline.get` Read, thuần: `roots_of` gộp pane worktree về root, `parse_pipeline`, `report_status`, `wp_name`; `reply` hỏi `ccm:log-refs` + `ccm:wt-compare`, text qua `guest_filter::safe_line`) + `ws.merge` (Full, `WS_COMMANDS`, `host-core` `WsMerge`; renderer `useRemotePhone.merge` điền sẵn, không Enter). Test `pipeline_state_tests.rs`. Docs §4.11.
