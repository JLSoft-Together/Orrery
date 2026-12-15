# SPEC-11: ghép desktop với desktop (O11)

Bản 1, 15/12/2026. Phase: P10 (cổng G10, cùng nhóm Remote với WP-08.P10.9 / P10.10). Nguồn: `.planning/PLAN-orca-ui.md` dòng O11; `DECISIONS.md` mục 2026-12-15; ý tưởng "Remote Server" của Orca (MIT, `.planning/research/orca/orca-research.md`), không lấy code. Ngoại lệ core principle số 16 (`docs/core-principle.md`) đã được chủ nhân duyệt, là điều kiện để code.

## 0. Tóm tắt

Một desktop Orrery (máy A) ghép với desktop Orrery khác (máy B) bằng đúng giao thức remote điện thoại đang dùng: Noise E2E, LAN port 4320 hoặc relay `apps/relay` (tự dựng, không tài khoản), role `view` / `chat` / `full` đặt trên máy được điều khiển cho từng máy ghép. Máy B hiện trong cây sidebar của A ở cấp `machine` (WP-08.P4.17), mở pane xem, gõ, git, file theo role.

Giữ nguyên các quyết định cũ: giữ theme, session mặc định là terminal, role giữ nguyên bảng của điện thoại, relay không cần tài khoản, secret không rời máy.

## 1. Phạm vi và không làm

| Làm | Không làm |
|---|---|
| Ghép bằng QR hoặc mã 10 phút, LAN hoặc relay | Đăng nhập tài khoản, relay cloud của bên thứ ba |
| Cây máy > project > worktree > session cho máy ghép, stale khi mất kết nối | Đồng bộ file project giữa 2 máy |
| Xem pane (terminal bytes, chat đã mask), gõ, mở / đóng pane, git, sửa file theo role | Chạy lệnh chéo máy không qua bảng role |
| Inbox "Cần bạn" gom yêu cầu từ máy ghép (WP-08.P4.23) | Máy A tự trả lời menu của máy B |
| Log truy cập ở cả 2 phía | Chia sẻ env, secret, app key, PTY token, clipboard tự động |

## 2. Giao thức và danh tính

- Dùng lại `core-remote-proto` (Noise, khung `ws.*`, `chat.patch`, `ws.menu`) và host điện thoại ở `apps/shell/src/remote` (đang ở SPEC-01 WP-01.7). Máy A đóng vai client như điện thoại, không viết giao thức mới.
- Khoá tĩnh X25519 của mỗi máy giữ trong keyring (mục `Orrery`, cùng nơi vault); danh sách máy ghép lưu `peers.json` trong data dir `ccm`, có version key, không lưu secret thô.
- Ghép: máy B hiện QR / mã (sống 10 phút, quét đúng là ghép ngay, như điện thoại từ 2026-12-14); máy A quét hoặc nhập mã. Lần ghép thất bại không khoá IP LAN nhà.
- Mất kết nối: giữ trạng thái cuối, đánh dấu stale; thử lại với backoff; không polling dày.
- Role: do máy được điều khiển (B) đặt cho từng máy ghép, thiếu = `full` như điện thoại hiện nay; kiểm bằng bảng lệnh duy nhất `role.rs`, lệnh lạ bị từ chối và ghi access log.

## 3. Bảng role cho máy ghép

| Hành động trên máy B | `view` | `chat` | `full` |
|---|---|---|---|
| Thấy cây, trạng thái, chat đã mask | có | có | có |
| Xem terminal bytes | có | có | có |
| Gửi prompt, trả lời menu của pane agent | không | có (không `!` shell) | có |
| Mở / đóng pane, gõ vào shell, `!` | không | không | có |
| Git (stage, commit, push), sửa file, chạy lệnh | không | không | có |
| Lệnh khớp danh sách nguy hiểm của B (xoá, force push, wipe) | không | không | cần xác nhận trên B hoặc xác thực thiết bị của A |

