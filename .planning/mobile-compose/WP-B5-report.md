# WP MC-B5 report: hành động nhạy (ws.menu, ws.keys, stop, danger guard, role gate)

Ngày 2026-12-15. Worktree `.claude/worktrees/mc-b5`, nhánh `wp/mc-b5`. Chưa commit.

Trạng thái: xong. `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh: 547 test toàn app, 0 fail, 50 test mới hoặc sửa của WP này. APK debug build được. Emulator: chưa chạy (xem cuối).

## File

Mới, `app/src/main/kotlin/dev/ccm/orrery/remote/`:

| File | Vai trò |
|---|---|
| `remote/command/PaneKeys.kt` | `STOP_KEYS`, `ANSWER_KEYS`, `keysFields`, `menuChoiceFields`, extension `MachineCommands.sendKeys(paneKey, keys, sinceMillis)` và `MachineCommands.sendMenuChoice(paneKey, sig, index)` |
| `remote/command/RoleGate.kt` | `RoleNeed { Chat, Full }`, `GateVerdict`, `roleAllows`, `checkGate(role, need, cap?, hasCap)`, `keysNeed(keys)`, `roleNeedMessage`, `gateMessage` |
| `remote/command/RemoteMenu.kt` | `RemoteMenu`, `RemoteMenuItem`, `RemoteMenuKind`, `parse` (port `chat_protocol.dart`), `menuItemFor`, `isStaleMenuError`, `MENU_ITEMS_MAX = 12` |
| `remote/command/DangerRules.kt` | port `security/danger_rules.dart`: `DangerRules` (parse / of / fromHello / match), `AuthOutcome`, `DangerVerdict`, `authPassed`, `guardDanger` |
| `feature/actions/api/PromptGate.kt` | cầu nối suspend <-> UI: `ask(value): Boolean`, `answer(ok)`, `request: StateFlow<T?>` |
| `feature/actions/api/StopController.kt` | `StopOutcome`, `StopResult`, `StopTarget`, `stopMessage`, `StopController` (prompt + gửi `ws.keys stop` + toast, chặn bấm lặp) |
| `feature/actions/api/MenuAnswerer.kt` | `MenuOutcome`, `menuOutcomeMessage`, `MENU_UNDO_MILLIS = 3000`, `MenuAnswerer` (undo 3s rồi `ws.menu`) |
| `feature/actions/api/DangerController.kt` | `DangerAsk`, `DangerController(authenticator?)` |
| `feature/actions/api/ActionHosts.kt` | Composable: `StopPromptHost`, `DangerConfirmHost`, `MenuUndoHost`, `MenuChoices` |
| `feature/actions/domain/StopAction.kt` | `stoppable`, `runStopAction` (port `app/stop_action.dart`) |
| `feature/actions/domain/MenuAction.kt` | `runMenuAction` (port `app/menu_action.dart`) |
| `feature/actions/ui/ActionDialogs.kt` | `StopPromptDialog` / `StopPromptContent`, `DangerConfirmDialog` / `DangerConfirmContent` (chỉ kit: `OrreryDialog`, `OrreryDialogContent`, `OrreryButton`, token) |
| `feature/actions/ui/MenuParts.kt` | `MenuChoiceRow` (nút mỗi mục chọn thường), `MenuUndoToast` (kit `OrreryToastContent` + Undo) |
| `res/values{,-vi}/strings_actions.xml` | 3 key: `danger_confirm_title`, `danger_confirm_body`, `danger_confirm_action` |

Không có `feature/actions/di`: controller tạo trong ViewModel từ `MachineCommands`, không cần module ở `AppGraph`.

Test mới: `remote/command/{DangerRulesTest (3), RemoteMenuTest (5), SensitiveCommandsTest (6)}`, `feature/actions/domain/ActionFlowsTest (10)`, `feature/actions/api/ActionControllersTest (10)` (kèm fake `RecordingCommands`), `feature/actions/ui/ActionPromptsTest (5, Robolectric)`, `feature/actions/ui/ActionsScreenshotTest (4 Roborazzi)`, `feature/workspace/ui/WorkspaceStopTest (5)`. Sửa `WorkspaceTabTest` (+2), `WorkspaceUiFixtures` (`Taps.handlers` thêm `stop`).

Roborazzi mới: `actions_stop_prompt_light_en`, `actions_stop_prompt_dark_en`, `actions_danger_light_en`, `actions_danger_light_vi`. Ảnh chưa xem bằng mắt (hook giới hạn số ảnh), chỉ `verifyRoborazziDebug` so với ảnh vừa ghi.

## Sửa file dùng chung (lead cần biết khi merge)

- `remote/command/CommandRunner.kt` (B1): `requireFull()` giờ gọi `require(RoleNeed.Full)`; thêm `requireChat()` và `require(need)`; toast `role_no_chat` / `role_need_full`. Bỏ import `R` không dùng. Hành vi `requireFull` giữ nguyên.
- `feature/workspace/domain/PaneActions.kt`: thêm `PaneAction.Stop` (đứng đầu enum) và tham số `chat: Boolean = full` cho `actionItems`; Stop chỉ có khi `pane.isAgent && pane.isRunning`, bật khi role >= chat.
- `feature/workspace/ui/PaneActionsSheet.kt`: `PaneActionHandlers` thêm `stop: (PaneInfo) -> Unit = {}` (tham số cuối, có default); `PaneActionsHost` thêm `chat: Boolean = full` (cuối); `ActionsList(target, model, full, chat = full, onPick)`; icon `StopCircle`, nhãn `push_action_stop` ("Stop (Esc)" / "Dừng (Esc)"). Chọn Stop -> `handlers.stop(pane)` rồi đóng sheet; dialog xác nhận do `StopPromptHost` hiện.
- `feature/workspace/ui/WorkspaceTab.kt`: truyền `chat = ui.role.canChat` vào `PaneActionsHost` (1 dòng).
- `feature/workspace/ui/WorkspaceViewModel.kt`: thêm `val stopper: StopController` và `fun stop(pane)` (214 dòng, < 300).
- `feature/workspace/ui/WorkspaceScreen.kt`: handler thêm `vm::stop`, thêm `StopPromptHost(vm.stopper)`.
- Không sửa `feature/terminal/ui/**`, `feature/chat/**`, `AppGraph`, `AppNav`, `.code_index`, plan.

Lưu ý conflict: worktree `mc-b4a` cũng sửa `WorkspaceTab.kt` và `PaneActionsSheet.kt`. Thay đổi của B5 ở đó nhỏ (các dòng nêu trên), merge tay được.

## API công khai (hẹp, cho B3 / B4b / B6 / D3 / D4)

Lớp lệnh (`remote/command`, không UI):

```kotlin
suspend fun MachineCommands.sendKeys(paneKey: String, keys: String, sinceMillis: Long?): CommandResult
suspend fun MachineCommands.sendMenuChoice(paneKey: String, sig: String, index: Int): CommandResult
fun keysNeed(keys: String): RoleNeed
fun checkGate(role: DeviceRole, need: RoleNeed, cap: String? = null, hasCap: (String) -> Boolean = { true }): GateVerdict
fun gateMessage(verdict: GateVerdict): UiText?
CommandRunner.requireChat(): Boolean / requireFull(): Boolean / require(need): Boolean
DangerRules.fromHello(hello: JsonObject?): DangerRules
suspend fun guardDanger(rules, text, authenticate: (suspend (rule: String) -> AuthOutcome)?): DangerVerdict
RemoteMenu.parse(raw: JsonElement?): RemoteMenu?; menuItemFor(menu, sig, index)
```

Payload đúng Flutter, đúng tin nhắn của lead:
- `ws.keys {paneKey, keys, since}`, `since` = `statusSince` ms, thiếu thì `0`.
- `ws.menu {paneKey, sig, index}`.

UI và luồng (`feature/actions/api`):
- `StopController(commands, connected, machineName, toast, onStopped = {})`: `suspend fun stop(target: StopTarget?): StopResult?` (null khi đang có 1 lần stop khác chạy); `prompt: PromptGate<StopTarget>`; `@Composable StopPromptHost(controller)`.
- `DangerController(authenticator = null)`: `suspend fun check(rules, text): DangerVerdict`; `@Composable DangerConfirmHost(controller)`.
- `MenuAnswerer(commands, machineName, toast)`: `suspend fun answer(paneKey, menu, sig, index, proceed = { true }): MenuOutcome`; `@Composable MenuUndoHost(answerer)`.
- `@Composable MenuChoices(menu, enabled, onPick)`: chỉ gọi `onPick` khi chủ nhân bấm.

### Thay thế cho B3 `RemoteTerminalActions` (lead áp lúc merge)

Hiện B3 có `typealias MachineCommander = suspend (machineId, type, fields) -> JsonObject` và tự build JSON. Đổi phần thân 2 hàm thành gọi API chung (cần `HostCommands` để lấy `MachineCommands` theo máy, và ném lỗi để giữ hợp đồng `TerminalActions` hiện tại):

```kotlin
class RemoteTerminalActions(private val commands: (machineId: String) -> MachineCommands) : TerminalActions {
    override suspend fun sendKeys(machineId: String, paneKey: String, keys: String, since: Long) {
        commands(machineId).sendKeys(paneKey, keys, since).orThrow()
    }

    override suspend fun sendMenuChoice(machineId: String, paneKey: String, sig: String, index: Int) {
        commands(machineId).sendMenuChoice(paneKey, sig, index).orThrow()
    }
}

private fun CommandResult.orThrow() {
    if (this is CommandResult.Failed) throw RemoteCommandException(error.code, error.detail)
}
```

Nơi tạo: `RemoteTerminalActions(HostCommands(host)::of)` thay cho lambda gọi `RemoteSession.request`. Imports: `remote.command.{MachineCommands, CommandResult, sendKeys, sendMenuChoice}`, `remote.wire.RemoteCommandException`. Payload không đổi so với bản B3. Nếu B3 muốn toast chuẩn thay vì exception, dùng thẳng `CommandResult` + `commandMessage(error, machineName)` (role denied ra `err_role_denied`). Gate trước khi gửi: `checkGate(role, keysNeed(keys))`.

### Terminal input line gọi danger check thế nào (cho B3)

1. ViewModel terminal giữ `val danger = DangerController()` và đọc `DangerRules.fromHello(view.hello)` mỗi lần gửi (hoặc giữ theo `hello`).
2. Khi chủ nhân bấm gửi dòng: `when (danger.check(rules, text)) { Cancelled -> giữ nguyên chữ trong ô, không gửi; Authed -> gửi kèm "authed": true; Safe -> gửi bình thường }`. Chặn bấm lần 2 khi đang chờ dialog (Flutter giữ 1 lần gửi).
3. Màn terminal đặt `DangerConfirmHost(vm.danger)`.
4. Server trả `needsAuth`: hỏi lại 1 lần qua `danger.check` (hoặc authenticator thiết bị), lần 2 vẫn `needsAuth` thì báo lỗi, không lặp (giống `ChatController` Flutter).

## Hành vi

- Stop trong workspace: long press pane agent đang chạy (rail `working` / `subagents`) -> sheet có "Stop (Esc)". Role view: toast `role_no_chat`, không hỏi, không gửi. Role chat / full: dialog "Stop this agent?" (Cancel / Stop). Cancel: không gửi gì, không toast. Stop: kiểm lại link Ready rồi gửi `ws.keys {paneKey, keys:"stop", since}`, toast "Esc sent". Pane đã hết chạy lúc bấm (tra lại từ workspace mới nhất): toast `stop_not_running`, không hỏi. Mất kết nối trước hoặc trong lúc dialog mở: toast `stop_offline`, không gửi. Lỗi server: toast theo `commandMessage` (tên máy nếu lỗi kết nối, `err_role_denied` nếu `detail:"role"`).
- Menu: chỉ gửi từ cú bấm của chủ nhân (`MenuChoices.onPick` -> `MenuAnswerer.answer`). Có undo 3s ("Picked X" + Undo); hết 3s mới gửi. `sig` lệch hoặc mục `other` / `submit` / checkbox: toast `push_menu_stale`, không gửi. Server trả `stale` / `busy`: toast `push_menu_stale`. Không xếp hàng menu / keys vào outbox (D13).
- Danger: luật từ `hello.dangerRules` (max 32 luật, mỗi luật max 200 ký tự, bỏ trùng / regex lỗi / không phải chuỗi), so không phân biệt hoa thường trên cả chuỗi và từng dòng. Khớp -> hỏi; không khớp -> Safe, không hỏi.
- Role gate: `ws.menu` và phím trả lời (`approve|deny|stop|esc|1-9`) cần chat; phím khác, ws.open/close/... cần full (khớp `role.rs NEEDS` trong `remote-integration.md`). Server vẫn là nơi chặn thật.

## Khác Flutter

- Stop trong workspace pane actions là mới: Flutter chỉ có stop qua push deep link (`deep_link_host`) và nút stop của chat composer. Thêm theo yêu cầu WP. Deep link stop (D3) và chat (B4b) dùng lại `StopController`.
- Flutter stop không kiểm role ở phone; Kotlin chặn view role trước khi hỏi (`requireChat`).
- Danger: Flutter hỏi khoá thiết bị (local_auth) và nếu không có app lock thì cho qua luôn. Android chưa có app lock, nên `DangerController` mặc định hiện dialog xác nhận trong app (Cancel / "Send anyway"). Khi có WP app lock: truyền `authenticator` (BiometricPrompt) vào `DangerController`, dialog không hiện nữa. Đây là đổi hành vi: chặt hơn Flutter.
- `guardDanger` nhận luật đã khớp làm tham số của `authenticate` (để dialog nói luật nào); Flutter không truyền.
- `runStopAction` / `runMenuAction` nhận `CommandResult` thay vì bắt exception; exception lạ đổi thành lỗi `internal`.
- Stop dialog là dialog như Flutter (không phải bottom sheet), nút Stop kiểu Primary như `FilledButton` của Flutter.
- `StopController` chặn bấm lặp trong lúc đang hỏi (Flutter chỉ có cờ `_stopping` ở deep link host).
- `RemoteMenu` đặt ở `remote/command` (dùng chung); Flutter ở `chat_protocol.dart`. B4a có thể đang tự tạo model menu trong `feature/chat`: nên dùng bản này.
- Không port: `PermissionBar` UI (B3 giữ), `RowMenuReply` / inbox / queue / deep link (D3, D4, B6) – chỉ cung cấp API; `showStopped` notification (D2: dùng `onStopped` callback).

## Test

- Port Flutter: `stop_action_test` nhóm `runStopAction` (7 case), `danger_rules_test` nhóm `DangerRules` (3 case), `role_gate_test` phần lỗi role (`denied` + `role` -> `err_role_denied`).
- Payload `ws.keys` / `ws.menu` so JSON chính xác; `since` null -> 0.
- Robolectric: stop prompt Cancel không gửi, Confirm gửi 1 lần; danger Cancel không gửi, Confirm Authed; `MenuChoices` đổi menu 3 lần không gửi gì, chỉ cú bấm gửi 1 lần, `enabled=false` khoá nút.
- Workspace: VM stop hỏi rồi gửi, Cancel không gửi, pane idle bị từ chối, view role bị chặn; test đổi rail + menu 5 lần trên feed (kể cả chờ 5s) không phát ra `ws.menu` / `ws.keys`. Tab: role chat thấy Stop bật còn Close tắt; pane asked không có Stop.

## Emulator

Chưa chạy. Không có thiết bị nào đang mở; máy dùng chung với các agent B3 / B4a đang build, nên con không bật AVD. Logic đã có test Robolectric + VM. Lead / chủ nhân cần thử: pair `fake_gateway`, workspace, long press pane đang chạy -> Stop (Esc) -> Cancel (không gì xảy ra) / Stop (toast "Esc sent"). Không chụp ảnh nào, không có file tạm cần xoá.
