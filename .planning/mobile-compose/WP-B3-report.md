# WP MC-B3 report: terminal UI (`feature/terminal/ui`)

Ngày 2026-12-15. Worktree `.claude/worktrees/mc-b3`, nhánh `wp/mc-b3`. Port 1:1 từ Flutter
`apps/mobile/lib/ui/terminal/{terminal_surface,terminal_pane,terminal_zoom,terminal_fonts,anchored_terminal,pane_header,
pane_notice,permission_bar,read_page,read_text,read_button,terminal_strips,input_bar,sticky_modifiers}.dart` (bỏ
`wp26_probe.dart`). Chưa commit.

## File

Main, `app/src/main/kotlin/dev/ccm/orrery/remote/`:

| File | Vai trò |
|---|---|
| `feature/terminal/api/TerminalActions.kt` | Interface hẹp `sendKeys(machineId, paneKey, keys, since)` / `sendMenuChoice(machineId, paneKey, sig, index)` |
| `feature/terminal/api/TerminalSession.kt` | Thêm `fun tail(): ByteArray` (mặc định rỗng) cho read page |
| `feature/terminal/domain/StickyMods.kt` | Ctrl / Alt off, once, locked; `take`, `apply`, `controlChar` (giống `sticky_modifiers.dart`) |
| `feature/terminal/domain/TerminalKeys.kt` | Mã phím: Esc, Tab, Shift+Tab `ESC[Z`, Enter `\r`, ^C, mũi tên (`ESC[A` / `ESC OA` khi app cursor, `ESC[1;mA` khi có modifier), Home / End / PgUp / PgDn / Delete; `paste` bọc bracketed paste |
| `feature/terminal/domain/TerminalZoom.kt` | Clamp / pinch / parse font, `fitFont` (giống `terminalFitFont`), `toSave`, `keysFit` (360 / 520 x scale) |
| `feature/terminal/domain/ReadText.kt` | `stripAnsi`, `cleanLines`, `reflowLines`, `ReadDoc` (max 2000 dòng, index dòng lỗi), `findLines`, `cyclePos` |
| `feature/terminal/domain/ImeDiff.kt` | Diff buffer IME ẩn thành byte: phần chung, số DEL, text chèn (`\n` thành `\r`); chờ khi đang composing |
| `feature/terminal/domain/ExtraKeys.kt` | Danh sách phím phụ + layout (độ rộng label, cắt danh sách cuộn, mũi tên cố định 44 dp) |
| `feature/terminal/domain/TerminalPaneInfo.kt` | `TerminalPaneInfo` (từ `ws` tabs / panes) + `TerminalPaneFacts` (tool, summary, toolSince, statusSince từ snapshot) |
| `feature/terminal/domain/PaneContext.kt` | Pane + facts + link + role; interface `TerminalFontPrefs` |
| `feature/terminal/data/RemoteTerminalActions.kt` | `TerminalActions` thật qua `RemoteSession.request` |
| `feature/terminal/data/PaneSource.kt` | Flow `PaneContext` từ `MachineStore.view` + `connection.states`; tail cache; `ViewPrefsFontPrefs` |
| `feature/terminal/di/TerminalModule.kt` | Thêm `panes`, `actions`, `scope` |
| `feature/terminal/di/TerminalEntries.kt` | Entry thật cho `TerminalRoute`; entry spike giữ nguyên, thêm danh sách "Live panes" để mở terminal thật khi debug |
| `feature/terminal/ui/TerminalPaneViewModel.kt` (234 dòng) | Mở / đổi / đóng session, input + sticky mods, typing claim 8 s, direct mode, queue, permission answer, read doc, font |
| `feature/terminal/ui/TerminalPaneScreen.kt` | Bố cục pane: header, `ConnectionBanner`, strip chưa gửi, permission bar, surface + nút Read + notice, khoá role, phím phụ, input bar, read page phủ lên |
| `feature/terminal/ui/TerminalSurface.kt` | Nền `well`, fit font theo cột desktop, pinch zoom, double tap bỏ font đã lưu, cuộn ngang khi font lớn hơn fit |
| `feature/terminal/ui/TerminalFonts.kt` | Typeface Cascadia + fallback Noto Sans Symbols 2 / Symbols + monospace (API 29+, `CustomFallbackBuilder`) |
| `feature/terminal/ui/DirectInput.kt` | Ô nhập ẩn cho chế độ gõ thẳng: IME + phím cứng (mũi tên, Esc, Tab, Ctrl+chữ) |
| `feature/terminal/ui/TerminalInput.kt` | `ExtraKeysRow`, `InputBar`, nút gửi |
| `feature/terminal/ui/TerminalBars.kt` | `PermissionBar`, `UnsentStrip`, `ReadButton`, `waitLabel` |
| `feature/terminal/ui/PaneHeader.kt` | Header full / compact, typer, subtitle tool + thời gian chạy |
| `feature/terminal/ui/ReadPage.kt` | Read page: search + đếm, prev / next, nhảy dòng lỗi (từ dưới lên), copy all, chọn text |
| `feature/terminal/ui/DebugPaneList.kt` | Danh sách pane terminal của máy đang chạy (chỉ trong màn spike debug) |
| `core/kit/KeyCap.kt` | Kit mới: `KeyCap` (Plain / Armed / Locked, toggle state cho a11y), `FloatingNotice` (nền đen 0.78, chữ trắng) |

