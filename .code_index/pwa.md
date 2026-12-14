# pwa: apps/pwa (@ccm/pwa), web app iPhone / iPad / trình duyệt điện thoại

Đường vào: `apps/pwa/src/main.ts`, `apps/pwa/src/App.vue`, `apps/pwa/src/router.ts` (router tự viết theo history). Build Vite base `/app/`, dist đưa vào relay `/app/*` (`scripts/relay-web.mjs`).

## File chính

| File | Vai trò |
|---|---|
| `apps/pwa/src/remote/noise.ts` | Noise qua wasm `core-remote-wasm` |
| `apps/pwa/src/remote/session.ts` | `RemoteSession`: request / event / keepalive |
| `apps/pwa/src/remote/connection.ts` | `MachineConnection`: backoff, nền / trước, `4401` -> thu hồi |
| `apps/pwa/src/remote/pairing.ts` | pair QR: LAN song song, thử lại 3 lần khi hỏng tạm |
| `apps/pwa/src/remote/wsWatch.ts` | `WorkspaceWatch`: chưa có `ws.snapshot` sau hello thì gửi `ws.get` |
| `apps/pwa/src/remote/hub.ts` | `RemoteHub`: nhiều máy, nhiều kết nối |
| `apps/pwa/src/storage/keyStore.ts` | khoá AES-GCM (hook WebAuthn) |
| `apps/pwa/src/storage/repos.ts` | `MachineRepo`, cache snapshot IndexedDB |
| `apps/pwa/src/lib/monitorModel.ts` | parse snapshot, lọc, nhóm |
| `apps/pwa/src/lib/workspaceModel.ts`, `viewerModel.ts` | state Workspace / viewer pane |
| `apps/pwa/src/lib/chatModel.ts`, `chatFeed.ts` | chat view (Claude / Codex) |
| `apps/pwa/src/terminal/ptyStreams.ts` | luồng byte terminal, `fitLayout.ts` (claim kích thước) |
| `apps/pwa/src/push/webPush.ts` | Web Push (RFC 8291) |
| `apps/pwa/src/views/StatusView.vue` | `/app/status` kiểm tra kết nối (mạng, relay `/health`, `version.json`, từng máy, hạn token), nút Sao chép chẩn đoán |
| `apps/pwa/src/lib/statusModel.ts`, `statusProbe.ts` | hàm thuần: phân loại mã đóng, dòng kiểm, `buildDiagnostics` (bỏ token, rút gọn machineId); probe socket chỉ cho máy chưa `ready` |
| `apps/pwa/src/remote/relayToken.ts` | `tokenLife`, `renewDue`; `connection.ts` gọi `relay.renew` khi token < 3 ngày hoặc hết hạn (1 lần / 10 phút) |
| `apps/pwa/src/lib/statusProbe.ts` | probe máy qua `sharedProbeMemo` (1 lần / máy / `PROBE_GAP_MS` 60 s, tránh strike trên desktop cũ), `signal` huỷ khi rời trang, version / health có timeout; `statusModel.redact` che token, IPv4 (giữ 2 octet đầu), IPv6 |
| `apps/pwa/src/views/` | `HomeView`, `PairView`, `MonitorView`, `WorkspaceView`, `ChatView`, `TerminalView`, `SettingsView`... |
| `apps/pwa/vite/serviceWorker.ts` | sinh `sw.js` (precache theo hash, skip-waiting chỉ khi có message) |

## Chạy / test

- wasm: `npm run wasm -w @ccm/pwa` (sinh vào thư mục gen trong src, gitignored). E2E: `npm run e2e -w @ccm/pwa` (`apps/pwa/e2e/run.mjs`, peer giả bằng Rust). Gate điện thoại: `node scripts/qa-remote.mjs` (script `qa-remote` trong `scripts/jin-scripts.json`).

## Bất biến

- Khoá thiết bị niêm phong ở IndexedDB; quên máy thì xoá + tombstone chặn lưu muộn.
- Không tràn ngang ở 375 / 390 / 430 px; chat là mặc định; ưu tiên mượt, phản hồi nhanh.
- Mọi dữ liệu qua kênh Noise end-to-end; relay chỉ chuyển byte đã mã hoá.

- Home: chip Offline (không máy nào ready) và dòng báo token sắp hết (máy chưa ready) mở `/status`. i18n namespace `conn` (`status` đã là nhãn rail).
- Probe /p/<id> bằng token đã lưu mở rồi đóng không bắt tay; chỉ máy đã ghép, không đoán id.

## Liên kết

- Gateway: `shell-remote.md`; relay: `relay.md`; docs `docs/orrery-remote.md`, `docs/remote-integration.md`. Plan: `.planning/PLAN-v98-ios-pwa.md`. Bản chi tiết cũ: `.code_index/archive/web-pwa-full.md`.

- F14 role: `lib/role.ts` (`roleOf(hello)`, thiếu = `full`), hub `roleOf` / `canChat` / `canFull`; `viewOnlyFrom` coi `role:"view"` là chỉ xem; event `device.role` cập nhật `hello` (`machineData.ts`); lỗi `detail:"role"` không bật chỉ xem. Chip `components/RoleChip.vue` (Workspace, Terminal). Gõ terminal, Viewer sửa / git / run, tạo / quản lý pane cần `canFull`.
- F17 deep link `/m/<m>/p/<p>` (`TerminalView.vue`): `deepLinkView` (`lib/deepLink.ts`) unpaired / waiting / gone / ready; chỉ summary mới từ phiên đang nối mới tính, max `DEEP_LINK_WAIT_MS` 20 s, khung chờ `.wait` trong stage; chưa ghép có nút Ghép.
- F16 nhật ký truy cập: `components/SettingsAccess.vue` (Cài đặt, mục Nhật ký truy cập) gọi `access.mine` theo từng máy đang `ready`, `lib/accessLog.ts::accessRows` lọc dòng hợp lệ, max 20; IP đã che từ desktop. i18n namespace `access`.
- F18 khách chỉ-đọc `/app/g#<code>`: `lib/guestLink.ts` (đọc fragment, mã đóng → lý do), `lib/guestModel.ts`, `remote/guestSession.ts` (đọc `#` 1 lần rồi `replaceState`, khoá chỉ trong RAM, không nối lại), `views/GuestView.vue`, `components/GuestChat.vue`; `main.ts` bỏ `boot()` trên `/g`, `App.vue` vẽ GuestView trước LockView.
