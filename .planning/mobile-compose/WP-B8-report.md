# WP MC-B8 report (xong 2026-12-16)

Làm trong worktree `.claude/worktrees/mc-b8`, merge tay vào main tree (chưa commit). Không khởi động emulator / gateway.

## Trạng thái

- `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh: 1197 test, 0 fail (gồm StringsParity, Konsist).
- Sửa khi chạy: `EmptyState` trong `LazyColumn` ném infinite height (đặt `fillParentMaxWidth().height(320.dp)` ở `ChecklistScreen`); 2 test `ChecklistViewModelTest` OOM vì poll chạy vô hạn khi `runTest` kết thúc (huỷ `viewModelScope` cuối test).
- Ảnh Roborazzi record mới (chỉ màn B8): `media_composer_{light,dark}_en`, `checklist_{light,dark}_en`, `checklist_light_vi`, `kit_media_{light,dark}_en`.
- Hunk file dùng chung thêm tay (base worktree cũ hơn main): `AppGraph`, `AppNav`, `ChatEntries`.
- CHƯA thử emulator.

## Đã làm (code)

`feature/media/{api,domain,data,ui,di}`:
- domain: `ImagePrep` (kind/size header, `fitWithin`, `sampleSizeFor`, `prepareImage`, max 2048 px / 8 MB, shrink 2048/1536/1024), `ImageUpload` (`DeskCall`, chunk 384 KB, `putImage` payload `fs.put {root, up, seq, last, b64}` timeout 20 s, map lỗi), `InboxIgnore`, `MediaPrefs` (key `media.onlineSpeech`, `media.inboxIgnoreAsked`, max 64), `Dictation` + `SpeechEngine`, `MediaFlow` + `insertPath`, `MediaText`, `ImageIo`.
- data: `MediaSource`, `MachineDeskCall`, `AndroidImageIo` (decode/scale/EXIF/JPEG q85, PNG giữ PNG, off main), `AndroidSpeechEngine` (SpeechRecognizer, on-device API 33+, silence 6 s, max 60 s).
- ui: `MediaViewModel` (cap `fsput` + role full, busy, offer gitignore), `PhotoAction` (Photo Picker `PickVisualMedia`, camera `TakePicture` + FileProvider + xin CAMERA), `MicAction` (giữ để nói, rationale RECORD_AUDIO, hỏi online 1 lần).
- api: `MediaEntry`, `insertMediaPath`; di: `MediaModule`.

`feature/clip`: `ClipSync` (cap `clip`, 64 KB, `clip.push`, map lỗi), `Clipboard` + `AndroidClipboard`, `ClipSource`, `ClipViewModel`, `ClipTile`, `ClipListener`, `ClipEntry`, `ClipModule` (Tile và Listener dùng VM key riêng để toast không nhân đôi).

`feature/checklist`: `ChecklistModel` (parse, view, ready, tối đa 50 item), `ChecklistText`, `ChecklistApi` (`checklist.get/toggle/run`, payload `{dir, id, done}`), `ChecklistSource`, `ChecklistViewModel` (poll 3 s x200 rồi 30 s, reload sau confirm 800 ms), `ChecklistScreen`, `ChecklistRoute`, `ChecklistEntries`, `ChecklistModule`.

`core/kit` (mới, generic): `OrreryCheckRow`, `OrreryHoldButton`; `OrreryRoundButton` thêm tham số `busy = false`.

Res: `values{,-vi}/strings_media.xml` (`media_mic_rationale_title/body`, `cl_refresh`, `media_err_detail`), `xml/media_file_paths.xml`.

Test đã viết (chưa chạy): `feature/media/{MediaFixtures,ImagePrepTest,ImageUploadTest,DictationTest,MediaFlowTest,MediaViewModelTest,MediaUiTest,MediaScreenshotTest}`, `feature/clip/{ClipFixtures,ClipTest}`, `feature/checklist/{ChecklistFixtures,ChecklistModelTest,ChecklistViewModelTest,ChecklistUiTest,ChecklistScreenshotTest}`, `core/kit/KitMediaScreenshotTest`. Ảnh dự kiến: `media_composer_{light,dark}_en`, `checklist_{light,dark}_en`, `checklist_light_vi`, `kit_media_{light,dark}_en`.

## Hunk ở file dùng chung

- `AndroidManifest.xml`: RECORD_AUDIO, uses-feature microphone (không bắt buộc), `<queries>` RecognitionService, `<provider>` FileProvider `${applicationId}.media`.
- `core/di/AppGraph.kt`: 4 import + 3 dòng `media`, `clip`, `checklist`.
- `core/nav/AppNav.kt`: import + `checklistEntries(graph, navigator)`.
- `feature/workspace/di/WorkspaceEntries.kt`: 1 dòng `graph.clip.Listener(route.machineId, vm.runner::toast)` trước `WorkspaceScreen`.
- `feature/chat/ui/ChatComposer.kt`: `ComposerSlots.photo`, `.mic`, class `ComposerDraft`, gọi 2 slot (photo sau `leading`, mic trước `trailing`), import `insertMediaPath`.
- `feature/chat/ui/ChatSendScreen.kt`: `PhotoSlotArgs`, `MicSlotArgs`, tham số `photo`, `mic` của `ChatFullScreen`, 2 dòng trong `ComposerSlots(...)`.
- `feature/chat/di/ChatEntries.kt`: 2 dòng `photo = ...`, `mic = ...`.

## Khác Flutter

- Photo Picker thay `image_picker` (Flutter gallery); camera dùng `TakePicture` + xin quyền CAMERA.
- Rationale mic là dialog mới (Flutter để plugin tự xin quyền).
- Checklist: nút Refresh trên top bar thay pull-to-refresh.
- `ClipTile` chưa đặt vào đâu: chờ settings (MC-F1) gọi `graph.clip.Tile(machineId, onToast)`. `ChecklistRoute(machineId, root)` chờ viewer menu (MC-C1) điều hướng tới. Share (MC-D5) có thể dùng `MediaFlow`.

## Việc tiếp theo

1. Chạy `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest --tests "dev.ccm.orrery.remote.feature.media.*" --tests "...clip.*" --tests "...checklist.*" --tests "...core.kit.KitMedia*"`, sửa lỗi (rủi ro: `shadowOf(rule.activity).grantPermissions`, test giữ mic bằng `down`/`advanceTimeBy`, sheet/dialog trong `MediaUiTest`, import thiếu trong test).
2. `recordRoborazziDebug` cho ảnh mới, rồi `testDebugUnitTest verifyRoborazziDebug assembleDebug` đầy đủ (StringsParity, Konsist).
3. Emulator: fake gateway không có `chat` / cap `fsput` nên chỉ kiểm được khởi động; ghi rõ phần không verify được.
4. Bổ sung phần đếm test vào report này.