Sửa feature terminal (B2): `ui/TerminalView.kt` (tham số `textSizePx`; vẽ thẳng khi canvas không hardware), `ui/TerminalViewState.kt`
(`painterFor` nhận cỡ chữ, khoá theo typeface), `ui/RowLayerCache.kt` (cờ `layered`), `ui/TerminalSpikeScreen.kt` (slot
`extra`), `data/PaneTerminal.kt` (`tail()`).

Res: `res/font/noto_sans_symbols_terminal.ttf`, `res/font/noto_sans_symbols2_terminal.ttf` (copy từ
`apps/mobile/assets/fonts`), `values{,-vi}/strings_terminal.xml` (2 key cho danh sách debug). Mọi chuỗi khác dùng lại
`strings_arb.xml`. `THIRD_PARTY_NOTICES.md` thêm mục Noto.

Test, `app/src/test/kotlin/dev/ccm/orrery/remote/`:
`feature/terminal/domain/ReadTextTest.kt` (23), `TerminalInputLogicTest.kt` (15), `TerminalPaneInfoTest.kt` (3),
`feature/terminal/ui/TerminalPaneViewModelTest.kt` (17), `TerminalPaneUiTest.kt` (17, Robolectric Compose),
`TerminalScreenshotTest.kt` (6 en + 1 vi), `KeystrokeLatencyTest.kt` (1), `TerminalFakes.kt`, `TerminalHarness.kt`,
`core/kit/KitKeysScreenshotTest.kt` (2).
Ảnh Roborazzi mới (`app/src/test/screenshots`): `terminal_pane_{light,dark}_en`, `terminal_pane_light_vi`,
`terminal_permission_light_en`, `terminal_read_light_en`, `terminal_keys_{light,dark}_en`, `kit_keys_{light,dark}_en`.

## Hành vi (giữ nguyên Flutter)

- Mở pane: attach khi pane là `term` và có `sessionId`; `sessionId` đổi thì đóng stream cũ, xoá màn, attach lại.
  Rời màn (ViewModel clear) thì `close()` trên `appScope`.
- Lỗi attach: `limit` hiện "Only 4 terminals...", mã khác qua bảng `err_*`. `pty.exit` có code thì "Session ended (code N)",
  không code thì "Lost the terminal..."; input bar tắt. Pane không phải terminal hiện notice, không attach.
- Input dòng: paste (bọc `ESC[200~ … ESC[201~` khi chương trình bật bracketed paste) rồi `\r`; xoá ô chỉ khi text không
  đổi trong lúc gửi. Mọi byte của chủ nhân gửi với `claim = true`. Role không phải `full` thì không gửi gì, hiện
  "Needs Full access" / "This phone is view only".
- Phím phụ: Esc, Tab, Ctrl, Alt, Shift+Tab, ^C cuộn ngang; 4 mũi tên + Enter cố định bên phải, luôn đủ 44 dp (test
  320 / 360 / 412 dp). Sticky Ctrl / Alt: off, once, locked; once dùng 1 lần cho chữ gõ hoặc phím phụ kế tiếp. Haptic
  khi bấm.
- Chế độ gõ thẳng (nút bàn phím): ô nhập ẩn giữ buffer chạy, gửi phần text đã commit; đang composing (gõ tiếng Việt
  Telex / VNI kiểu gạch chân) thì chờ commit. IME xoá + commit lại (Laban Key kiểu `aa` thành `â`) thành DEL + ký tự mới.
  Buffer reset về sentinel khi ngắn hơn 2 ký tự hoặc dài hơn 256.
- Typing claim: focus input / bật direct / bấm phím thì header hiện "You are typing", tắt sau 8 s nếu không ở direct.
- Permission bar: chỉ hiện khi rail `asked`; 4 nút Yes / Yes, always / No / Esc gửi `ws.keys` `approve` / `2` / `deny` /
  `esc` kèm `paneKey` và `since` = `statusSince` (ms). Chỉ gửi khi chủ nhân bấm, khi online và role `chat` trở lên.
  Lỗi lệnh hiện toast. Không bao giờ tự trả lời.