Prompt gửi từ máy A được submit ngay trên máy B như điện thoại (ngoại lệ 7). Chỉ lệnh trong bảng này đi qua; clipboard chỉ khi chủ nhân bấm, max 64 KB, chặn khi giống secret, như điện thoại.

## 4. Bảo mật

- Env, secret, app key, PTY token, vault không bao giờ rời máy B; payload qua `secret_mask` trước khi gửi, cắt max theo giới hạn điện thoại.
- Mặc định tắt: máy B chỉ nhận máy ghép sau khi chủ nhân bật remote và tạo mã.
- Thu hồi 1 máy ghép đóng phiên ngay, ghi log cả 2 phía; đổi role có hiệu lực cho phiên đang mở.
- Cảnh báo security không chứa IP hay tên máy trong push / toast.
- Máy A không lưu nội dung terminal của B ra đĩa ngoài cache có TTL; log không chứa text người dùng gõ.

## 5. UI

- Cây: cấp `machine` có tên máy, status dot (online / stale / offline), role chip; fold như các cấp khác. Hàng project / worktree / session của máy B dùng chung component với máy local (WP-08.P4.18, P4.19).
- Dialog ghép: quét QR, nhập mã, chọn role gợi ý, hiện fingerprint 2 phía để chủ nhân so.
- Settings, Remote: danh sách máy đang điều khiển máy này, role từng máy, Revoke, access log (mở rộng WP-08.P10.10).
- Status bar (WP-08.P4.20) có ô "số máy".
- Chuỗi UI qua i18n `en`, `vi`; màu qua token theme.

## 6. Gói việc WP-11.x

