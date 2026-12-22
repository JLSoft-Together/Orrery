import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

@MainActor
final class FileEditSceneTests: XCTestCase {
    private static let text = "pub fn fold(id: &str) -> bool {\n    let open = STATE.get(id);\n    if open {\n        return false;\n    }\n    // toggle\n    STATE.set(id, true);\n    true\n}\n"

    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    func testFileEditConflict() async {
        await SceneHarness.run(SceneSpec(id: "files-edit-conflict", width: 1000, height: 480)) { _, _ in
            let root = WorkspaceSceneTests.repo
            let hub = ChannelHub()
            let model = FilesModel(root: root, source: SampleFileSource(), desk: EditorDesk(hub: hub))
            await model.start()
            await model.open(root + "/src/fold.rs")
            let view = EditorDiskView(kind: "text", text: Self.text, size: Double(Self.text.utf8.count), mtimeMs: 1)
            let edit = FileEdit(path: root + "/src/fold.rs", view: view, root: root, hub: hub, autoSave: { AutoSavePrefs() })
            model.edit = edit
            edit.edited()
            edit.note = .conflict(2)
            edit.leave = .tab
            return FilesView(model: model)
        }
    }
}
