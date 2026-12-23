# E2E map + parity ids (WP-09.11)

## Đường vào

`node scripts/e2e-coverage.mjs [--strict] [--treo]`, `node scripts/parity-ids-check.mjs [--verbose]`.

## File chính

| File | Việc |
|---|---|
| `docs/qa/native/e2e-map.md` | mục 1: 130 dòng (mỗi kịch bản E2E cũ 1 dòng: nhóm, quyết định, kịch bản mới, cổng; bộ `.cjs` Tauri đã bỏ); mục 2: kịch bản gộp phủ nhiều tên `E:`; mục 3: kịch bản khung |
| `scripts/e2e-coverage.mjs` | đọc mục 1 của e2e-map; lấy tên `E:<tên>` từ SPEC-08a, 08b, 09, so với `meta.id` trong `apps/e2e-native/scenarios`; gọi `parity-ids-check` |
| `scripts/parity-ids-check.mjs` | id đầu hàng SPEC-08a / 08b: trùng, prefix chung 2 file, QA prefix, dòng không "Bỏ" thiếu mã `G:E:S:U:`, mỗi `D<n>` SPEC-01 mục 13 có dòng SVC |
| `scripts/parity-ids-check.allow` | ngoại lệ có lý do: `<rule> <id> <lý do>` |
| `apps/e2e-native/scenarios/{shell,settings,agent}` | kịch bản khung + `settings-pages`, `settings-search`, `agent-palette` |
| `apps/e2e-native/fixtures/telegram.mjs` | Bot API giả trên 127.0.0.1 cổng ngẫu nhiên: `getMe`, `getUpdates` (long poll), `sendMessage`, `answerCallbackQuery`; tài khoản pair `PAIRED`, lạ `STRANGER`; env `CCM_TELEGRAM_URL_OVERRIDE` |
| `apps/e2e-native/fixtures/phone.mjs` | client điện thoại giả: `createPhone` (transport tuỳ chọn), `connectPhone` (WS loopback), `memoryPair` cho test; lệnh `{id, t}` / `{re, ok}`, `ws.snapshot` / `ws.patch` |
| `apps/e2e-native/fixtures/{mcp-matrix,bridge}.mjs` | ma trận 25 tool (12 workspace + 13 Desk, đọc `tools.json`), `softSkip`, `needPanes`, `firstToastId` |
| `apps/e2e-native/scenarios/{mcp,remote,telegram,toast}` | `mcp-tools-matrix`, `remote-host-real`, `telegram-{paired-submit,unpaired-ignored,send-button}`, `toast-reply{,-closed,-nolog}` |
| `scripts/qa-remote.mjs` | gate điện thoại: `rust` (host-core + core-remote-proto, 0 test = FAIL, ratchet `qa-remote.min.json`), `host` (cần `--exe`), `--selftest`, `--real-phone`, `--update-min` |

## Bất biến

- `e2e-coverage.mjs` đọc cột `applies_embed` của `docs/qa/native/e2e-baseline-4.1-{mac,win}.csv`: giá trị lạ là lỗi, script lệch là cảnh báo; thiếu CSV thì ghi treo.
- `qa-fast` chạy `e2e-coverage` khi diff chạm `scenarios/`, `e2e-map.md`; chạy `qa-remote --selftest` khi chạm `scripts/qa-remote.*`.
- Fixture chỉ bind loopback; `connectWsTransport` từ chối host khác 127.0.0.1 / localhost.
- Lệnh bridge `mcp`, `seed telegram|phone`, `seed workspace {waiting, menu}` chưa có trong SPEC-09 4.2: kịch bản skip khi `unsupported`. Mac: xem `mac-e2e.md` (pane agent giả, `toast-reply`).

- Tên `E:` chưa có file là treo, không phải lỗi; `--strict` mới fail (dùng ở cổng của nhóm).
- Kịch bản ngoài nhóm `smoke sample shots shell` mà không trùng tên `E:` nào và không có trong mục 2 của map là lỗi `scenario-no-parity`.
- Dòng "Giữ" / "Mới" phải có kịch bản mới ở map, thiếu là lỗi.
- Win `kit::list_row` chưa gắn test id: `settings-pages`, `settings-search` chỉ chạy mac.
- Bridge chưa có `app op:"open-link"` và `app op:"second-instance"`: `shell-deep-link`, `shell-single-instance` skip khi `unsupported` / `bad_args`.

## Lệnh bridge dùng chung (E2E-OPS)

`e2e-proto/src/ext.rs`: `app_ext` (đọc frame thô: `app open-link {url}` chỉ scheme `agent-monitor://` / `orrery://`, `app second-instance {args}` max 32 x 1024 ký tự; không đổi `Cmd::App` để adapter win không vỡ), `seed_telegram` (api bắt buộc `http://` loopback, không `user@`), `seed_phone` (role view / chat / full), `seed_workspace` (panes 1..16, menu `[A-Za-z0-9._-]`), `check_phone_link` (relayUrl loopback). `Cmd::Mcp {tool, args}` là lệnh thứ 28 (`mcp`), `sends_input` khi `send_to_session` hoặc `open_session submit:true`, `masks_result`. `PROTO_VERSION` giữ 1 (chỉ thêm, client Swift / JS gửi cứng 1).
`e2e-host/src/ops.rs`: trait `Ops` (6 hàm, mặc định `unsupported`), `Adapter::ops()` mặc định `NoOps`; `dispatch.rs` chặn `app` ext + `mcp` + `seed telegram|phone|workspace` trước `Adapter::handle`, phone result phải có relayUrl loopback + token. Adapter muốn hỗ trợ: override `ops()`; gate agent pane cho `mcp` qua `targets_agent_pane`. Test: `e2e-proto/tests/protocol.rs`, `e2e-host/tests/ops.rs`. Stub Node: `app open-link|second-instance` trả đúng, `mcp` và seed mới `unsupported`.

## Liên kết

`.planning/native-ui/SPEC-09-testing-qa.md` mục 4.8, 7.4, 8.4; `lint-test-ids.md`; `.planning/native-ui/wp/WP-09.11-report.md`.
- `meta.serial`: kịch bản cần giữ focus bàn phím, `runAll` chạy một mình sau nhóm `--jobs`.
