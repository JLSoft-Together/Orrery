# MAC-ORCA-A report: token Orca, titlebar 36, khung thẻ, status bar (app mac)

Ngày 20/12/2026. Gói A của `MAC-ORCA-GAP.md` mục 3 (bảng mục 1, 2, 3, 4, 14, 35). Mục 1 (theme neutral) và 2 (Geist) đã xong ở commit 679dd0fd, gói này không làm lại. Chưa commit.

Đường dẫn Swift tính từ `apps/mac/Sources/`.

## 1. Đã làm theo từng mục

| Mục | Việc | File:dòng |
|---|---|---|
| token | Namespace mới `Dim` gom số đo Orca theo vùng, khớp `apps/win/src/ui/tokens/{shell,parts}.rs` | `OrreryUI/Theme/Dim+Shell.swift:3` (`enum Dim`), `OrreryUI/Theme/Dim+Parts.swift:3` |
| token | `Space.pad` 16, `Space.padLg` 20 (bậc 16, 20 còn thiếu) | `OrreryUI/Theme/Tokens.swift:16-17` |
| token | `TypeStyle` thêm `tiny` 10, `tinyStrong` 10/500, `captionStrong` 11/600, `bodyLarge` 14, `bodyLargeStrong` 14/500, `heading` 18/600, `pageTitle` 24/600 | `OrreryUI/Theme/Tokens.swift:144,156-162` |
| 14 | `Size.statusBar` = `Dim.StatusBar.height` 24 (trước 28); các chỗ khác của `Size` / `Radius` giữ nguyên số | `OrreryUI/Theme/Tokens.swift:34` |
| 3 | Bỏ `NSToolbar` (`AppShell/TitleToolbar.swift` xoá). Titlebar native không toolbar cao 32 (đo trên macOS 27: không toolbar 32, `unifiedCompact` 40, `unified` 52), `measureChrome` nâng lên `Size.titleBar` 36. Vẫn `fullSizeContentView` + `titlebarAppearsTransparent` + đèn giao thông native | `AppShell/AppController.swift:245` (`toolbar: nil`), `:322`; `AppShell/Windows/MainWindowController.swift` không đổi |
| 3 | `TitleBarView` tách file: nền `.chrome`, bỏ vạch dưới, tiêu đề giữa, 2 nút gợi ý (Lệnh, Nhảy tới) chuyển từ toolbar vào bên phải | `Router/Shell/TitleBarView.swift:4-28`, gọi ở `Router/RootView.swift:27` |
| 3 | Kéo cửa sổ + double-click trên cả dải 36: `WindowDragArea` (`performDrag`; double-click theo cài đặt hệ thống `AppleActionOnDoubleClick`: phóng to / thu nhỏ / không làm gì) | `OrreryUI/Kit/WindowDragArea.swift:4-46` |
| 4 | Nền gốc `.chrome` (khung xám). Nội dung chính là thẻ: canvas + sao, bo 8, viền 1 `line`, đệm phải 6; focus mode (ẩn rail + status bar) đệm thêm trái và dưới 6. Bỏ hairline phải của rail (viền thẻ thay). Compact view giữ nền canvas + sao | `OrreryUI/Kit/ShellCard.swift:3-33`, `Router/RootView.swift:28-36,90` |
| 14 | Status bar h24, px14, cách 16; cụm 2 quota cách 12; chữ quota 11 (`.caption`); thanh quota 48 qua `Dim.StatusBar.quotaMeterWidth`; bỏ hairline trên (viền thẻ thay) | `Router/StatusBarView.swift:12-16,30-32`, `Router/Shell/QuotaPopover.swift:31-45` |
| 35 | Core giữ 80 / 150 / 220 / 320 (SPEC-12: giữ token, chỉnh từng chỗ nếu lệch > 40ms). Thêm `Dim.Timing` ms theo chỗ: 100 / 120 / 140 / 150 / 180 / 200 / 300, trễ chia 200, tooltip 600, skeleton 1450, `seconds(_:)`. Gói B / C / D dùng khi đổi từng chỗ | `OrreryUI/Theme/Dim+Shell.swift:6-20` |

## 2. Danh sách hằng mới cho gói B / C / D

Đơn vị pt; `Double` là tỉ lệ / opacity; `...Ms` là mili giây.

