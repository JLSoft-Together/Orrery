import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureWorkspace

@MainActor
final class RestoreSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    func testRestorePickerDialog() async {
        await SceneHarness.run(SceneSpec(id: "restore-picker", longText: true, width: 900, height: 640)) { _, _ in
            let tabs: [SavedTab] = [
                SavedTab(kind: .shell, title: "zsh", cwd: "/Users/dev/work/web/Orrery", mode: .terminal),
                SavedTab(kind: .shell, title: "zsh", cwd: "/Users/dev/work/web/Orrery", mode: .terminal),
                SavedTab(kind: .session, sessionId: "a1", title: "Fix layout", cwd: "/Users/dev/work/android/Pixel", mode: .terminal),
                SavedTab(kind: .shell, title: "zsh", cwd: "/Users/dev/work/old/Removed", mode: .terminal),
            ]
            let layout = SavedLayout(name: "last", savedAt: Date(), groups: [SavedGroup(weight: 1, activeIndex: 0, tabs: tabs)])
            let model = RestorePickerModel(layout: layout, gone: ["/Users/dev/work/old/Removed"], unclean: true)
            return RestorePickerDialog(model: model, actions: RestorePickerActions(restore: { _ in }, dismiss: {}))
        }
    }
}
