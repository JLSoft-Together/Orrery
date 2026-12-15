# mac: app macOS native SwiftUI (`apps/mac`, khung sớm)

Khung app native mac theo wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`), chạy song song native P1. Cấu trúc theo SPEC-06 §1 (AppKit lifecycle + `NSHostingView`, package `OrreryKit` feature + tầng, XcodeGen, macOS 15, Swift 6 strict). Report: `.planning/native-ui/wp/MAC-SKELETON-report.md`.

## Đường vào

- `cd apps/mac && xcodegen generate` (sinh `Orrery.xcodeproj`, `App/Info-Orrery.plist`, cả 2 trong `.gitignore`).
- Build + test: `xcodebuild -project Orrery.xcodeproj -scheme Orrery -configuration Debug -jobs 4 -derivedDataPath build/DD -skipPackagePluginValidation build test` (cờ plugin vì SwiftTerm có build plugin).
- Luật: `node scripts/mac-arch-check.mjs` (file ≤ 400 dòng, model / store ≤ 300, không comment, `Feature*` / `Router` không có style thô: `RGBA(`, `.font(`, `Color(`, padding / spacing / frame số).
- Env: `ORRERY_SOURCE=fixture`, `ORRERY_DEV_CORE_URL` (mặc định `ws://127.0.0.1:4317/ws`), `ORRERY_THEME`; Debug thêm `ORRERY_SNAPSHOT_DIR` / `_THEMES` / `_QUIT`, `ORRERY_DEMO_LAYOUT=1` (`AppShell/DebugSnapshot.swift`, chụp bằng `cacheDisplay`, không cần quyền Screen Recording).

## Target và file chính

| Path | Vai trò |
|---|---|
| `Sources/OrreryBridge/SessionSource.swift` | protocol `SessionSource`, `FixtureSource`, `SourceFactory.make` (chỗ thay bằng FFI) |
| `Sources/OrreryBridge/DevCoreSource.swift` | actor WS tới `orrery-core serve --dev`, backoff 1/2/5/10/15 s |
| `Sources/OrreryBridge/MonitorEvent.swift::MonitorWire.parse` | `ServerMessage` -> `MonitorEvent` (event lạ `.ignored`, phần tử hỏng bỏ qua) |
| `Sources/OrreryBridge/MonitorState.swift` | reducer thuần: snapshot, patch JSON merge (`null` xoá field), lệch `seq` -> `.gap` |
| `Sources/OrreryBridge/MonitorStore.swift` | `@Observable` store chung, gap gửi `resync`, `SnapshotCache` (Caches/<bundle>/monitor-snapshot-v1.json) |
| `Sources/OrreryUI/Theme/` | `Palette` + 3 theme (`Themes.swift`, giá trị từ `apps/web/src/themes.css`), `ThemeStore`, `Tokens.swift` |
| `Sources/OrreryUI/Keys/Shortcuts.swift` | `CommandId` (1 nguồn cho menu, palette, KeyHint), `Shortcut`, `Mods` |
| `Sources/FeatureRail/Model/` | `RailTree` (máy > project > branch > session > subagent), `RailFlatten`, `RailModel` (fold lưu prefs) |
| `Sources/FeatureWorkspace/Model/` | `WorkspaceLayout` (nhóm, tab, split max 4, trọng số), `ChatTimeline` (activity -> mục chat) |
| `Sources/FeatureTerminal/TerminalRegistry.swift` | giữ `LocalProcessTerminalView` theo tab id, login shell, đổi theme |
| `Sources/Router/AppModel.swift::perform` | 1 chỗ chạy `CommandId`; `RootView`, `StatusBarView` |
| `Sources/AppShell/` | `AppController` (cửa sổ, đóng = ẩn), `MainMenu` dựng từ `CommandId` |

## Bộ kit OrreryUI (design system, tên theo SPEC-04 §5)

Feature chỉ ghép kit + token; không màu / font / số đo thô (`mac-arch-check` chặn).

| Nhóm | API (`Sources/OrreryUI/...`) |
|---|---|
| Token | `Space` (xxs 2 … x5 32), `Radius` (tag 6, control 8, card 12, dialog 18), `Size` (rail 264, row 32, tab 28, tabStrip 36, paneHead 34, statusBar 28 …), `IconSize`, `Elevation` (flat, hairline, raised, floating), `Surface` (vai trò nền), `TypeStyle` (body, small, caption, title, label, mono …), `Tone` (primary, secondary, tertiary, accent, inverse, status, agent) |
| Chữ, icon | `KitText(text, style, tone:)`, `KitIcon(Icon, size:, tone:)`, enum `Icon` (SF Symbols, `Icon.status`, `Icon.provider`) |
| Nút | `KitButton(title, icon:, variant: .primary/.secondary/.ghost/.danger, shortcut:)`, `IconButton(icon, label:)` (nhãn bắt buộc) |
| Chip, trạng thái | `Chip`, `Tag`, `CountBadge`, `KeyHint`, `Meter`, `StatusIcon`, `StatusBadge` (icon + chữ + màu), `StatusDot` |
| Danh sách | `ListRow(title, depth:, fold:, selected:)` (indent guide, hover), `SectionLabel`, `KitList` (LazyVStack ảo hoá, id ổn định) |
| Khung | `Panel`, `.elevation(_:surface:radius:)`, `.kitSurface(_)`, `.hairline(edge)`, `Hairline` |
| Tab | `TabStrip { tabs } trailing:`, `Tab(title, active:, groupFocused:)`, `Segmented` |
| Chia pane | `SplitDivider(onDrag:onReset:)` (vùng kéo 8 px, đôi click chia đều) |
| Nổi | `PopoverCard`, `MenuButton` + `MenuEntry`, `CommandPalette` + `PaletteItem` + `PaletteFilter` |
| Nhập | `KitTextField` (icon, nút xoá, autoFocus), `PromptBox` (composer) |
| Trạng thái rỗng | `EmptyState(icon, title:, message:) { action }`, `Shimmer`, `ShimmerRows` (nhấp nháy phẳng, tắt khi Reduce Motion) |
| Chuỗi | `L.s` / `L.f` đọc `Resources/Localizable.xcstrings` (en + vi) |
| Font | `FontRegistry.codeFont` JetBrains Mono woff2 3 subset + cascade list; UI dùng font hệ thống |

## Bất biến

- Feature không import feature khác; `Router` ghép (`WorkspaceView` nhận closure vẽ pane).
- Không network chặn khung đầu: cache snapshot hiện trước, WS nối nền.
- Trạng thái luôn icon + chữ + màu; không gradient, không blur / material.
- Terminal tab ẩn vẫn sống (registry); đóng tab thì `terminate()`.
- Lệnh mới: thêm `CommandId` + chuỗi `cmd.<id>` + nhánh `AppModel.perform`; menu và palette tự có.

## Liên kết

- Spec: `.planning/native-ui/SPEC-06-mac-swiftui.md`, `SPEC-04-design-system.md` §5, `.planning/PLAN-orca-ui.md`.
- Giao thức WS: `protocol.md`, `packages/shared/src/types.ts`.