- Strip chưa gửi: "N characters not sent", Send chỉ khi online, Drop luôn được.
- Zoom: fit font theo cột desktop (1..18), pinch lên tới 28, không nhỏ hơn fit; thả tay thì lưu theo pane key (lưu
  null khi ≤ fit + 0.05); double tap xoá font đã lưu. Font to hơn fit thì cuộn ngang, không thì không có cuộn ngang.
  Không bao giờ gửi `pty.resize`.
- Read page: nguồn là tail của stream (hoặc tail cache khi chưa attach), cột desktop để nối dòng; search không phân biệt
  hoa thường, "1 of 2", prev / next vòng; nút lỗi nhảy dòng lỗi cuối trước rồi lùi; copy all + toast "Copied"; Back
  hoặc nút back hệ thống quay về terminal.
- Phím phụ ẩn khi màn thấp (dưới 520 dp x text scale, hoặc dưới 360 dp lúc đang gõ).

## Payload `TerminalActions` (cho MC-B5 chuyển lên `SessionCommands`)

- `ws.keys`: `{"paneKey": String, "keys": "approve" | "2" | "deny" | "esc", "since": Long ms}` (permission bar).
- `ws.menu`: `{"paneKey": String, "sig": String, "index": Int}` (đã định nghĩa, chưa có UI gọi trong terminal; giống
  `chat_controller.dart answer`).
- Hiện `RemoteTerminalActions` gọi thẳng `connection.session.request`; session null thì ném `RemoteCommandException("offline")`.
  MC-B5 thay implementation trong `TerminalModule.actions` bằng bản qua role gate / `SessionCommands`, UI không đổi.

## Số đo (cổng P-B: gõ < 16 ms)

`KeystrokeLatencyTest` (Robolectric, Skia native, máy Mac, terminal 120x40 đã nạp `fixture.ansi`): mỗi lần đo = bấm phím
(mods + encode + input) → echo → `TerminalModel.append` → `frame()` → vẽ lại dòng cursor bằng `RowPainter` lên bitmap.
400 lần, bỏ 100 lần đầu (JIT):

| Chỉ số | Kết quả |
|---|---|
| Phím đến dòng đã vẽ, p50 / p95 / max (2 lần chạy) | 0.032 đến 0.051 ms / 0.061 đến 0.154 ms / 0.283 đến 1.054 ms |
| Vẽ lại cả màn 40 dòng, p50 / p95 | 0.606 đến 0.680 ms / 0.679 đến 0.729 ms |

Chưa tính mạng và parse thread thật (đã đo ở B2: `frame()` p95 0.019 ms) và vsync. Trên máy debuggable spike đo gõ phím
p95 0.035 ms, vẽ cả màn p95 2.2 ms. Baseline profile: hoãn sang MC-H2 (cần module + Macrobenchmark, không rẻ).

## Emulator

`Medium_Phone_API_37.0` (con tự bật vì lúc chạy không có emulator nào, đã tắt khi xong), APK debug từ worktree,
`fake_gateway 47833` + `adb reverse`, `am start -e pairQr`:
- Pair "Fake Desktop" qua USB OK, Home hiện 1 pane.
- Developer tools, Terminal spike, "LIVE PANES, 1" hiện `claude pane1 s1`; mở `TerminalRoute` thật: header "claude", Idle,
  "View only", nút Read, phím phụ (mũi tên đủ 5), input bar.
- Input dòng "hello" + Send: read page hiện `replay` / `claim+echo:hello` + `claim+echo:` (Enter), nghĩa là byte đi với
  claim và echo về vẽ ra.
- Gõ thẳng: bàn phím Gboard hiện, header "You are typing"; gõ phím Gboard `l`, `s`, space, Enter ra đúng thứ tự.
  `input text "vi"` + `"ls"` + DEL + Enter ra `v i l s DEL CR`, không trùng (lần đầu bị trùng `vvi` do reset buffer quá
  sớm khi commit nhanh; đã đổi sang diff buffer chạy, có test).
- Không thấy crash trong logcat. Không chạy được gõ tiếng Việt thật: Gboard trên AVD chỉ có English (US), tải gói
  Vietnamese cần Play / mạng. Đường composing tiếng Việt được phủ bằng unit test (`ImeDiff` Telex, composing, emoji).
  Cần kiểm trên máy thật có Gboard Vietnamese hoặc Laban Key.
- Gateway đã tắt, `adb reverse` đã gỡ, emulator đã tắt. Không chụp ảnh QA (dùng UI tree); thư mục `.jin/qa/adhoc` của
  các lần chạy đã xoá.

