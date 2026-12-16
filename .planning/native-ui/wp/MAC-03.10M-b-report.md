# MAC-03.10M-b Input + overlay terminal (mac)

## Đã làm
- Policy phím: `FeatureTerminal/TermKeys.swift` (`TermKeys.decide`, thuần). Shift xor Ctrl + Enter ở pane agent gửi LF; pane parked chỉ nhận Enter (wake), phím khác nuốt, Cmd pass; Ctrl+Opt+M / Up / Down bookmark; Ctrl+R history (chỉ khi registry có `onHistory`); Cmd+F find; Cmd+C copy khi có chọn; Cmd+Up / Down nhảy lệnh. Đang soạn IME (`hasMarkedText`) thì luôn pass.
- Đường phím: `HubTerminalView+Input.swift` `TermInput` = 1 local monitor (keyDown, flagsChanged, mouseMoved), vì `keyDown` / `mouseMoved` / `performKeyEquivalent` của SwiftTerm là `public` không `open`, không override được từ ngoài module.
- Link: `ffi-swift/src/term_links.rs` (`term_find_links(text, cwd)` dùng core-vm `find_links` + `resolve_link`, offset utf16; `term_join_wrapped_links(selection, uris, cols)`), bridge `OrreryBridge/TermLinksBridge.swift`. `TermLinks.hit` dựng logical line từ snapshot viewport (soft-wrap, ô wide), trả span theo hàng. Cmd+hover gạch chân bằng `TermOverlayView`, Cmd+click mở: URL http(s) qua NSWorkspace, file qua `TerminalRegistry.onOpenFile` (không có thì reveal trong Finder). SwiftTerm đặt `linkReporting = .none`, `enableOsc8Hyperlinks = false`, `copyOnSelect = .off`.
- Copy: override `copy(_:)`, chuỗi chọn của SwiftTerm đi qua `term_join_wrapped_links` (nối URL bị cắt cứng ở mép cột, hoặc theo uri OSC 8 nếu truyền).
- Overlay: `TermOverlay.swift` subview không nhận chuột; gutter mark lệnh (ok / lỗi theo ansi xanh / đỏ) và bookmark strip ở mép phải, theo abs row `ShellMarks` trừ top viewport (snapshot `absoluteRow`).
- Find: `TermFindBar.swift` implement `TerminalFindBar` (SwiftUI kit `FindBar` + chip Aa / .*), gắn qua `findBarProvider`; search + highlight dùng engine SwiftTerm.
- Nợ 03.10M-a: `HubTerminalView.syncReadPause` gọi `HubPane.setReadPaused` khi view không có window / ẩn, flag `pausesHiddenReads` mặc định TẮT (xem treo).
- Registry: `theme`, `onWake`, `onHistory`, `onOpenFile`, `setParked`, `showFind`. `TerminalPaneView` lấy `ThemeStore` từ environment. 3 key i18n mới `terminal.find.{case,regex,close}`.

## File:line chính
- `TermKeys.swift:44` `decide`; `HubTerminalView+Input.swift` `handlePolicyKey`, `TermInput`; `TermLinks.swift:37` `hit`; `TermOverlay.swift` `draw`; `TermFindBar.swift`; `HubTerminalView.swift:180` copy / mouseDown; `ffi-swift/src/term_links.rs`.

## Test thật
- `cargo test --locked -j 4 -p ffi-swift --lib term_links`: 5 xanh.
- `node scripts/mac-core.mjs` ok; `swift test --filter "TermKeysTests|TermLinksTests|TermViewInputTests"`: 20 test xanh (policy, link hit soft-wrap / wide / file + cwd, gutter, mark jump cuộn, IME replay: marked text không bị chặn, commit UTF-8 tiếng Việt, Backspace 0x7f, read pause, find bar, search SwiftTerm). `ORRERY_PERF=1 swift test` đủ bộ: xem kết quả cuối ở câu trả lời.

## Treo / lệch spec
- Find dùng engine search của SwiftTerm, không `term-core::search` (ffi-swift không phụ thuộc term-core; 2 model reflow khác nhau, dùng chính buffer SwiftTerm nên không lệch).
- Gutter / bookmark map thẳng abs row term-core = abs row SwiftTerm; chưa có kiểm hash ±5 hàng (HubCommand không mang hash). Pane attach có replay có thể lệch, cần term-core gửi hash hàng.
- `pausesHiddenReads` tắt: `hot::deliver` chặn đúng thread của hub tới 5 s cho mỗi chunk khi pane tạm dừng, hub chỉ 2 worker, nhiều pane ẩn có thể làm đứng cả hub. Cần cơ chế hidden gom bên Rust (SPEC-03 4.2) trước khi bật.
- Phím cần agent Shortcuts / AppShell: KeyMonitor trả `.pass` cho phím không Cmd khi terminal focus (ok); nếu bảng shortcut app gán Cmd+F / Cmd+Up / Cmd+Down thì cần để terminal chiếm khi `terminalFocused` (con không sửa). Palette chord (Cmd+K) không đụng.
- Chưa có: paste ảnh cho agent (Cmd+V), notice "đã thêm / xoá bookmark", wire `onWake` / `setParked` / `onOpenFile` / `onHistory` từ AppModel / Workspace (AppModel đúng 300 dòng, không sửa), E2E `e2e/terminal/*`, S3 trên app thật, snapshot ảnh, `xcodebuild test`.
- Cursor pointing-hand khi hover link chưa làm (SwiftTerm quản lý cursor rect).
