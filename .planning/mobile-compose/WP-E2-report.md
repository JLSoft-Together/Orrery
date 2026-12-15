# WP MC-E2 report: feature/pipeline + feature/machinestate

Trạng thái: code + test xong. `cd apps/android && ./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh, 859 test toàn app, 0 fail. Chưa commit.

## File

Dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`:

Dùng chung (mới):
- `remote/store/CleanText.kt`: `JsonElement?.cleanText(max)` (control char thành space, trim, cắt theo codepoint) và `cleanCount(max)` (port `_text` / `_count` của Flutter).
- `remote/command/RemoteFetch.kt`: `JsonFetch` + `RemoteFetch` (link Ready thì gọi ngay, không thì `host.peek` + `onFresh`, không có thì `offline`), `JsonObject.replyData()`. Cả 2 feature dùng chung, port `fetchPipeline` / `_obtain`.

`feature/pipeline/`:
- `api/PipelineRoute.kt`.
- `domain/`: `PipelineModel.kt` (parse, giới hạn 6 project / 6 pipeline / 60 phase / 40 WP, text max 200), `PipelineCards.kt` (`buildCards`: cột Waiting / Running / Todo / Done, Waiting xếp failed rồi gate rồi còn lại, sau đó project, id; merge điền sẵn), `PipelinePane.kt` (`findPane` trên workspace JSON, `mergeFields`).
- `data/PipelineSource.kt` (`PipelineSource`, `RemotePipelineSource`).
- `ui/`: `PipelineViewModel` (~150 dòng), `PipelineScreen` (+ `PipelineBodyView`, skeleton, summary, board), `PipelineCardView`.
- `di/`: `PipelineModule`, `PipelineEntries`.

`feature/machinestate/`:
- `api/MachineStateRoute.kt` (data object).
- `domain/`: `MachineStateModel.kt` (max 6 project, agents max 16, handoff regex `HANDOFF...md`, `handoffTargets`, `paneTitles`, `handoffFields`, `canHandoffRole`), `StateElapsed.kt`.
- `data/MachineStateSource.kt` (`StateMachine`, `StateFeed`, source gồm `machines` không revoked, `feeds` mọi máy, `commands`, `fetchState`).
- `ui/`: `MachineStateViewModel` (~175 dòng), `MachineStateUi`, `MachineStateScreen` (+ `MachineStatesBody`, `HandoffPicker`), `MachineStateCard`, `ProjectParts` (skeleton, `SyncBadge`, `ProjectRow`).
- `di/`: `MachineStateModule`, `MachineStateEntries`.

Không thêm string mới: dùng lại `ms_*`, `pip_*`, `panes_count`, `duration_*`, `role_need_full`, `v_wait_confirm`, `err_*`, `retry`, `back` trong `strings_arb.xml` (đã có en + vi). Không thêm component vào `core/kit` (mọi thứ dựng từ kit sẵn có).

## Hành vi

Machine states (`MachineStateRoute`):
- Mỗi máy không revoked một card: `LinkDot` + tên + `linkLabel`, số pane (plural), nút "Pipeline and work packages", rồi body.
- Body: `Loading` (skeleton shimmer 3 dòng 50 / 80 / 65%), `Error` (message + Retry tại chỗ), `Loaded` (danh sách project, tối đa 6). Giống Flutter: có state cũ thì giữ khi reload lỗi.
- ProjectRow: tên, branch, `SyncBadge` ahead (diffAdd) / behind (waiting), dòng handoff "name, 5m ago", dòng pipeline "N phases left", nút "Open handoff on this machine" chỉ khi `canHandoff` (có handoff và có agent).
- Handoff: role không Full thì nút mờ + dòng khóa `ms_need_full`, VM cũng chặn (toast `role_need_full`). Một agent thì gửi luôn; nhiều agent thì mở sheet "Pick a pane" (tên pane lấy từ workspace JSON, fallback pane key). Gửi `ws.handoff` với `{"paneKey","name"}`; reply `cancelled` thì im lặng, có `confirm` thì toast `v_wait_confirm`, còn lại toast `ms_prefilled`. Lỗi: toast `commandMessage` (có tên máy khi lỗi kết nối, nút Retry khi retryable). Không có confirm dialog ở Flutter nên không thêm (chỉ điền sẵn lệnh, owner bấm Enter trên desktop).
- Pull-to-refresh tải lại mọi card; flag refreshing tắt sau 600 ms (như Flutter). Lưới `GridCells.Adaptive(340dp)`: tablet hiện 2+ cột card.
- Tải `machine.state` qua `RemoteFetch` (peek máy không live).