- `Dim.Timing`: windowButtonMs 100, splitMs 120, unfocusedMs 140, colorMs 150, unfoldMs 180, fadeMs 200, sheetEnterMs 300, sheetExitMs 200, splitDelayMs 200, tooltipDelayMs 600, skeletonMs 1450, `seconds(ms)`.
- `Dim.Frame`: pad 6, cardRadius 8, cardLine 1, titleBar 36, windowButtonWidth 46, windowButtonHeight 36, foldPadX 8, foldPadY 4, foldRadius 4, foldDisabled .45, nameText 12, nameHeight 24.
- `Dim.AppRail`: width 40, button 28, buttonRadius 8, icon 15, gap 14, padTop 8, padBottom 4, idle .8, hover .06, active .1, lineInset 10, tipGap 6, peekWidth 48, peekRadius 14.
- `Dim.Rail`: width 280, min 220, max 500, navPadX 8, navPadY 6, navGap 8, navIcon 16, navIdle .6, navHover .08, groupHeight 32, groupPadX 8, groupInk .8, projectRow 28, projectGap 6, projectIcon 16, projectIconRadius 4, hostRow 32, hostRadius 8, indent 10, basePad 10, cardMargin 4, cardRadius 10, cardPadRight 6, cardPadY 6, cardPadYSolo 8, cardTitleText 13, cardMetaText 11, cardNoteText 10, statusSlot 20, statusIcon 13, agentRow 24, agentPadX 4, agentRadius 6, agentGap 4, footPadX 8, footPadY 6, scrollLane 8.
- `Dim.Tint` (tint chọn / hover): hoverLight .045, hoverDark .055, selectedLight .075, selectedDark .09, tabHoverLight .05, tabHoverDark .06, menuHoverLight .08, menuHoverDark .14, disabled .5; hàm `hover(dark:)`, `selected(dark:)`, `tabHover(dark:)`, `menuHover(dark:)`.
- `Dim.AgentMark`: box 10, boxLarge 12, stroke 1.5, strokeLarge 1.75, track .25, steps 12, done .75, idle .6, idleStroke 1, errorDot 6, errorDotLarge 8.
- `Dim.Tabs`: stripHeight 36, stripPad 6, stripGap 6, height 26, radius 8, padX 8, text 12, line 16, min 88, max 220, unfocusedInk .82, dropLine 2, close 16, closeRadius 6, closeIcon 12, add 26, addIcon 14, dividerInset 6, fadeEdge 24, scrollHeight 3, scrollHeightHover 4.
- `Dim.Panes`: splitLine 1, splitHit 7, splitHoverWidth 10, splitHoverRadius 4, splitHoverFill .06, splitDragFill .14, splitMark 2, termSplit 3, unfocused .9.
- `Dim.PaneHead`: height 24, padLeft 4, padRight 8, text 11, badgeHeight 16, badgePadX 6, badgeText 10, renameFill .04, termPad 4.
- `Dim.StatusBar`: height 24, padX 14, gap 16, text 12, quotaText 11, quotaGap 12, quotaMeterWidth 48, quotaMeterHeight 6, button 20, buttonRadius 4, detailWidth 440.
- `Dim.SideRight`: width 350, min 220, stripWidth 40, headHeight 36, headText 11, tab 28, tabRadius 8, tabIcon 14, tabText 12, tabPadX 8, tabGap 6, dot 7, dotLine 1, mainMin 320.
- `Dim.Changes`: barPadX 12, barPadTop 6, barPadBottom 4, barButton 28, barIcon 14, scopeHeight 34, scopePadX 12, groupPadTop 12, groupHeight 24, groupInk .7, groupIcon 14, row 24, rowPadY 4, rowPadRight 12, rowGap 4, rowText 12, rowIcon 14, dirText 11, markWidth 16, markText 10, indent 12, fileIndent 20, dirIndent 8, hover .4, selected .6, commitMinHeight 56, commitRadius 8, commitPadX 8, commitPadY 6, commitMarginX 12, commitMarginBottom 8, emptyPadX 16, emptyPadY 24.
- `Dim.DiffTint` (3 mức diff, sáng / tối): added .13 / .16, removed .11 / .18, addedGutter .26 / .30, removedGutter .22 / .32, word .15 / .20; noteSelect .38, noteGutter .26, noteBar 3, noteCardMax 420.
- `Dim.GitLog`: row 24, lane 11, curve 5, stroke 1.5, node 3.5, head 6.5, headDot 1.5, merge 4.5, mergeHole 2, colors 5, filePadY 4, filePadLeft 36, filePadRight 12, fileText 12, fileIcon 14, statText 11, fileFill .2, menuWidth 224.
- `Dim.Files`: barHeight 28, barPadX 8, barGap 6, barIcon 12, row 26, rowRadius 6, rowPadX 8, rowGap 4, rowText 12, rowIcon 12, markText 10, findFileRow 24, findHitRow 28, findLineRow 20, loading 16, noteText 11, headMinHeight 32, headPadX 14, headPadY 3, selectedDark .7.
- `Dim.Button`: radius 8, gap 8, icon 16, text 14, textSmall 12, lg 36 / lgPadX 16, md 32 / mdPadX 12, sm 28 / smPadX 10, xs 24 / xsPadX 8, primaryHover .9, secondaryHover .8, dangerDark .6, disabled .5, ring 3, ringAlpha .5.
- `Dim.Field` (input): height 36, heightSmall 28, padX 12, text 14, textSmall 12, radius 8, line 1, fillDark .3, areaMin 64, selectLg 36, selectMd 32, selectSm 28, selectRowPadY 6.
- `Dim.Toggle`: width 36, height 20, knob 14, widthSmall 24, heightSmall 14, knobSmall 10, off .3, check 16, checkRadius 4, radio 16, sliderKnob 16.
- `Dim.Segmented`: height 28, pad 2, cell 24, radius 10. `Dim.Badge`: padX 8, padY 2, text 12, textSmall 11.
- `Dim.Keycap`: height 20, minWidth 24, padX 6, text 12, radius 4, textSmall 11, padXSmall 4.
- `Dim.Menu`: radius 12, pad 6, minWidth 176, gap 4, row 26, rowText 13, rowLine 16, rowPadX 10, rowRadius 8, icon 15, iconStroke 1.5, disabled .4, labelText 11, ruleInset 6.
- `Dim.Dialog`: radius 10, pad 20, gap 12, sm 420, md 480, lg 520, xl 680, titleText 15, noteText 13, button 32, close 16, closeInset 16, scrim .55, scaleFrom .95, errorText 13.
- `Dim.Sheet`: maxWidth 560. `Dim.Tip`: text 12, padX 12, padY 6, radius 8, arrow 10 (trễ ở `Dim.Timing.tooltipDelayMs`).
- `Dim.Toast`: width 416, radius 10, margin 16, padY 14, padX 16, icon 16, button 32, close 24.
- `Dim.PaletteBox` (tên tránh trùng struct màu `Palette`): width 660, top .2, radius 14, field 48, fieldIcon 20, listMax 400, listMaxMain 600, rowPadX 8, rowPadY 12, rowText 14, itemRadius 10, itemPadX 12, itemPadY 10, itemGap 12, ringLight .19, ringDark .16, chip 24, chipText 11, chipRadius 6, chipPadX 6, footPadY 10, footText 10, emptyPadY 24, skeleton .07.
- `Dim.Card`: radius 14, line .5. `Dim.Scrollbar`: lane 12, thumb 6, thumbMin 28, editorLane 14, idle .28, hover .48, drag .36.
- `Dim.Empty`: ring 48, icon 24, titleText 14, noteText 12, noteMax 384, gap 12.
- `Dim.CodeView`: row 19 (diff / code; `Size.codeRow` 18 vẫn giữ, gói D chuyển), text 14. `Dim.Terminal`: fontSize 14, lineHeight 1.0, pad 4.
- `Dim.Chat`: column 736, margin 12, marginWide 16, wideFrom 640, text 14, line 1.625, rowGap 16, userMax .8, userRadius 14, userPadX 14, userPadY 10, userAction 24, toolMin 26, toolRadius 8, toolIcon 14, toolGap 6, outputMax 256, outputRadius 10, outputPad 8, runMin 24, diffMin 26, diffMax 288, diffIndent 24, thinkMin 24, thinkMax 320, thinkIndent 22, cardRadius 14, cardPad 12.
- `Dim.Composer`: dockPadTop 8, dockPadBottom 16, radius 14, pad 6, text 14, fieldPadX 8, fieldPadY 4, fieldMin 48, maxLines 8, gap 8, icon 16, stop 14, pickRadius 10, pickPad 4, pickRow 32, pickRowRadius 8.
- `Dim.Question`: radius 14, line .28, headMin 36, headFill .09, optionRadius 10, optionPadX 12, optionPadY 10, optionGap 10, optionFill .05, optionHover .08, optionRing 1.5, number 22, confirm 32, confirmMinWidth 92.
- `Dim.SettingsPage`: navWidth 256, navHead 48, navRow 32, navRadius 8, navPadX 12, navGroupGap 20, search 32, crumb 48, column 720, columnMargin 32, groupGap 40, cardRadius 14, cardPadX 20, rowMin 44, rowPadY 9, select 28, slide 8.
- Khung dùng lại: `.shellCard(railShown:statusShown:)`, `ShellCardInsets.make`, `WindowDragArea`, `TitleDoubleClick.action(_:)`.

