# mac: spring load + flash tab (MAC-B10A)


| Mục spec | File | Ghi chú |
|---|---|---|
| TAB-011 spring load | `FeatureWorkspace/Model/TabSpring.swift` (`TabSpring.target` pure, `TabSpringTracker`, `TabFrameBook`, `TabSpringDriver` Task có huỷ 600 ms), `Views/Canvas/CanvasDragModel.swift` (`spring.hover` mỗi lần kéo pane), `WorkspaceCanvas.swift` (nối `onSpring` -> `model.activate`), `WorkspaceView.swift` (`onGeometryChange` báo frame tab theo không gian canvas) | chỉ kéo pane (drag header) trong grid; bỏ qua tab của chính nhóm đang kéo; Esc / thả huỷ timer; không timer định kỳ |
| TAB-012 flash / label | `OrreryUI/Kit/TabFx.swift` (`TabFx`, `TabFlash.shouldFlash`: vào waiting / done / error), `Kit/Tabs.swift` (overlay màu status fade, nền label accent khi đổi title, scale spring khi là đích spring), `Theme/Dim+TabFx.swift` | `theme.motion == .full` mới chạy (gồm Reduce Motion hệ thống); reduced / off thì không flash, vẫn có viền accent ở tab đích spring; mount lần đầu không flash |

Test: `Tests/FeatureWorkspaceTests/TabSpringTests.swift`, `Tests/OrreryUITests/TabFlashTests.swift`.