Quy ước cột và "xong khi": như SPEC-09 mục 10 (R3 Z2, Z4). Cột `máy`: `win`, `mac`, `any`. Mọi code không có comment (quy tắc dự án). Agent tự build debug và chạy test nhóm của WP trong giới hạn 90% CPU / RAM (C31); WP chạm giao thức remote phải để review bảo mật (opus) trước nghiệm thu.

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| WP-11.1 | P10 | any | Client desktop của giao thức remote + kho máy ghép | `apps/core/crates/host-core/src/peer/{client,store,identity}.rs` (mới), dùng `core-remote-proto`, `peers.json` | 1. Tách phần client Noise dùng được cho desktop khỏi host điện thoại, không đổi giao thức. 2. Khoá tĩnh máy lưu keyring, `peers.json` có version key + tombstone khi thu hồi. 3. Kết nối LAN hoặc relay, backoff, đánh dấu stale khi mất. 4. Không thêm kênh polling | Unit `peer_handshake_lan`, `peer_handshake_relay_fake`, `peers_store_versioned`, `stale_on_disconnect`; fuzz khung sai bị từ chối | **Agent tự kiểm:** `cargo test --locked -j 4 -p host-core peer` xanh trên cả 2 nền tảng; `cargo clippy -p host-core` sạch<br>**Cổng kiểm:** tính vào G10 qua WP-11.7 | WP-01.7, WP-02.17d | L |
| WP-11.2 | P10 | any | Ghép: mã / QR phía máy được điều khiển, role theo máy ghép, thu hồi | `apps/shell/src/remote/{pair_desktop,role}.rs` hoặc crate host tương đương, `core-vm/src/remote/peers.rs`, `ui-api/src/remote.rs` | 1. Tạo mã 10 phút, quét đúng là ghép ngay, thất bại không khoá IP LAN nhà. 2. Role đặt cho từng máy ghép (thiếu = `full`), lưu cạnh `peers.json`. 3. Thu hồi đóng phiên ngay. 4. Fingerprint 2 phía lấy từ khoá tĩnh để so tay. 5. Mặc định tắt, tạo mã mới bật remote | Unit `pair_code_expires_10min`, `pair_fail_no_lan_block`, `role_default_full`, `revoke_closes_session`; contract test `ui-api::remote` | **Agent tự kiểm:** `cargo test --locked -j 4 -p core-vm -p ui-api remote` xanh trên cả 2 nền tảng<br>**Cổng kiểm:** tính vào G10 qua WP-11.7 | WP-11.1, WP-08.P10.9, WP-08.P10.10 | M |
| WP-11.3 | P10 | any | Model `machines` trong `core-vm`: nút máy trong cây, snapshot đồng bộ, stale | `core-vm/src/derive/machines.rs` (mới), nối `derive/rail_tree.rs`, `core-vm/tests/golden/machines*.json` | 1. Nhận `ws.snapshot` + `chat.patch` từ client, chuẩn hoá thành nút `machine > project > worktree > session` (cùng schema máy local). 2. Trạng thái online / stale / offline + tuổi. 3. Yêu cầu chờ trả lời của máy ghép vào Inbox (WP-08.P4.23). 4. Số máy cho status bar (WP-08.P4.20). 5. Chuỗi lạ hoặc status lạ ánh xạ `unknown` | Golden `machinesTree`, `machinesStale`, `machinesInbox`; unit `unknown_status_maps_unknown`, `stale_keeps_last_state` | **Agent tự kiểm:** `cargo test --locked -j 4 -p core-vm machines` xanh trên cả 2 nền tảng<br>**Cổng kiểm:** tính vào G10 qua WP-11.7 | WP-11.1, WP-08.P4.17, WP-08.P4.23 | M |
| WP-11.4 | P10 | any | Hành động chéo máy theo role: mở / đóng pane, gõ, git, file | `host-core/src/peer/actions.rs` (mới), `apps/shell/src/remote/role.rs` (thêm bảng cho máy ghép), `core-vm/src/remote/actions.rs` | 1. Mỗi hành động ánh xạ 1 lệnh trong bảng role mục 3; ngoài bảng thì từ chối + access log. 2. Prompt đi pane-input của máy B (submit ngay như ngoại lệ 7). 3. Lệnh nguy hiểm cần xác nhận trên B hoặc xác thực thiết bị của A. 4. `secret_mask` hai chiều, chặn clipboard giống secret, max 64 KB. 5. Máy A không bao giờ trả lời menu thay chủ nhân; menu chỉ đi khi chủ nhân bấm | Unit `view_cannot_type`, `chat_cannot_bang_shell`, `full_dangerous_needs_confirm`, `unknown_command_refused_logged`, `secret_never_in_payload`; test chéo role x lệnh (bảng 3 x N) | **Agent tự kiểm:** `cargo test --locked -j 4 -p host-core -p core-vm actions` xanh trên cả 2 nền tảng; bảng role x lệnh khớp mục 3<br>**Cổng kiểm:** review bảo mật (opus) xong; tính vào G10 qua WP-11.7 | WP-11.1, WP-11.2, WP-11.3 | L |
| WP-11.5 | P10 | win | Win: dialog ghép, hàng máy trong cây, role chip, xem pane máy ghép | Đích: `apps/win/src/features/machines/{pair_dialog,machine_row,remote_pane,role_chip}.rs`, `apps/win/src/features/settings/pages/remote_peers.rs` | 1. Dialog quét / nhập mã + fingerprint. 2. Hàng máy trong cây có status dot, role chip, menu Revoke / đổi role (phía B). 3. Mở pane máy ghép: terminal bytes + chat view (đã mask), banner stale khi mất kết nối. 4. Kiểm role: nút bị khoá có lý do, không ẩn | Snapshot `machine-row`, `pair-dialog`, `remote-pane-stale`; E2E `desktop-pair-basic` | **Agent tự kiểm:** snapshot khớp; `cargo test --locked -j 4` trong `apps/win` xanh<br>**Cổng kiểm:** app mở được; ghép với 1 instance thứ 2; ảnh native duyệt; tính vào G10 qua WP-11.7 | WP-11.3, WP-11.4, WP-08.P4.18, WP-08.P10.10 | L |
| WP-11.6 | P10 | mac | mac: dialog ghép, hàng máy trong cây, role chip, xem pane máy ghép | Đích: `apps/mac/Sources/FeatureMachines/{PairDialog,MachineRow,RemotePane,RoleChip}.swift`, `apps/mac/Sources/FeatureSettings/Pages/RemotePeers.swift` | Như WP-11.5; VoiceOver đọc tên máy, trạng thái, role | Snapshot `machine-row`, `pair-dialog`, `remote-pane-stale`; E2E `desktop-pair-basic` | **Agent tự kiểm:** snapshot khớp; `xcodebuild test -scheme Orrery -configuration Debug -jobs 4` nhóm WP xanh<br>**Cổng kiểm:** app mac Debug mở được; ảnh native duyệt; tính vào G10 qua WP-11.7 | WP-11.3, WP-11.4, WP-08.P4.19, WP-08.P10.10 | L |
| WP-11.7 | P10 | any | Nghiệm thu ghép desktop: 2 instance, role, bảo mật, mất mạng | `apps/e2e-native/remote/desktop-pair/*`, `qa/desktop-pairing.md`, `docs/orrery-remote.md` (thêm mục ghép desktop), `docs/remote-integration.md` | 1. Kịch bản 2 instance trên 1 máy (2 `CCM_DATA_DIR`, cổng khác nhau): ghép, xem, gõ, git, thu hồi. 2. Ma trận role x hành động (mục 3). 3. Mất kết nối, relay giả, mã hết hạn, mã dùng lại. 4. Kiểm không rò: quét log, file `peers.json`, payload không có env, secret, app key, PTY token. 5. Cập nhật tài liệu và `CLAUDE.md` mục ngoại lệ nếu cần | E2E `desktop-pair-*` (basic, roles, stale, revoke, secret-leak-scan); `node scripts/qa-remote.mjs` vẫn xanh (điện thoại không hồi quy) | **Agent tự kiểm:** E2E nhóm `desktop-pair-*` xanh trên cả 2 nền tảng; scan rò secret sạch<br>**Cổng kiểm:** chủ nhân ghép 2 máy thật qua LAN và qua relay, ký `OK desktop-pairing <ngày>` trong `qa/desktop-pairing.md`; tính vào G10 | WP-11.5, WP-11.6, WP-08.P10.14 | M |