## 3. Test

Repo chính không build được lúc chạy vì phiên khác đang làm MAC-P7.19 (diff notes: `OrreryBridge/Git/DiffNotesCore.swift` cần `gitDiffNotesLimits`, `DiffNoteDto` chưa có trong `OrreryCore.xcframework`; core đang được phiên đó sửa nên con không dựng lại core). Con build ở bản sao cô lập (`apps/mac` của repo, file của MAC-P7.19 trả về HEAD, xcframework dùng chung qua symlink), rồi xoá bản sao.

- `swift build --build-tests -j 4`: Build complete (81.6s).
- `swift test --skip-build --filter <target>` (serial, không `--parallel`):
  - AppShellTests: 145 test, 0 lỗi (có `WindowLifecycleTests.testTitlebarFitsInThirtySixWithNativeLights` mới).
  - OrreryUITests: 212 test, 0 lỗi (có `DimTokenTests` 11 test mới: số đo, tint, timing, bậc chữ, `ShellCardInsets`, `TitleDoubleClick`, `DragView`).
  - OrreryUISnapshotTests: 28 test, 0 lỗi.
  - SceneSnapshotTests: 13 test, 0 lỗi.
- `npm run qa -- --no-cargo --no-native`: 4/6 pass; 2 FAIL là quét cả repo (`lint-ui-strings scan`, `lint-feedback scan`), toàn file có sẵn (win, FeatureGit, FeatureRun, FooterChips...), không file nào của gói này. Bỏ cargo vì `ffi-swift` đang do phiên khác sửa; bỏ native vì repo chính chưa build được (lý do trên).
- `node scripts/mac-arch-check.mjs`: 28 vi phạm có sẵn, không file nào của gói này.
- `node scripts/index-check.mjs`: xem mục 5.

