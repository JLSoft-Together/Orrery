# mac-kit: design system OrreryUI (`apps/mac/Sources/OrreryUI`)

Feature chỉ ghép kit + token; không màu / font / số đo thô (`scripts/mac-arch-check.mjs` chặn trong `Feature*` / `Router`). Tên theo SPEC-04 §5, khớp kit Windows (`win.md`) khi có cùng widget. App: `mac.md`.

## Token (`Theme/Tokens.swift`, `Theme/Palette.swift`, `Theme/Themes.swift`)

- `Palette` 3 theme (`orrery-light`, `orrery-dark`, `galaxy` đen thuần), `TerminalPalette` (nền, chữ, con trỏ, chọn, 16 ANSI), `ThemeStore` (pref `ccm.mac.theme`).
- `Space` (xxs 2 … x5 32, `treeIndent` 10 = thụt 1 cấp cây), `Radius` (tag 6, control 8, card 12, dialog 18), `Size` (rail 264, row 32, tab 28, paneHead 34, `foldSlot` = chevron 13, `filesTree` 260, `changesList` 280, `gutter` 44, `codeRow` 18, `findField` 220, `settings` 560x460, `toolbarHint` 26 …), `IconSize`, `Elevation` (flat, hairline, raised, floating), `Surface`, `TypeStyle`, `Tone`.

## Widget (`Kit/`)

| Nhóm | API |
|---|---|
| Chữ, icon | `KitText`, `KitIcon`, enum `Icon` (SF Symbols, `Icon.status`, `Icon.provider`; có `file`, `diff`, `refresh`, `bell`, `model`, `review`, `binary`) |
| Nút | `KitButton(variant:, shortcut:, key: .confirm/.cancel)`, `IconButton` (nhãn bắt buộc), `TitleHint` (KeyHint + nhãn bấm được, dùng trong `NSToolbarItem`), `KeyAction(shortcut)` (phím tắt ẩn, vd `⌥M`) |
| Chip, trạng thái | `Chip`, `Tag(text, tone:, mono:)`, `CountBadge`, `KeyHint`, `Meter`, `StatusIcon`, `StatusBadge`, `StatusDot`, `MachineDot`, `RoleBadge`, `ToneChip`, `FilterChip` |
| Danh sách | `ListRow(title, depth:, fold:, leading:, extra:, trailing:)`: thụt `depth * Space.treeIndent`, chevron trong `Size.foldSlot` (hit cao `Size.row`), guide thẳng tâm chevron cấp cha (`TreeMetrics.chevronX` / `guideX`); `extra` (vd tag model) tự ẩn trước khi title bị cắt (`TitleFirstLayout`, `TreeMetrics.showsExtra`), `trailing` (tuổi) luôn giữ. `SectionLabel`, `KitList` (LazyVStack ảo hoá) |
| Code | `CodeLines([CodeLine], twoGutters:, current:, currentMark:)`: dòng mono xuống dòng (không cuộn ngang), gutter số dòng, tone `plain/added/removed/hunk/meta`, `marks` tô kết quả tìm, cuộn tới `current`. Dùng cho diff và file viewer |
| Khung | `Panel`, `.elevation`, `.kitSurface`, `.hairline`, `Hairline`, `Card(tint:)`, `CodeBlock`, `PageHeader`, `FlowRow` |
| Tab, chia | `TabStrip`, `Tab`, `Segmented`, `SplitDivider` |
| Nổi, hộp thoại | `PopoverCard`, `MenuButton` + `MenuEntry`, `CommandPalette` + `PaletteItem` / `PaletteFilter` / `PaletteCursor`, `DialogCard`, `FieldGroup`, `OptionCard`, `MenuField` |
| Nhập | `KitTextField` trên `KeyField` (NSTextField, `FieldKey` lên / xuống / trang / Enter / Esc), `FindBar` (ô tìm + "x / y" + trước / sau), `PromptBox`, `KitToggle`, `KitStepper` |
| Cài đặt | `SettingsRow(title, detail:) { control }` |
| Trạng thái rỗng | `EmptyState`, `Shimmer`, `ShimmerRows` |
| Chuỗi | `L.s` / `L.f` đọc `Resources/Localizable.xcstrings` (en + vi); `L.language` (`AppLanguage` system / en / vi) đổi bundle `.lproj` lúc chạy |
| Font | `FontRegistry.codeFont` JetBrains Mono woff2 3 subset |

## Test kit

- `Tests/OrreryUITests`: contrast 3 theme, catalog đủ en + vi, shortcut không trùng, `TreeMetrics` (thụt 10-12, guide = tâm chevron, extra ẩn trước title).
- `Tests/OrreryUISnapshotTests` (swift-snapshot-testing 1.19.7): gallery kit + `CodeLines` cho 3 theme, ảnh gốc `__Snapshots__/KitSnapshotTests/*.png`; galaxy đo pixel đen thuần. Đổi UI kit có chủ ý: xoá ảnh gốc, chạy test 2 lần (lần 1 ghi lại, báo fail).