## Khác Flutter

- Workspace chưa có model pane chung ở Kotlin (MC-B1 làm song song) nên terminal tự đọc pane từ `ws` qua
  `TerminalPaneInfo` (domain riêng). Khi B1 có `PaneInfo` ở `api` thì nên dùng chung, bỏ bản này.
- `ReconnectStrip` (chat, MC-B4b) chưa có: dùng `ConnectionBanner` của kit, không hiện latency.
- Danger rules trước khi gửi dòng (`confirmDanger`) là MC-B5: chưa chặn.
- Font zoom lưu trong `ViewPrefs.termFonts` (file view prefs, max 200 pane, bỏ pane cũ nhất) thay cho secure KV
  `term.font.v1.<pane>`; không migrate font cũ từ Flutter.
- Đếm kết quả search hiện dưới ô search (Flutter là suffix trong ô).
- Ô input dùng `OrreryTextField` (bo `control` 8 dp) thay cho viên thuốc bo 24 dp; thêm tham số `maxLines` (4).
- Header: swipe ngang dùng `draggable` + vận tốc > 200 như Flutter; long press mở actions khi có `onActions`.
- Nút Read và permission bar dùng `testTag` giống `ValueKey` Flutter (`read-open`, `answer-approve`, `key-esc`...).
- Phím cứng trong chế độ dòng (Flutter `hardwareKeyboardOnly`) chưa nối; chỉ chế độ gõ thẳng nhận phím cứng.
- `TerminalView` vẽ thẳng (không qua `GraphicsLayer`) khi canvas không hardware accelerated (Robolectric / software).

## Bug tìm thấy khi làm

- Canvas terminal có width 0 trong layout surface (chỉ `fillMaxHeight`), màn trống. Roborazzi bắt được (dải giữa ảnh
  chỉ 1 màu), đã sửa thành `fillMaxSize`.
- Gõ nhanh ở chế độ gõ thẳng bị lặp ký tự (xem mục Emulator), đã sửa.

## Test

- Lệnh đủ `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug`:
  BUILD SUCCESSFUL, 503 test, 0 fail (gồm Konsist `LayerRulesTest`, `DesignSystemRulesTest`, `StringsParityTest`).
  79 test mới của WP này + 2 ảnh kit.
- Port đủ case Flutter: `read_text_test` (23), phần UI của `terminal_pane_test`, `terminal_u2_test`, `terminal_fit_test`
  (key bar 3 độ rộng, scroll keys, pinch lưu / không nhỏ hơn fit / double tap, read mode, ReadPage search / no match /
  error / copy / empty, permission bar, queued, exit, limit, non-terminal, role). `terminal_glyphs_test` (đo glyph xterm)
  không port: renderer khác, fallback font kiểm bằng ảnh.
- Ảnh Roborazzi chưa xem bằng mắt (hết hạn mức xem ảnh của phiên); đã kiểm bằng script: vùng terminal có 400 đến 870 màu
  mỗi dải, không trống. Lead nên xem 9 ảnh mới.

## File chung đã sửa (lead nối khi merge)

1. `core/nav/AppNav.kt`: `terminalEntries()` thành `terminalEntries(graph, navigator)`. Khi merge với B1, bỏ placeholder
   `TerminalRoute` trong `feature/workspace/di/RoutePlaceholders.kt`.
2. `core/prefs/ViewPrefs.kt`: trường `termFonts: Map<String, Float>`, JSON `termFonts`, `MAX_TERM_FONTS = 200`.
3. `core/prefs/ViewPrefsRepository.kt`: `setTerminalFont(paneKey, font?)`.
4. `core/kit/OrreryTextField.kt`: tham số `maxLines` (mặc định không giới hạn, không đổi hành vi cũ).
5. File kit mới `core/kit/KeyCap.kt`.
6. `THIRD_PARTY_NOTICES.md`: mục Noto Sans Symbols.
7. Không sửa `remote/**`, `core/di/AppGraph.kt`, Room schema, Gradle.

## Việc tiếp

- MC-B5: chuyển `TerminalActions` lên role gate / `SessionCommands`, thêm danger rules cho input dòng.
- MC-B1: thay `TerminalPaneInfo` bằng `PaneInfo` ở api, truyền `compactHeader`, `onActions`, `onSwipe`, `showInput` vào
  `TerminalPaneContent`.
- Kiểm gõ tiếng Việt (Gboard Vietnamese, Laban Key Telex / VNI) trên máy thật.
- MC-G3: phím phụ v2 dựa trên `ExtraKey` / `ExtraKeysLayout`.
- MC-H2: baseline profile + Macrobenchmark gõ phím trên máy thật.
