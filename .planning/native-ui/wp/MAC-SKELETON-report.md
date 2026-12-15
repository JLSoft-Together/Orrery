# MAC-SKELETON: khung app macOS SwiftUI theo wireframe Orca (2026-12-15)

Nguồn: `.planning/native-ui/wireframe-orca/index.html` (4 màn, đã duyệt), `SPEC-06-mac-swiftui.md` §1 / §4 / §5.1, `SPEC-04-design-system.md` §1 / §5 / §6A, `.planning/PLAN-orca-ui.md`. Index: `.code_index/mac.md`.

## Đã làm

- `apps/mac`: `Package.swift` (package `OrreryKit`, swift-tools 6.0, macOS 15, Swift 6 strict) với target `OrreryBridge`, `OrreryUI`, `FeatureRail`, `FeatureWorkspace`, `FeatureTerminal`, `Router`, `AppShell` + 4 test target. `project.yml` XcodeGen: app `Orrery` bundle `dev.ccm.orrery.shell`, ký ad-hoc, không hardened runtime. App target chỉ `App/main.swift` + `App/AppDelegate.swift` (AppKit lifecycle, `NSHostingView`).
- Nguồn dữ liệu: protocol `SessionSource`; `DevCoreSource` (WS `/ws` của `orrery-core serve --dev`, snapshot + event tăng dần, lệch `seq` thì gửi `resync`, backoff 1/2/5/10/15 s); `FixtureSource` (mẫu giống wireframe). Reducer thuần `MonitorState` (patch `null` xoá field, event / status lạ không làm vỡ). Cache snapshot ở `Caches/<bundle>/monitor-snapshot-v1.json`: mở app hiện cache trước, WS nối nền.
- Kit `OrreryUI` (design system, tên theo SPEC-04 §5): token `Space` / `Radius` / `Size` / `IconSize` / `Elevation` 3 mức + flat / `Surface` / `TypeStyle` / `Tone`; widget `KitText`, `KitIcon` + `Icon`, `KitButton` (primary, secondary, ghost, danger), `IconButton`, `Chip`, `Tag`, `CountBadge`, `KeyHint`, `Meter`, `StatusIcon`, `StatusBadge`, `StatusDot`, `ListRow`, `SectionLabel`, `KitList`, `Panel`, `Hairline`, `Tab`, `TabStrip`, `Segmented`, `SplitDivider`, `PopoverCard`, `MenuButton`, `KitTextField`, `PromptBox`, `EmptyState`, `Shimmer`, `ShimmerRows`, `CommandPalette`. `CommandId` là 1 nguồn cho menu, palette, KeyHint. Feature chỉ ghép kit + token; `scripts/mac-arch-check.mjs` chặn style thô trong `Feature*` / `Router`.
- Theme: `orrery-light`, `orrery-dark`, `galaxy` (giá trị lấy từ `apps/web/src/themes.css`), đổi qua menu View > Theme, palette, nút Settings (tạm = theme kế), `⌘,`. Không gradient, không blur / material.
- Màn: rail cây máy > project > branch > session (status icon + chữ + màu, model tag, tuổi; subagent mở bằng chevron, fold lưu prefs), mục đầu Search / Cần bạn (đếm) / Tasks, chân Settings / Help; tab strip pill; workspace split (max 4 nhóm, seam 1 px kéo được, đôi click chia đều); pane header (máy / project / branch, StatusBadge, Terminal | Chat, `⌃.`, menu …); terminal SwiftTerm 1.99.6 chạy login shell ở cwd session (thiếu thì home), sống khi đổi tab; chat view dựng từ activity (prompt, tool gom nhóm, subagent, thẻ Cần bạn) + composer chỉ xem; command palette `⌘K`; empty state + shimmer; status bar (quota Claude / Codex, kết nối, RAM, terminal, session, máy).
- String Catalog en + vi (`OrreryUI/Resources/Localizable.xcstrings`, 92 khoá). Font code JetBrains Mono (woff2 có sẵn trong repo, 3 subset nối bằng cascade list, kèm OFL); chữ UI dùng font hệ thống như wireframe.
- Mượt: không chặn khung đầu (cache rồi WS), list dùng `LazyVStack` id ổn định, rail / chat tính ngoài `body`, kéo seam tắt animation, spinner tôn trọng Reduce Motion.
- `.gitignore`: `apps/mac/*.xcodeproj/`, `.build/`, `build/`, `DerivedData/`, `.swiftpm/`, `App/Info-*.plist`.

## Test

