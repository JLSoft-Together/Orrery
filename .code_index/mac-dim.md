# mac-dim: số đo Orca cho app mac (`apps/mac/Sources/OrreryUI/Theme/Dim+*.swift`)

Nguồn: SPEC-12a (token, chữ), SPEC-12b (vùng). Khớp win `apps/win/src/ui/tokens/{shell,parts}.rs`. Gói MAC-ORCA-A (2026-12-20). Cha: `mac-kit.md`.

- `Dim+Shell.swift`: `Timing` (ms + `seconds`), `Frame`, `AppRail`, `Rail`, `Tint` (hover / chọn theo sáng tối), `AgentMark`, `Tabs`, `Panes`, `PaneHead`, `StatusBar`, `SideRight`, `Changes`, `DiffTint`, `GitLog`, `Files`.
- `Dim+Parts.swift`: `Button`, `Field`, `Toggle`, `Segmented`, `Badge`, `Keycap`, `Menu`, `Dialog`, `Sheet`, `Tip`, `Toast`, `PaletteBox` (tên tránh trùng struct màu `Palette`), `Card`, `Scrollbar`, `Empty`, `CodeView`, `Terminal`, `Chat`, `Composer`, `Question`, `SettingsPage`.
- `Tokens.swift`: `Size` / `Radius` cũ giữ số (trừ `Size.statusBar` = `Dim.StatusBar.height` 24) để gói B / C / D chuyển dần sang `Dim`. Thêm `Space.pad` 16, `padLg` 20; `TypeStyle` thêm `tiny` 10, `tinyStrong`, `captionStrong` 11/600, `bodyLarge` 14, `bodyLargeStrong`, `heading` 18, `pageTitle` 24.
- Khung dùng ngay: `Kit/ShellCard.swift` (`shellCard`, `ShellCardInsets`), `Kit/WindowDragArea.swift` (`TitleDoubleClick`). Test `OrreryUITests/DimTokenTests.swift`.
- Danh sách hằng đầy đủ: `.planning/native-ui/wp/MAC-ORCA-A-report.md`.
- MAC-ORCA-D1: `Dim+Git.swift` (`DiffAlpha`, `GitLane`, `FileRow`, `ScopeChip`) cho Changes / diff / Files / palette; chi tiết mac-git-orca.md.