## 7. Rủi ro

| Rủi ro | Mức | Giảm |
|---|---|---|
| Máy A bị chiếm thì điều khiển được máy B ở role `full` | Cao | Role mặc định gợi ý `chat`; lệnh nguy hiểm cần xác nhận trên B; Revoke 1 chạm; access log cả 2 phía |
| Tái dùng host điện thoại làm lệch hành vi điện thoại | Trung bình | WP-11.1 tách client, không đổi giao thức; `qa-remote.mjs` chạy lại trong WP-11.7 |
| Terminal bytes máy ghép nặng, làm janky UI | Trung bình | Chỉ subscribe pane đang hiện; bench jank / idle CPU (WP-09.19) tính cả pane máy ghép |
| Cây có nhiều máy làm rối sidebar | Thấp | Fold theo cấp, máy offline thu gọn mặc định |

## 8. Đã chốt (chủ nhân 15/12/2026)

1. Máy desktop mới ghép mặc định role `full`, hạ xuống `chat` / `view` trong Settings.
2. Bản đầu cho mở session agent mới trên máy kia từ host picker, chỉ với role `full`.
3. Dùng chung relay của điện thoại, tách kênh theo loại client.

## Lịch sử sửa

| Bản | Ngày | Nội dung |
|---|---|---|
| 1 | 15/12/2026 | Tạo từ O11 của `PLAN-orca-ui.md`; ngoại lệ core principle số 16 đã duyệt. |
