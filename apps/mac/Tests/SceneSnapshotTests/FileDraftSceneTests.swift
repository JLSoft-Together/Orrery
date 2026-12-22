import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

@MainActor
final class FileDraftSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    func testFileDraftOfferAndTrashAsk() async {
        await SceneHarness.run(SceneSpec(id: "files-draft-offer", width: 1000, height: 480)) { _, _ in
            let root = WorkspaceSceneTests.repo
            let model = FilesModel(root: root, source: SampleFileSource(), desk: EditorDesk(hub: ChannelHub()))
            await model.start()
            await model.open(root + "/src/fold.rs")
            model.offer = DraftOffer(row: DraftRow(
                path: root + "/src/fold.rs", root: root, owner: "00000000000000aa", time: 1_700_000_000_000, seq: 1, changed: true, missing: false
            ))
            model.startTrash(root + "/README.md", directory: false)
            return FilesView(model: model)
        }
    }
}