- `xcodebuild … -scheme Orrery -configuration Debug -jobs 4 build test`: BUILD + TEST SUCCEEDED, 36 test, 0 fail (OrreryBridgeTests 15, OrreryUITests 9, FeatureRailTests 5, FeatureWorkspaceTests 7). Gồm parse snapshot thật chụp từ serve dev + demo-fixture (`Tests/OrreryBridgeTests/Fixtures/dev-core-snapshot.json`, đã bỏ path máy), patch / gap / stale / direct, cache round trip, contrast chữ và status ≥ 4.5 / 3 cả 3 theme, catalog đủ en + vi, font bundle nạp được, shortcut không trùng, rail tree + fold, layout split / close / equalize, chat timeline.
- `node scripts/mac-arch-check.mjs`: 54 file, 0 vi phạm. `node scripts/index-check.mjs` sạch.
- Không có snapshot test ảnh (chưa thêm swift-snapshot-testing).

## Chạy thử

- Serve dev riêng: `orrery-core serve --dev`, `CCM_PORT=4417` (4317 đang là app Orrery thật của chủ nhân), `CCM_DATA_DIR` + `CLAUDE_CONFIG_DIR` tạm, `CCM_VERIFY_PROCESSES=0`, stdin giữ mở bằng `tail -f /dev/null |` (serve thoát khi stdin EOF); `node scripts/demo-fixture.mjs --root=<tạm>`. App nối `ORRERY_DEV_CORE_URL=ws://127.0.0.1:4417/ws`, status bar báo Live, rail hiện 5 session demo + subagent.
- Screenshot QA (chụp trong app bằng `cacheDisplay`, máy không cấp quyền Screen Recording cho `screencapture`): ở scratchpad phiên `mac-skeleton/mac-orrery-light.png`, `mac-orrery-dark.png`, `mac-galaxy.png`, không đưa vào repo. Đã dừng serve, fixture, app; xoá ảnh tạm, cache snapshot demo, pref theme.

## Lệch so với wireframe

1. Terminal: `cacheDisplay` không chụp lớp Metal của SwiftTerm; ảnh dark / galaxy thấy prompt, ảnh light thấy nền xám nhạt trong khung tối. Chưa kiểm bằng mắt trên màn thật.
2. Theme `orrery-light` giữ terminal tối (token `well` của theme web); wireframe vẽ terminal sáng.
3. Status color theo theme Orrery (working cam, waiting vàng), wireframe dùng xanh / cam.
4. Chưa có: hàng máy remote và role (O11), worktree tách khỏi branch, Inbox Cần bạn dạng màn riêng (màn 3; hiện chỉ nhảy tới session chờ đầu tiên), hộp chọn máy khi tạo session (màn 4), menu trả lời / nút trong khung câu hỏi, Jump palette `⌘J` riêng, sao Galaxy tĩnh.
5. Chat: WS dev không có transcript, chỉ có activity (tên tool, ít khi có path); composer chỉ xem, chưa gửi (gửi cần ngoại lệ core principle + FFI).
6. Terminal pane của session là shell mới ở cwd session, không gắn PTY thật của agent.
7. Titlebar dùng titlebar hệ thống (C9) + chip `⌘K` / `⌃.` bên phải; wireframe ghi `Ctrl+K` / `Ctrl+J`.
8. Phím mũi tên trong palette có thể bị `TextField` nuốt (Enter chạy mục đầu được); chưa kiểm tay.

## Chuyển sang FFI

1. Thêm target `OrreryFFI` (Swift 5 mode, mã UniFFI sinh) + `Frameworks/OrreryCore.xcframework` + pre-build `scripts/mac-core.mjs` theo SPEC-06 §1.3 / §1.4.
2. Viết `FfiSource: SessionSource` (hoặc thay `MonitorStore.apply` bằng `FrameDto` của SPEC-02 B4): `VmObserver.onFrame` -> `AsyncStream`, lệch rev gọi `vm.resync()`. `MonitorState` / `MonitorWire` khi đó chỉ còn cho test hoặc bỏ.
3. `SourceFactory.make` chọn FFI; `DevCoreSource` giữ cho `ORRERY_SOURCE=dev`.
4. Terminal: `TerminalRegistry` đổi từ `LocalProcessTerminalView` sang `TerminalView` + `TermHubFfi` (byte qua C ABI `orrery_term_*`, SPEC-06 §2.5), pane session gắn PTY thật.
5. i18n: SPEC-06 chọn bảng i18n từ Rust (`i18n_table`); String Catalog hiện tại là tạm, `L.s` là chỗ đổi duy nhất.
6. Theme: `Themes.swift` thay bằng `theme_resolve` / `themes.json` (SPEC-04 §1.8), giữ API `Palette` / `Tone` / `Surface`.
7. Menu: `MainMenu` đổi sang `menu_spec(locale)`; `CommandId` map sang id registry phím tắt.
