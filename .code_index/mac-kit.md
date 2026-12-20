# mac-kit: design system OrreryUI (`apps/mac/Sources/OrreryUI`)

Feature chỉ ghép kit + token; không màu / font / số đo thô (`scripts/mac-arch-check.mjs` chặn trong `Feature*` / `Router`). Tên theo SPEC-04 §5, khớp kit Windows (`win.md`) khi có cùng widget. App: `mac.md`.

## Token (`Theme/Tokens.swift`, `Theme/Palette.swift`, `Theme/Themes.swift`)

- Theme (WP-04.3): `ThemeId` struct (rawValue = khoá variant, `allCases` 28 từ FFI, `core` 3, `init?(resolving:)` nhận alias), `ThemeCatalog` (cache `TokensDto` + `Palette`), `Palette+Tokens.swift` dựng `Palette` từ token (syntax kéo tới 4.5:1, theme sáng mà well tối thì terminal sáng, galaxy đen thuần), `Tokens+Color.swift` SINH (`xxxColor`, `rgba(key)`), `OrreryBridge/ThemeBridge.swift` (typealias `TokensDto`), `ThemeStore.tokens/customJson/randomJson` + `Environment(\.tokens)` + `.themed(store)`. Cũ: `Palette` (`orrery-light`, `orrery-dark`, `galaxy` đen thuần), `TerminalPalette` (nền, chữ, con trỏ, chọn, 16 ANSI), `ThemeStore` (pref `ccm.mac.theme`).
- `Space` (xxs 2 … x5 32, `treeIndent` 10 = thụt 1 cấp cây), `Size` thêm `focusRing`, `timelineRow` / `Bar` / `Min` / `Label`, `orbitCard` 280, `detailPanel` 440, `statColumn`, `quotaMeter`, `Radius` (tag 6, control 8, card 12, dialog 18), `Size` (rail 264, row 32, tab 28, paneHead 34, `foldSlot` = chevron 13, `filesTree` 260, `changesList` 280, `gutter` 44, `codeRow` 18, `findField` 220, `settings` 560x460, `toolbarHint` 26 …), `IconSize`, `Elevation` (flat, hairline, raised, floating), `Surface`, `TypeStyle`, `Tone`.

- Số đo Orca `Dim`: `mac-dim.md`.

## Widget (`Kit/`)