Pipeline (`PipelineRoute(machineId)`):
- Fetch `pipeline.get` khi mở; `Loading` skeleton 4 khối 76dp, `Error` + Retry, empty state `pip_empty`. Reload lỗi khi đã có board thì giữ board.
- Phone (< 720dp): summary "N of M phases done" + thanh tiến độ, rồi 4 section theo thứ tự Waiting, Running, To do, Done (bỏ section rỗng). Tablet (>= 720dp): 4 cột song song, mỗi cột cuộn riêng.
- Card: label, chip cột (icon + tone, failed / blocked dùng tone Error), project, lý do (Gate Gx: note, Failed: note, Stopped, Agent waiting, Report partial / blocked), note, diff "N files, +a -r" (mono), nút Open pane (khi có pane), nút "Fill in merge command" (khi `canMerge`).
- Open pane: tra pane trong workspace JSON; không thấy thì toast `pip_pane_gone`; agent claude / codex trên máy `chatEnabled` thì `ChatRoute`, còn lại `TerminalRoute(machineId, key, sessionId)`.
- Merge: owner tap, B5 `requireFull` (view / chat bị chặn, toast `role_need_full`; UI hiện dòng khóa `pip_need_full` và nút mờ), gửi `ws.merge` `{"paneKey": mergePane, "n": n}` qua `CommandRunner`, thành công toast "Typed on the computer. Press Enter there to merge.". Không có confirm dialog (Flutter không có; lệnh chỉ gõ sẵn vào pane, owner bấm Enter trên desktop). Chống bấm đúp bằng set `merging`.

## Wire (hunks ở file dùng chung)

- `core/di/AppGraph.kt`: 4 import (`MachineStateModule`, `PipelineModule`, `JsonFetch`, `RemoteFetch`) và 3 dòng sau `queue`: `private val jsonFetch`, `val machineState`, `val pipeline`.
- `core/nav/AppNav.kt`: 3 import (`MachineStateRoute`, `machineStateEntries`, `pipelineEntries`); trong `entryProvider`: `val onStates = { navigator.go(MachineStateRoute) }`, truyền `onStates` vào `homeEntries`, `workspaceEntries` và `chatEntries` (chat đã có tham số `onStates` mặc định `{}`, nối luôn vì chat home cũng có machine switch sheet), thêm `machineStateEntries(graph, navigator)` và `pipelineEntries(graph, navigator)`.
- Không sửa file nào trong `feature/home/**`, `feature/workspace/**`, `feature/chat/**` (các entry đã có sẵn tham số `onStates`).
- Pipeline chỉ vào từ nút trong card machine states (Flutter cũng chỉ vào từ đó, `machines_state_page.dart:262`).

## Test (57 test mới)

- Domain JUnit: `PipelineModelTest` (8: port 3 test Flutter + agent / blocked, failed trước gate, giới hạn, `findPane`, payload merge), `MachineStateModelTest` (8: port 6 test Flutter + `paneTitles` / payload handoff, elapsed).
- ViewModel virtual time: `PipelineViewModelTest` (10), `MachineStateViewModelTest` (11).
- Robolectric Compose: `PipelineScreenTest` (5: cột + lý do + merge gửi đúng payload + toast, view role bị khóa, error + retry, empty, open pane), `MachineStateScreenTest` (6: card + handoff payload + toast, chọn pane, role khóa, error + retry, nút pipeline, không máy).
- Roborazzi (9 ảnh mới, `src/test/screenshots/`): `pipeline_board_{light,dark}_{en,vi}`, `pipeline_view_only_light_en`, `pipeline_loading_light_en`, `pipeline_tablet_light_en` (4 cột), `machinestate_states_light_en`, `machinestate_states_tablet_light_en`. Chưa xem ảnh bằng mắt (hook giới hạn đọc ảnh), chỉ `verifyRoborazziDebug` xanh.
- Konsist (`LayerRulesTest`, `DesignSystemRulesTest`), `StringsParityTest` xanh. Không test riêng `RemoteFetch` / `RemoteMachineStateSource` với `RemoteHost` thật (cần host + peek, để device test).

## Emulator (AVD Medium_Phone_API_37.0, khởi động mới, đã kill)

Pair bằng `fake_gateway` + `adb reverse` + `pairQr` -> Home hiện "Fake Desktop" + tile "Machine status". Tap tile mở machine states (card Fake Desktop, LAN, nút pipeline), tap nút pipeline mở board. Vào Workspace -> "Switch computer" -> "Machine status" mở cùng màn. `fake_gateway` không có `machine.state` / `pipeline.get` nên cả 2 màn hiện lỗi `Not found` + Retry (đường lỗi + Retry tại chỗ chạy đúng, Retry vẫn lỗi như dự kiến). Chưa kiểm được board có dữ liệu và handoff / merge trên máy (gateway giả thiếu lệnh); các đường này phủ bằng test. Đã dừng gateway, gỡ reverse, xoá `.jin/qa/adhoc/*`, không chụp ảnh nào.

## Khác Flutter

- Nhãn máy dùng `Machine.displayName` (alias hoặc tên), chưa có phần phân biệt máy trùng tên bằng OS của `machineLabels` (logic nằm ở `feature/home/domain`, không import được; WP sau có thể đưa vào `home/api`).
- Board tablet 4 cột và lưới card tablet là thêm (Flutter chỉ list dọc).
- Card machine state không kéo từng card riêng như `tick` của Flutter; refresh tải lại mọi máy cùng lúc.
- `StateElapsed` là bản thứ 3 của `shortElapsed` (workspace, monitor có sẵn); nên gom lên `core` sau.
- Flutter `fromReply` không bao giờ trả null với Map nên nhánh "invalid" thực tế không xảy ra; giữ nhánh lỗi `invalid` cho đủ.
- Role: dùng `DeviceRole.canFull` + `roleAllows` của B5 (không có `RoleGate` cap riêng cho 2 lệnh này).
- Chưa wire `onOpenInbox` của Home (thuộc MC-D4).
