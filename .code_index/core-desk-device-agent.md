# core-desk-device-agent: chụp, đọc màn, chạm, gõ, clipboard qua agent

Đường vào: `apps/core/crates/core-desk/src/devices/agent/mod.rs::AgentService` (một `AgentPool` cho cả app, nằm trong `DeviceManager.agent`). Crate dưới: `core-adb.md`.

## File chính

| File | Vai trò |
|---|---|
| `apps/core/crates/core-desk/src/devices/agent/mod.rs::AgentService` | chờ deploy có hạn (`Wait::Short` 2 s, `Long` 15 s), nghỉ khi lỗi theo serial và theo `Lane` (`Shot`, `Tree`, `Input`: 30 s, gấp đôi, max 300 s), khoá UiAutomation `automation(id)`, `sync` / `track` theo `transport_id`, `release`, dòng log |
| `apps/core/crates/core-desk/src/devices/agent/capture.rs` | `capture`, `dump`, `nodes`: agent trước, lỗi thì `screencap` / `uiautomator dump` |
| `apps/core/crates/core-desk/src/devices/agent/panel.rs` | tắt / bật panel, nhớ máy đang bị tắt (`screenOff` trong danh sách thiết bị), `restore_panels` lúc thoát app (max 1 s) |
| `apps/core/crates/core-desk/src/devices/agent/input.rs` | gửi input, `shell_text` (escape cho `input text`), màn hình, clipboard |
| `apps/core/crates/core-desk/src/devices/agent/ops.rs` | `act`, `screen`, `clip_read`, `clip_write`, `tree`, `batch`, `agent_op`; cổng `input-off` |
| `apps/core/crates/core-desk/src/devices/agent/parse.rs`, `selector.rs`, `tree.rs` | kiểm tham số, chọn node, cây gọn cho MCP + che password |
| `apps/core/crates/core-desk/src/devices/ipc_agent.rs` | channel `ccm:dev-input`, `dev-tap-node`, `dev-screen`, `dev-clipboard-get`, `dev-clipboard-set`, `dev-agent-input` (công tắc); nội bộ `desk:dev-agent` |
| `apps/core/crates/core-desk/src/mcp/t_device.rs`, `parse_device.rs` | 6 tool MCP, rate limit, chữ báo lỗi, lọc kết quả |
| `apps/core/crates/core-desk/src/mcp_desk/device.rs` | chọn máy như `device_screenshot` (`shot.rs::pick_device`), gắn `serial` + `from` |

## Bất biến

- Chỉ deploy khi có lệnh cần. `DeskEnv::default()` có `adb_server: None` nên agent tắt: test không chạm adb server 5037; chỉ `DeskEnv::from_env()` mở server thật.
- Deploy chạy ở thread riêng, một lần mỗi serial; hết hạn chờ thì lệnh đi đường cũ, deploy vẫn chạy tiếp. Cắm lại (đổi `transport_id`) xoá thời gian nghỉ.
- Hai app Orrery khác dex: lần kết nối đầu thay agent, các lần sau nhận agent của app kia (`deploy.rs::plan`, `accept_other`).
- Ảnh: agent trả RGBA cỡ gốc, `agent/shot_png.rs::encode` nén PNG RGB mức `Fast` trên máy tính. Số đo: RGBA khoảng 435 ms qua USB (vivo 1260x2800), nén 31-73 ms (ảnh tổng hợp, cờ release), so với `screencap -p` khoảng 1,7 s. Sai kích thước, thiếu byte, hoặc RGBA quá 32 MiB (`fits_in_a_frame`) thì dùng `screencap`. File PNG to hơn khoảng 2 lần mức nén thường. Mỗi ảnh có 1 dòng log thời gian, trừ frame lúc quay màn hình (`capture`).
- Ảnh qua agent có hạn 2,5 s kể cả chờ deploy (`Timing.shot`); quá 1,2 s (`shot_slow`) hoặc timeout thì các lần sau dùng `screencap` trong thời gian nghỉ. Máy nối WiFi luôn dùng `screencap`. `ccm:dev-screencap` nhận `limit_ms` để `device_screenshot` không vượt hạn 7 s.
- Đọc cây, `settle`, `uiautomator dump` và ảnh qua agent cùng giữ khoá `automation(id)`; ảnh không chờ khoá mà đi `screencap`. `release` không được agent xác nhận thì trả `timeout`, không chạy dump chồng.
- `release` trước mọi `uiautomator dump`, `perf`, `ui_tester`, kịch bản QA lab.
- Input đã gửi không gửi lại: mất kết nối sau khi gửi là `not-confirmed`. Chỉ `may_fallback()` mới sang `adb shell input`. Chữ ngoài ASCII không có agent: `text-needs-agent`. Màn hình và clipboard không có đường dự phòng.
- Cổng `agentInput` lưu ở `adb-devices.json` (mặc định bật, ghi từ lần đầu đổi), đọc lại file trước mỗi lần kiểm và mỗi lần ghi (`history.rs::refresh`; file hỏng giữ giá trị đã biết, mở app gặp file hỏng thì coi là tắt), kiểm trong `agent_op` cho lệnh ghi từ pane và clipboard get; thao tác của chủ nhân qua `ccm:dev-*` không bị chặn. Đọc cây, chụp và bật lại màn hình vẫn chạy khi tắt. Bật màn hình bỏ qua thời gian nghỉ.
- Tool thiết bị không tự chuyển máy: run live mới nhất của project có máy không ready thì `not-connected` (`pick_device(.., strict)`); `device_screenshot` giữ cách chọn cũ.
- Log một dòng mỗi lệnh ghi: pane, serial, loại, đường đi hoặc mã lỗi. Không ghi chữ, toạ độ, node.
- Phone và khách share không gọi được: test `role_tests.rs::device_control_channels_are_out_of_reach_for_phones_and_share_guests` đọc `ipc_agent::CHANNELS`; thêm channel phải thêm vào mảng này.
- Batch max 20 bước, hạn 20 s kiểm trước mỗi bước; MCP chờ `device_*` 90 s (`registry.rs::desk_reply_ms`).

## Test

`apps/core/crates/core-desk/src/devices/agent/tests.rs`, `tests_ops.rs`, `tests_guard.rs` (chỉ unix; `tests_support.rs::Rig` = `FakeAdb` + script `adb` giả), `mcp/tests_device.rs`, `mcp_desk/tests.rs`.

Máy thật (main chạy tay, máy đã mở khoá): `ORRERY_TEST_SERIAL=... cargo test -p core-desk --test device_real -- --ignored --nocapture`.

Công tắc: win `apps/win/src/features/settings/page_remote.rs`, mac `apps/mac/Sources/FeatureSettings/SettingsPagesConnect.swift`. Nút Bật màn hình: win `apps/win/src/features/devices/render.rs`, mac `apps/mac/Sources/FeatureRun/DeviceRowView.swift`.