| Nhóm | API |
|---|---|
| Chữ, icon | `KitText`, `KitIcon`, enum `Icon` (SF Symbols, `Icon.status`, `Icon.provider`; có `file`, `diff`, `orbit`, `usage`, `pin`, `star`, `rename`, `stop`, `copy`, `read`, `edit`, `timeline`, `openPane`) |
| Nút | `KitButton(variant:, shortcut:, key: .confirm/.cancel)`, `IconButton` (nhãn bắt buộc), `TitleHint` (KeyHint + nhãn bấm được, dùng trong `NSToolbarItem`), `KeyAction(shortcut)` (phím tắt ẩn, vd `⌥M`) |
| Chip, trạng thái | `Chip`, `Tag(text, tone:, mono:)`, `CountBadge`, `KeyHint`, `Meter`, `StatusIcon`, `StatusBadge`, `StatusDot`, `MachineDot`, `RoleBadge`, `ToneChip`, `FilterChip` |
| Danh sách | `ListRow(title, depth:, fold:, leading:, extra:, trailing:)`: thụt `depth * Space.treeIndent`, chevron trong `Size.foldSlot` (hit cao `Size.row`), guide thẳng tâm chevron cấp cha (`TreeMetrics.chevronX` / `guideX`); `extra` (vd tag model) tự ẩn trước khi title bị cắt (`TitleFirstLayout`, `TreeMetrics.showsExtra`), `trailing` (tuổi) luôn giữ. `SectionLabel`, `KitList` (LazyVStack ảo hoá) |
| Code | `CodeLines(lines, style: CodeLineStyle(language:, wrap:, twoGutters:), current:, currentMark:, selection:, onSelect:) { below }`: nền dòng vuông, phủ hết bề ngang (`CodeRowMetrics.rowWidth` = max(viewport, dòng rộng nhất) khi tắt wrap), gutter tint đậm hơn 1.6 lần, các dòng liền nhau không khe; `codeRowProbe` env để test đo bề rộng; wrap tắt = cuộn ngang; gutter bấm chọn dòng (Shift mở rộng); `below(line)` gắn view dưới dòng (nút hunk, ô ghi chú). `CodeLine.state` = state syntax đầu dòng. Syntax (`Syntax/`): `SyntaxLanguage.detect(path:)` swift, kotlin, rust, ts, js, json, md, yaml; `SyntaxTokenizer.tokenize` / `states`; `SyntaxHighlight.attributed`; màu `Palette.syntax` (`SyntaxPalette.light` / `.dark`, ≥ 4.5:1) |
| Split | `ResizableSplit(id:, defaultWidth:) { side } detail: { }`: mặc định 220, min 160, max 45 %, seam 1 px + `SplitDivider` (double-click về mặc định), width + collapsed lưu `ccm.mac.split.v1.<id>.*`; `SidebarToggle(id:, label:, shortcut:)`; `SplitMetrics.clamp`. Tên để Windows dùng lại |
| Khung | `Panel`, `.elevation`, `.kitSurface`, `.hairline`, `Hairline`, `Card(tint:)`, `CodeBlock`, `PageHeader`, `FlowRow` |
| Tab, chia | `TabStrip`, `Tab`, `Segmented`, `SplitDivider` |
| Nổi, hộp thoại | `PopoverCard`, `MenuButton` + `MenuEntry`, `KitMenuButton` (nút chữ có menu), `ConfirmCard` (xác nhận, preview, danger), `InlineNote`, `CommandPalette` + `PaletteItem` / `PaletteFilter` / `PaletteCursor`, `DialogCard`, `FieldGroup`, `OptionCard`, `MenuField` |
| Nhập | `KitTextField` trên `KeyField` (NSTextField, `FieldKey` lên / xuống / trang / Enter / Esc), `FindBar` (ô tìm + "x / y" + trước / sau), `PromptBox`, `KitToggle`, `KitStepper`, `KitTextArea` (xem WP-04.10); `Shortcut.keyEquivalent` (`↩`, `esc`) |
| Cài đặt | `SettingsRow(title, detail:) { control }` |
| Trạng thái rỗng | `EmptyState`, `Shimmer`, `ShimmerRows` |
| Hình dạng | `KitShape.control` / `tag` / `card` / `inner` (continuous), `.shapeChrome(shape, fill:, stroke:, focused:)`: fill, stroke, clip, contentShape và vòng focus cùng 1 shape. Mọi nút / chip / tag / tab / segmented / menu field dùng nó; nút `.buttonStyle(.plain)` hoặc `KitButtonStyle` + `.focusEffectDisabled()`, không bezel hệ thống. `ControlFace(variant:, pressed:, hovered:, ring:)` + `ControlColors.of` |
| Menu | `KitMenuButton`, `MenuButton`, `MenuField` mở `NSMenu` qua `KitMenu.pop` (không dùng `Menu` của SwiftUI vì macOS vẽ bezel); `MenuEntry(disabled:, destructive:, separatorBefore:)`; `.kitContextMenu(entries)` cho chuột phải |
| Monitor | `StatusDots` (max 5 + "+N"), `TimelineTrack(TimelineSpec)` (Canvas, bar theo status, tick span, lỗi màu error), `StatBlock`, `KitGrid` (LazyVGrid adaptive), `InlineRenameField` (Enter lưu, Esc huỷ), `Meter(width:)`, `Card(tint:, outline:, selected:, spacing:)` |
| Round 6 | `Banner(icon, title:, tone:, close:) { content } actions:` (1 shape), `VerticalLabel` (strip cột board), `AgeText(iso)` / `AgeText(date:)` + `ClockReader` đọc `AgeClock` env (không timer riêng), icon `snooze`, `alarm`, `board`, `compact`, `command`, `away`, `port`, `layouts`, `reopen`, `overview`, `focus`, `project`; token `Size.boardStrip/boardColumn/commandBar/peek/overview…`; `Shortcut.display` tab = `⇥` |
| Round 7 | `ToastItem` + `ToastView`, `CommandPalette(scopes:, step:, commit:, hints:)` + `PaletteScope` (prefix, cycle), `PaletteItem(scope:, badge:, alt:, forget:)`, `FieldKey` thêm left / right / altSubmit (⌘↩) / forget (⇧⌫) / tab / backTab, `LogKit` (LogList, ProgressBar), `DataKit` (SizeBar, HeatCell, TreemapCanvas), `CheckKit` (SizedDialog, CheckRow), `SettingsKit`, icon run / device / disk / history / plan / prompt / queue / secret / clash / quota... |
| WP-04.10 | Textarea / Checkbox / Radio / Slider / Select / Combobox / Tooltip / SideSheet / Tree / TabReorder / Accordion / Wizard / KeyCapture / ColorPicker / ZoomHud / ImageCompare, id `kit.<kind>.<name>`: xem `mac-kit-widgets.md` |
| Chuỗi | `L.s` / `L.f` đọc `Resources/Localizable.xcstrings` (en + vi); `L.language` (`AppLanguage` system / en / vi) đổi bundle `.lproj` lúc chạy |
| Font | `FontRegistry` (`registerBundled`, `font(id:size:weight:)`, `codeFont`, `uiFont`) đăng ký 19 họ TTF qua CoreText từ `assets/fonts` (`fonts.md`) |

## Test kit

- `Tests/OrreryUITests`: syntax (`SyntaxTests`: ngôn ngữ, state nhiều dòng, span trong biên, 2 MB < 3s, màu ≥ 4.5), `SplitMetrics`, contrast 3 theme, catalog đủ en + vi, shortcut không trùng, `TreeMetrics` (thụt 10-12, guide = tâm chevron, extra ẩn trước title).
- `CodeRowWidthTests`: bề rộng dòng = viewport (wrap, không wrap dòng ngắn), = dòng rộng nhất khi dòng dài; màu hover khác thường cho mọi variant.
- `Tests/OrreryUISnapshotTests` (swift-snapshot-testing 1.19.7): gallery kit + `CodeLines` + syntax / ghi chú / `ConfirmCard` + `testButtonStates` (4 variant x thường / hover / nhấn / focus / tắt, icon, menu, chip, tab, segmented, menu field) cho 3 theme, ảnh gốc `__Snapshots__/KitSnapshotTests/*.png`; galaxy đo pixel đen thuần. Đổi UI kit có chủ ý: xoá ảnh gốc, chạy test 2 lần (lần 1 ghi lại, báo fail).

- Motion, Backdrop sao, Spinner: `motion.md`. Kit số đo Orca: `mac-kit-orca.md`