## 4. Baseline chờ duyệt

Không có. Snapshot hiện có không vẽ `RootView`, `TitleBarView`, `StatusBarView`; số đo cũ của `Size` / `Radius` giữ nguyên nên không baseline nào lệch.

## 5. Việc treo, rủi ro

- Chưa chạy app thật, chưa nhìn bằng mắt. Chủ nhân build mac (`xcodegen generate` rồi `xcodebuild`) và xem: kéo cửa sổ ở cả dải 36, double-click phóng to, fullscreen vào / ra, 2 nút gợi ý bên phải bấm được.
- Đèn giao thông giữ đúng chỗ native (tâm y 16 trong dải 36, lệch 2 so với giữa). Không dời nút vì AppKit đặt lại vị trí khi resize / fullscreen; cần dời thì làm gói riêng.
- Nút cửa sổ 46×36 kiểu Orca (bảng gap mục 3): không làm trên mac, giữ đèn giao thông theo yêu cầu gói.
- Nội dung trong thẻ vẫn đệm 8 (`Space.md`) như cũ; pane bên trong còn bo 12 (`PaneChrome`, gói C). Header pane, tab, rail 280... là việc gói B / C / D dùng `Dim`.
- `Size.codeRow` 18, `Size.tabMax` 210, `Radius.dialog` 18, `Size.toast` 360, `Size.palette` 560... giữ số cũ; gói nào chuyển chỗ dùng sang `Dim` thì sinh baseline mới ở gói đó.
- `index-check`: `mac-git-diff.md` báo thiếu `MAC-P7.19-report.md` (phiên khác).
- Văn bản xcstrings: không thêm chuỗi (dùng lại `title.commands`, `title.jump`).

## 6. File đổi

- Sửa: `apps/mac/Sources/OrreryUI/Theme/Tokens.swift`, `apps/mac/Sources/AppShell/AppController.swift`, `apps/mac/Sources/Router/RootView.swift`, `apps/mac/Sources/Router/StatusBarView.swift`, `apps/mac/Sources/Router/Shell/QuotaPopover.swift`, `apps/mac/Tests/AppShellTests/WindowLifecycleTests.swift`.
- Mới: `apps/mac/Sources/OrreryUI/Theme/Dim+Shell.swift`, `apps/mac/Sources/OrreryUI/Theme/Dim+Parts.swift`, `apps/mac/Sources/OrreryUI/Kit/ShellCard.swift`, `apps/mac/Sources/OrreryUI/Kit/WindowDragArea.swift`, `apps/mac/Sources/Router/Shell/TitleBarView.swift`, `apps/mac/Tests/OrreryUITests/DimTokenTests.swift`.
- Xoá: `apps/mac/Sources/AppShell/TitleToolbar.swift`.
- Index: `.code_index/mac-dim.md` (mới), `mac-kit.md`, `mac-windows.md`, `mac.md`, `README.md`, `_meta.md` (3 dòng cũ nhất chuyển sang `archive/_meta-2026-12.md` để dưới 8 KB).
