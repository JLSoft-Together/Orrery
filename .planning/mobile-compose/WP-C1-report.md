# WP MC-C1 report: feature/viewers (explorer, file, code view)

Ngày 2026-12-15. Worktree `.claude/worktrees/mc-c1`, nhánh `wp/mc-c1`. Chưa commit.

Trạng thái: xong. `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh, 930 test toàn app, 0 fail (WP này: 146 test gồm 6 shot viewers + 2 shot kit syntax). Emulator: pair qua fake_gateway, explorer + file + sửa + lưu chạy được (xem cuối).

## File

Main, `app/src/main/kotlin/dev/ccm/orrery/remote/feature/viewers/`:

| Lớp | File | Vai trò |
|---|---|---|
| api | `ViewerRoutes.kt` | `ExplorerRoute(machineId, root)`, `FileRoute(machineId, root, path, line?)`, `ViewerMenuRoute(machineId, root)`, `relativeFileRoute(machineId, root, relPath)` (nối root + path tương đối cho feature khác) |
| domain | `ViewerModels.kt` | `DirEntry` (sort thư mục trước, tên không phân biệt hoa thường), `FileView` / `FileKind`, `ChangeEntry` / `ChangesStatus` (C2 dùng lại), `FileList`, `joinPath`, `normPath`, `samePath`, `baseName`, `sizeText`, `changedUnder`, `mtimeJson` (giữ số nguyên khi `base` gửi lại) |
| domain | `ViewerReply.kt` | `ViewerFailure(code, detail, fromData)`, `ViewerReply` (Done / Pending / Cancelled), `parseViewerReply` (đúng logic `ViewerApi.call` của Flutter) |
| domain | `Fuzzy.kt` | `fuzzyScore`, `fuzzyFilter` (copy công thức Flutter) |
| domain | `ExplorerModel.kt` | `visibleRows` (có chống vòng lặp), `gitMarks` (mark file + chấm dir bẩn), `fileGlyph`, `fileTarget` |
| domain | `Highlight.kt`, `HighlightScan.kt`, `HighlightLangs.kt`, `HighlightMarkup.kt` | tokenizer nhẹ: `TokenClass` (Plain, Comment, Keyword, Str, Number, Type, Attr, Meta), 1 engine cấu hình theo `LangSpec` + scanner XML + Markdown |
| domain | `CodeText.kt` | `CodeText` (dòng token + dòng lowercase + dòng dài nhất, `hits(query)`), `cycle`, `scrollTarget` |
| domain | `AsyncLoader.kt` | `AsyncLoader` / `AsyncState`: load, timeout 12s -> lỗi `timeout`, reload theo event có debounce 350 ms, giữ data cũ khi lỗi, `autoStart=false` + `ensure()` |
| domain | `ViewerMenu.kt` | `ViewerTool` (Explorer, Changes, Log, Checklist cap `checklist`, Run, TestDev cap `qadev`), `viewerTools(hasCap, routed)` |
| data | `ViewerApi.kt` | `call` (qua `MachineCommands` dùng chung, không thêm lớp lệnh thứ 2), `map`, `watch` / `unwatch` đếm tham chiếu theo `kind|root`, phát lại watch khi event `hello` |
| data | `ViewerSource.kt` | `ViewerSource` (`api(machineId)`, `view(machineId)`), `RemoteViewerSource` (cache `ViewerApi` mỗi máy) |
| di | `ViewersModule.kt`, `ViewersEntries.kt` | module + `viewersEntries(graph, navigator, tools)`; `tools: Map<ViewerTool, (machineId, root) -> NavKey>` mặc định chỉ Explorer, C2-C4 thêm Changes / Log / Run |
| ui | `AsyncPanel.kt` | shimmer đúng cỡ (`SkeletonLines`), lỗi chưa có data -> kit `ErrorState` + Retry tại chỗ, lỗi sau khi có data -> `NoticeCard` + Retry, thanh shimmer 2dp khi đang reload |
| ui | `ExplorerViewModel.kt`, `ExplorerScreen.kt`, `ExplorerRow.kt` | cây lazy, git marks, tìm fuzzy, pull-to-refresh, watch fs + git |
| ui | `FileViewModel.kt`, `FileScreen.kt`, `FileParts.kt` | đọc, sửa, lưu, banner xung đột, footer, chặn rời khi chưa lưu |
| ui | `CodeView.kt` | `LazyColumn` ảo hoá, gutter số dòng, token mono, tìm trong file |
| ui | `ViewerMenuScreen.kt` | menu công cụ viewer (route, không phải sheet) |
| ui | `ViewerText.kt`, `ViewerActions.kt` | map lỗi -> `UiText`; `ViewerActions` (port `viewerAction` + `reloadAfterConfirm`, gate role qua `RoleNeed`) |

Theme: `core/theme/OrreryColors.kt` thêm 7 token `synComment, synKeyword, synString, synNumber, synType, synAttr, synMeta` (Light + Dark). Màu lấy từ `CodeColors(true)` của Flutter (Flutter dùng palette tối trên nền `well` ở cả hai theme; `well` vẫn tối ở light nên giữ cùng bảng màu, Dark chỉ sáng hơn chút ở comment).

Res: `values{,-vi}/strings_viewers.xml` 1 key (`v_err_detail`, ghép lỗi + detail). Mọi chuỗi khác dùng lại `strings_arb.xml`. `StringsParityTest` xanh.

Test mới (`app/src/test/kotlin/dev/ccm/orrery/remote/`):
- domain JUnit: `FuzzyTest` 6, `ViewerModelsTest` 13, `ViewerReplyTest` 6, `ExplorerModelTest` 7, `HighlightTest` 24, `CodeTextTest` 4, `AsyncLoaderTest` 7.
- data: `ViewerApiTest` 9.
- ViewModel (thời gian ảo): `ExplorerViewModelTest` 11, `FileViewModelTest` 19, `ViewerActionsTest` 6, `ViewerTextTest` 6.
- Robolectric Compose: `ViewerScreensTest` 16 (explorer mở rộng + mark + mở file, tìm fuzzy, không có kết quả, lỗi root retry tại chỗ, lỗi danh sách file retry, file hiện code + footer, too-large, lỗi đọc retry, sửa + lưu gửi `base`, nút Save tắt khi chưa đổi, xung đột giữ editor, role view khoá nút Edit, tìm trong file bước 1/3 -> 3/3, không có hit, mở tại dòng), `AsyncPanelTest` 2 (timeout -> Retry tại chỗ, lỗi sau data).
- Perf: `CodeViewPerfTest` 2.
- Roborazzi: `viewers_explorer_{light,dark}_en`, `viewers_explorer_light_vi`, `viewers_code_{light,dark}_en`, `viewers_code_light_vi`, `kit_syntax_{light,dark}_en`. Ảnh chưa xem bằng mắt (hook giới hạn ảnh), chỉ `verifyRoborazziDebug` so với ảnh vừa ghi; emulator đã kiểm bằng UI tree.
- Fake dùng chung: `feature/viewers/ViewerFakes.kt`, `feature/viewers/ui/ViewerHarness.kt`.

## Hành vi (giữ nguyên Flutter)

- Explorer: `fs.watch` + `git.watch` khi mở, `fs.unwatch` + `git.unwatch` khi rời. `fs.list {root, dir}` chỉ khi mở thư mục (lazy), đóng rồi mở lại không gọi lại. `git.status` -> mark `M/A/D/R/?/!` cạnh file, chấm vàng cho thư mục có file bẩn. Event `fs.changed` / `git.changed` đúng root -> debounce 400 ms -> nạp lại root + các thư mục đang mở + status (+ danh sách file nếu đang tìm). Pull-to-refresh cùng đường nạp. Hàng `outOfRoot` mờ, nghiêng, không bấm được.
- Tìm file: `fs.files {root}` nạp lần đầu bật tìm (hoặc khi đã stale), `fuzzyFilter` max 60, ghi chú "list is cut" khi `truncated`. Bỏ tìm thì xoá query.
- File: `fs.read {path}`, `kind` text mới hiện code; binary / image / too-large / missing / không UTF-8 hiện thông báo, không có nút Edit. Lỗi `limit` -> "too large for the phone". Event `fs.changed` có `paths` chứa file: đang đọc thì debounce 350 ms nạp lại; đang sửa thì hiện banner xung đột (trừ khi là lần lưu của chính mình trong 3 s).
- Sửa / lưu: `fs.write {path, text, base}` với `base` là `mtimeMs` đọc được (giữ dạng số nguyên, gateway test so `as_u64`). Pending confirm -> toast `v_wait_confirm`, giữ editor. `conflict` -> banner, giữ editor, "Copy my text" / "Reload, drop my edits". Lưu xong cập nhật `base` mới + tô lại. Chặn rời khi chưa lưu bằng `ConfirmDialog` (Keep editing / Discard), gồm cả nút Back hệ thống.
- Role: đọc không cần role. Edit / Save cần `Full` (nút Edit tắt + mô tả `role_need_full`; VM cũng chặn và toast `role_need_full` qua `roleNeedMessage`). `ViewerActions.run(need = RoleNeed.Full)` cho C2-C4 (stage, discard, commit...).
- Code view: `LazyColumn` key = số dòng, mỗi dòng cao cố định 20dp, gutter 48dp cùng cuộn ngang, 1 `Text` cho code (AnnotatedString cache theo `remember(line, colors)`), màu từ token `syn*`. Chiều ngang = gutter + (cột dài nhất, max 4000) x bề rộng ký tự đo bằng `TextMeasurer`. Tìm trong file: không phân biệt hoa thường, đếm "k/n", lên / xuống vòng, cuộn tới hit (`animateScrollToItem`), tô nền hit nhạt + hit hiện tại đậm. `FileRoute.line` cuộn tới và tô dòng đó.
- Async: shimmer đúng kích thước vùng, quá 12 s -> `ErrorState` + Retry tại chỗ, không spinner chặn màn.
- Tokenizer: Kotlin, Java, Dart, Swift, JS / TS, Rust, Go, C / C++ / ObjC, C#, Groovy / Gradle, Python, Ruby, Bash / Dockerfile / Makefile, SQL, JSON, YAML, TOML / INI / properties, CSS / SCSS, XML / HTML / SVG / Vue / plist, Markdown. Ngôn ngữ khác, hoặc file > 160000 ký tự (cùng ngưỡng Flutter) -> dòng thường.

## Số đo (JVM Robolectric, máy dev, KHÔNG phải thiết bị thật, không gồm raster GPU)

5000 dòng, `CodeViewPerfTest` + `HighlightTest`:

| Chỉ số | Có tô màu (88 KB) | Quá ngưỡng (216 KB, plain) |
|---|---|---|
| Tokenize cả file | 4.1 ms (0.0008 ms/dòng) | 1.3 ms |
| Dựng AnnotatedString 5000 dòng | 2.2 ms (0.0004 ms/dòng) | 0.7 ms |
| Composition + layout lần đầu (màn 360x800) | 33.8 ms | 16.2 ms |
| 60 lần nhảy 7 dòng: median | 3.5 ms (0.50 ms / dòng mới) | 2.0 ms (0.29 ms / dòng) |
| 60 lần nhảy: p95 | 7.9 ms | 3.4 ms |
| Nhảy tới dòng 4900 | 13.1 ms | 8.4 ms |

Tokenizer 5000 dòng / 141 KB: 5.1 ms warm; 200 dòng 0.5 ms. Chi phí layout mỗi dòng dưới 1 ms trong headless, đủ cho 60 fps nếu raster không phải nút cổ chai; cổng thiết bị thật vẫn cần JankStats ở MC-H.

## Khác Flutter

- Tokenizer tự viết thay `highlight` package (theo plan: "sau đổi sang `core-syntax` khi desktop P6 xong"). Phân lớp token ít hơn highlight.js: không có `built_in`, `variable`, `params`, `section` riêng; không nhận ra regex literal, chuỗi nội suy, heredoc, số có dấu mũ. Màu cố ý khớp bảng Flutter.
- Chiều ngang code view bị cap 4000 cột (Compose giới hạn kích thước constraint); dòng dài hơn bị cắt ở mép phải. Flutter không cap.
- `FileRoute` có thêm `root` (Flutter `FilePage(machineId, root, path)` cũng có root) và `line?`.
- Menu công cụ là route (`ViewerMenuRoute`) chứ không phải bottom sheet, vì nơi gọi (chat home) chỉ có callback. Chọn mục thì `navigator.replace` để Back về lại nơi gọi, như sheet đóng rồi push của Flutter. Mục chưa có route (Changes, Log, Checklist, Run, TestDev) bị ẩn đến khi WP tương ứng đăng ký vào `tools`.
- Lưu bị huỷ (reply `cancelled`): Flutter coi như đã lưu (đọc `map` rỗng); Kotlin toast "Cancelled." và giữ editor.
- Lỗi tải danh sách file khi tìm: Flutter nuốt lỗi và hiện "No matches"; Kotlin hiện lỗi + Retry tại chỗ (theo yêu cầu ErrorRetry).
- Hàng đang nạp thư mục dùng `PulseDot` thay spinner 14dp.
- Editor là `BasicTextField(state)` mono nền `well` (kit chưa có ô mono nhiều dòng). Không dùng Material widget khác ngoài kit + foundation.
- `visibleRows` chống vòng lặp (symlink / listing lặp): Flutter sẽ tràn stack; đã gặp khi chạy emulator với fake_gateway (nó trả cùng danh sách cho mọi `dir`).
- Chưa làm: tooltip cho nút Edit khi thiếu role (dùng content description), selection / copy từng dòng code (Flutter cũng không có).

## Hunk trong file dùng chung (lead cần biết khi merge)

1. `core/theme/OrreryColors.kt`: thêm 7 tham số `syn*` vào constructor và vào `Light`, `Dark`.
2. `core/di/AppGraph.kt`: import `ViewersModule`; sau dòng `queue` thêm `val viewers: ViewersModule by lazy { ViewersModule(host, appScope) }`.
3. `core/nav/AppNav.kt`: import `viewersEntries`; trong `entryProvider` sau `queueEntries(graph, navigator)` thêm `viewersEntries(graph, navigator)`.
4. `feature/chat/di/ChatEntries.kt` (2 hunk, import `ViewerMenuRoute`, `relativeFileRoute`):
   - `ChatNav(...)` thêm `onOpenFile = { card, file -> navigator.go(relativeFileRoute(route.machineId, card.root, file.path)) }`. Flutter mở trang diff (`DiffPage` `git.diff`) chứ không phải file; MC-C2 đổi sang route diff, hiện tại mở file để thẻ Files bấm được. Hàng `outside` vẫn không bấm.
   - `ChatHomeNav(more = MoreActions(onWorkspace = ..., onTools = { root -> navigator.go(ViewerMenuRoute(route.machineId, root)) }))`: hàng Tools trong sheet More của chat home hiện khi có root.
   - Conflict dự kiến với MC-B4b (cùng sửa `ChatEntries.kt`): chỉ 2 chỗ trên.
5. Không sửa `feature/workspace/**`, `feature/terminal/**`, `remote/command/**`.

Chưa nối (ghi để lead / WP khác):
- Header terminal / `TabPage` (Flutter `tab_page.dart` nút `viewer-menu` mở `showViewerMenu(cwd ?? tab.project)`): `TerminalPaneInfo` chưa có `cwd` / `project` và chưa có `TabPage` nên không nối được mà không đụng nhiều file terminal. Chỉ cần thêm nút gọi `navigator.go(ViewerMenuRoute(machineId, cwd))` khi có chỗ.
- Header chat (Flutter `chat_sheets.dart` mục `tools`): MC-B4b.
- Workspace pane actions: Flutter không có mục viewer ở đây.

## Emulator

AVD `Medium_Phone_API_37.0` (không có emulator đang chạy nên con bật headless rồi đã kill). `fake_gateway 47311 600` (có viewer module) + `adb reverse tcp:47311 tcp:47311`, `am start ... -e pairQr`, xoá data app trước (lần đầu máy còn máy cũ cùng id nên "Secure handshake failed"), bấm Pair: kết nối LAN, workspace hiện. Chưa có đường UI tới viewer (chat home chưa nối ở `HomeEntries`, terminal chưa có header tools), nên tạm đổi start route của `AppNav` sang `ViewerMenuRoute` để kiểm, đã trả lại đúng như cũ (`diff` giống bản gốc). Kiểm bằng `qa-do ui`:

- Menu: chỉ hiện "Explorer" (đúng thiết kế).
- Explorer: `lib`, `main.dart` + mark `M` (từ `git.status`). Mở `lib` ra danh sách con. Gặp bug thật: gateway trả cùng danh sách cho mọi thư mục nên `lib` lồng chính nó -> `StackOverflowError` ở `visibleRows`; đã sửa (chống vòng lặp + key `depth:path`), thêm test `cyclicListingDoesNotRecurseForever`, chạy lại không crash.
- File: tiêu đề `main.dart`, path `/work/demo/main.dart`, ô "Find in file", dòng 1 `void main() {}`, footer "dart, 2 lines, read only", chip "Saved".
- Sửa: Edit -> footer "editing", gõ "x" -> chip "Unsaved", Save -> gateway nhận `fs.write` với `base` đúng, toast "Saved", dòng 2 `x`.
- Tìm file: gateway không có `fs.files` nên hiện "Something went wrong / Not found..." + nút Retry tại chỗ (đúng đường lỗi).

Đã dọn: dừng gateway, `adb reverse --remove`, xoá `.jin/qa/adhoc/*` và ảnh lỗi `_fail-step*.png`, kill emulator, xoá log tạm trong `/tmp`. Không có ảnh con tự chụp nào còn lại.

## Ghi chú / đề xuất

- `ViewerTool` + `tools` map trong `viewersEntries` là điểm nối cho C2-C4: mỗi WP thêm `ViewerTool.X to { machineId, root -> XRoute(...) }`.
- `ChangesStatus` / `ChangeEntry` đã nằm ở `domain` (explorer dùng cho marks), C2 dùng thẳng.
- `ViewerActions` đã port nhưng chưa có người gọi trong WP này (chỉ có test); C2-C4 dùng.
- Đề xuất jin-library: tokenizer nhẹ `Highlight*` (domain thuần Kotlin, không Android) -> `android/syntax-highlight-lite`.
