# win-remote (W10, GAP G7 SETUP-B)

Trang Settings > Remote của app Windows GPUI (`apps/win`). Dùng lại kênh core có sẵn (`ui-api/src/remote/mod.rs` `CHANNELS`, `host-core/src/remote/api.rs::call_with`), không thêm logic bảo mật ở win.

| Phần | File | Kênh |
|---|---|---|
| Model thuần | `vm/remote_model.rs` (`Role` view < chat < full, `role_change` Raise / Lower / Same, `phones`, `AccessRow` + `not_me_args`, `access_rows` mới nhất trước max `LOG_MAX` 40, `blocks`, `age`), test `vm/remote_model_tests.rs` | |
| Model share / relay / push / APK | `vm/remote_share.rs` (`Relay`, `accounts`, `Push`, `GuestLink::state`, `guest_create` chặn 1-16 pane + TTL 1800-86 400, `TTL_PRESETS`, `share_panes` lọc term claude / codex / shell, `PaneSource` + `CorePanes` đọc `Remote::guest_summary`, `Apk`, `install_links`, `RemoteUi` state UI), test `vm/remote_share_tests.rs` | |
| Gọi + sự kiện | `features/settings/remote_act.rs` (`remote_do` 1 lệnh một lúc, `fail_code`, `on_remote_event`: `ccm:remote-changed` có `devices` -> lưu status, `guardRev` / `guestRev` đổi -> tải lại guard / guest, relay / relayUrl đổi -> tải lại relay-status; payload khác bỏ qua) | |
| Phone + role + thu hồi | `features/settings/remote_phones.rs` (segmented Chỉ xem / Chat / Toàn quyền; hạ quyền gọi ngay, nâng quyền 1 confirm; thu hồi 1 confirm, không grace; Thu hồi tất cả 1 confirm) | `remote-device-role`, `remote-revoke`, `remote-revoke-all` |
| Access log + chặn | `features/settings/remote_log.rs` ("Không phải tôi" 1 confirm -> `not-me` device + ip; Bỏ chặn 1 confirm) | `remote-guard` op get / not-me / unblock |
| Relay + push | `features/settings/remote_relay.rs` (bật: confirm rồi `relay-quick` (wrangler login) hoặc `relay-clipboard` -> 1 account thì `relay-deploy` luôn, nhiều thì chọn; tắt: confirm, `relay-remove {deleteWorker:false}`; Huỷ khi đang cài; push: bật / tắt từng phone, Thử, Include content chỉ hiện (phone tự chọn)) | `remote-relay-*`, `remote-push-status`, `remote-push-device`, `remote-push-test` |
| Share link + APK | `features/settings/remote_share.rs` (chỉ khi relay bật; chọn pane + TTL 30 phút / 1 / 4 / 24 giờ, confirm, URL chỉ giữ trong `RemoteUi.created`, nút Copy; thu hồi 1 confirm; APK: chọn / mặc định / gửi = `install start` ra link LAN 1 lần + QR, Dừng) | `remote-guest`, `remote-install` |

- Trang tải 6 kênh (`data.rs::page_channels("remote")`, `read_args` cho guard / guest / install).
- Core thêm 1 hàm: `host-core/src/remote/guest_ops.rs::Remote::guest_summary` (summary đang publish, chỉ đọc). Nối ở `window/main_win.rs` (`remote_share::install(CorePanes)`).
- Không log: test `remote_flows.rs::remote_sources_never_log` quét file remote_* + `pair_qr.rs`. URL share / link APK / QR không ghi log, không lưu file.
- Chuỗi `remote.*` ở `apps/win/i18n/w10`; key cũ `set.remote.*` ở `i18n/en.json`.
- Test flow (fake channels, không socket): `features/settings/remote_flows.rs`.
- Review bảo mật: `ReplySeq` (`data.rs::fetch` chỉ áp reply mới nhất mỗi kênh; event / Store tăng seq) để reload cũ không làm phone đã thu hồi hiện lại; `RemoteUi.created` (id, url, exp) bị xoá khi link mất / used / hết hạn, khi Thu hồi tất cả và khi rời trang (`set_page`); `RemoteUi.panes` cache, chỉ lấy lại khi `remote-changed` hoặc tải GUEST; `guest_summary` qua `running_ctx`; `Role::parse` giá trị lạ = view (thiếu field vẫn full); via / why / source map sang `remote.via.*` / `remote.why.*`, mã lạ = Khác.

R4 (22/12, phần còn lại G7):
- Model `vm/remote_guard.rs` (test `remote_guard_tests.rs`): `cidr` chuẩn hoá như core (`Cidr::parse`: min /8 IPv4, /16 IPv6, IPv4-mapped về IPv4, mask), `trust_add` / `trust_remove` gửi op `trust-add` / `trust-remove` 1 mục (core sửa trong lock `Guard::edit_trust`, không ghi đè list từ cache; max 32, trùng = lỗi), `block_args` (TTL 1 giờ / 24 giờ / 7 ngày / null), `rename_args` (bỏ ký tự điều khiển, max 40 như `clean_alias`), `parse_check` (lan / relay / push -> `Probe` status + key + ms), `push_files` đọc 2 file JSON max 100 KiB (như `fcm_files::MAX_FILE`).
- UI `features/settings/remote_guard_view.rs` (nhóm "Mạng tin cậy và chặn tay": thêm tin cậy 1 confirm, bỏ không hỏi, chặn tay 1 confirm có TTL; lỗi CIDR hiện tại chỗ; `live` do core trả, hiện banner mã lỗi). `remote_tools.rs` (`RemoteTools` giữ 3 `TextInput` + kết quả check theo phone): đổi tên inline, Kiểm tra (`ccm:remote-check` deviceId, chờ max 3s ở core, push rate 30s), keep awake (`ccm:remote-keep-awake`, lưu status trả về), Cài push (2 hộp chọn file liên tiếp, đọc file ở `background_spawn`, nội dung service account chỉ đi thẳng vào channel, không log, không giữ), Gỡ push 1 confirm, "Tắt và xoá Worker" không confirm ở win vì host-core tự hỏi native (`set_delete_confirm`), `cancelled` im lặng.
- Include content từ desktop: core chưa có (`remote-push-device` chỉ nhận `on`), vẫn chỉ hiện.
- Test flow `remote_tools_flows.rs` (8 test, fake channels, file tạm).
