# HANDOFF: Orrery mac (2026-12-23)

Đọc file này là làm tiếp được phần mac. Trả lời tiếng Việt, gọi "chủ nhân", xưng "con", viết ngắn. Thay `archive/HANDOFF-2026-12-22-1856-mac.md`. Phần Windows: `HANDOFF-2026-12-22-1745-win.md` và `HANDOFF-2026-12-23-win-addendum.md`.

## 1. Đang ở đâu

- Mọi gói trong `PLAN-2026-12-22-mac-parity.md` (M0 tới M11, N1 tới N7) đã xong và nằm trong `master`. Chưa push từ `c2e90710`.
- Kiểm cuối: 20/20 bundle, 2394 test mac; 1488 test Rust (`host-core`, `ffi-swift`, `layer-rules`); clippy, 4 lint sạch; 10 kịch bản e2e chạy trên app QA thật trong sandbox, đạt hết.
- Bộ cài: `apps/mac/release/Orrery_Preview_5.0.0-preview.1_{arm64,x64}.dmg` (64.1 MB, 68.8 MB): checksum, chữ ký ad-hoc và arch của 3 binary đều đúng. Chưa mở thử bản nào; gói cập nhật chưa ký vì chưa có khoá updater. Đừng kiểm bằng `orrery-core --version`: binary không có cờ này, nó mở service rồi chờ mãi.
- Không còn agent hay build nào chạy. Worktree `Orrery-mac-n` và nhánh `wp/mac-n`: đã xoá sau khi merge.

## 2. Phiên này đã làm

- N7: pane do agent, điện thoại, Telegram, link mở hoặc đóng là pane thật. Trước đó core trả `ok` nhưng app không hiện pane nào.
- N6: hộp Compact, quét lỗi trong terminal, công cụ JWT / Base64, menu rail; công tắc Settings không có tác dụng thì nối hoặc ẩn (bảng trong `native-ui/GAP-mac-round2.md`).
- Tab trong Workspace giờ có tên, trạng thái, hành động bấm / đóng / menu cho VoiceOver. Trước đó cây accessibility không có tên tab.
- Cầu e2e: khởi động pty host trước khi cấp token MCP (host khởi động lần đầu sẽ reset danh sách pane, làm token e2e mất hiệu lực), khung vô hạn không còn làm hỏng `ui.tree`. Kịch bản mới `mcp-open-pane`.
- Core dùng chung đã đổi: `native_start.rs`, hàng đợi `ws_take_requests`, `TermOpen::Ticket`, `TermHub::warm` (chỉ e2e gọi).

## 3. Chủ nhân cần kiểm bằng tay

Đêm 23/12 màn hình khoá nên con chưa kiểm được:

1. Terminal vẽ thật, gõ chữ, tiếng Việt.
2. Bấm vào dòng trong danh sách, kéo thả tab / pane, hộp hỏi khi đóng pane đang bận.
3. Agent claude / codex thật gọi `open_session` kèm prompt.
4. GitHub, bot Telegram, điện thoại, relay, Firebase, render kit: cần tài khoản thật.
5. Duyệt ảnh baseline mới: `run-*`, `disk*`, `devices`, `shell-*`, `setup-*`, `settings-remote`, `files-*`, `git-*`, `agent-*`, `recovery-*`, `m12-*`, `n6-*`, `text-compare`, `workspace-canvas`. Đã biết: `settings-remote` bản sáng đang chụp ra nền tối.

Bản Preview dùng chung thư mục dữ liệu `~/Library/Application Support/ccm` với Orrery 4.1.1 đang cài. Nên sao lưu thư mục này trước khi mở lần đầu.

## 4. Còn hở, đã biết

- Pane đang tạm nghỉ (parked) chưa nhận chữ từ điện thoại, MCP `send_to_session`, Telegram.
- Core biết id pty của pane mở từ app sau khoảng 400 ms.
- Pane do điện thoại / Telegram / link mở vào nhóm đầu, không phải nhóm đang focus.
- Nhiều file agent mở trong cùng thư mục dùng chung 1 tab Files.
- Nút Dừng tìm trong file chỉ bỏ kết quả, core chưa có đường huỷ.
- `list_sessions` và `close_session` gọi qua cầu e2e trả `caller`, vì lệnh không đến từ pane thật. Đường thật được phủ bởi `WorkspaceRequestsLiveTests`.

## 5. Việc tiếp

1. Chủ nhân cho phép thì push; commit cuối thêm `[skip ci]` (chủ nhân đã bảo dừng CI).
2. Sửa lỗi chủ nhân thấy khi thử ở mục 3.
3. Trước 5.0.0: khoá ký bản cập nhật và 2 GitHub secret (chủ nhân tạo), Compose H1, H2, H4, H5, kết quả máy Windows, quyết định `migrate_bridges`, CI xanh.

## 6. Quyết định và ràng buộc

- Commit từng gói vào `master` được. **Push: chỉ khi chủ nhân bảo, từng lần.** Không trailer attribution.
- Máy này không sửa `apps/win`. Đổi `apps/core` thì giữ nhỏ và ghi vào addendum Windows.
- Max 2 agent, max 1 build mỗi cây. Ổ đĩa còn dưới 200 GB thì dừng build và báo.
- Không comment trong code. Chuỗi UI en + vi, không em dash, không dấu chấm giữa.
- App thật chỉ chạy trong sandbox e2e, không đụng dữ liệu thật, keyring, token.
- Không đụng worktree `mc-b8`, `mc-c2`, `mc-f1`.

## 7. Lệnh

- Core: `CARGO_BUILD_JOBS=4 node scripts/mac-core.mjs`.
- Test: `cd apps/mac && swift build --build-tests -j 4`, rồi `bash .planning/native-ui/mac-kit/full-test.sh <repo tuyệt đối> <thư mục log tuyệt đối>`.
- App QA: trong `apps/mac`, `ORRERY_E2E=1 xcodegen generate` (khi thêm file), rồi `ORRERY_E2E=1 CARGO_BUILD_JOBS=4 xcodebuild -project Orrery.xcodeproj -scheme Orrery -configuration QA -jobs 4 -destination 'generic/platform=macOS' ARCHS=arm64 ONLY_ACTIVE_ARCH=NO CODE_SIGN_IDENTITY=- -skipPackagePluginValidation -derivedDataPath build/DD build`.
- E2E: `cd apps/e2e-native && node run.mjs --platform mac --exe <app QA> --only <id,...> --report <dir>`.
- dmg: `CARGO_BUILD_JOBS=4 JIN_MAX_THREADS=4 node scripts/dist-native.mjs --mac --preview --arch=arm64`, xong `git restore apps/mobile/pubspec.yaml`.

## 8. Đọc lại

`PLAN-2026-12-22-mac-parity.md`, `native-ui/GAP-mac-round2.md`, `native-ui/wp/MAC-N7-report.md`, `native-ui/mac-kit/rules.md`, `.code_index/lookup-native-mac.md`, `.code_index/ws-requests.md`.
