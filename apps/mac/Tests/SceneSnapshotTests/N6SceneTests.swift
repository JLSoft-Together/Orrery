import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureAgentTools

@MainActor
final class N6SceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func spec(_ id: String) -> SceneSpec {
        SceneSpec(id: id, width: 900, height: 700, themes: [.orreryLight, .orreryDark])
    }

    func testCompact() async {
        await SceneHarness.run(spec("n6-compact")) { _, _ in
            let fake = FakeChannels(["ccm:handoff-list": JSONValue.parse(#"[{"name":"HANDOFF-2026-12-20-0900.md","bytes":2048,"mtime":1797753600000}]"#)!])
            let model = CompactModel(root: "/work/demo", hub: ChannelHub(channels: fake), now: Date(timeIntervalSince1970: 1_797_753_600), isBusy: { false }, fill: { _ in true })
            await model.load()
            return CompactDialog(model: model)
        }
    }

    func testDevTools() async {
        await SceneHarness.run(spec("n6-devtools")) { _, _ in
            let model = DevToolsModel(seed: DevRng(seed: 7), now: { Date(timeIntervalSince1970: 1_797_753_600) }, zone: TimeZone(identifier: "UTC")!)
            model.tool = .url
            model.input = "https://example.com/a?q=hello%20world&x=1"
            return DevToolsDialog(model: model) {}
        }
    }
}
