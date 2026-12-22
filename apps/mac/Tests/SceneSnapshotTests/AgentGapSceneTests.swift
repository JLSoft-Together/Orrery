import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureAgentTools

@MainActor
final class AgentGapSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func spec(_ id: String, _ height: Int) -> SceneSpec {
        SceneSpec(id: id, width: 800, height: height, themes: [.orreryLight, .orreryDark])
    }

    private func fake() -> FakeChannels {
        FakeChannels([
            "ccm:ext-status": #"{"cli":true,"prereqs":{"node":true,"uv":false,"docker":false}}"#,
            "ccm:ext-mcp": #"{"servers":[{"name":"figma","state":"connected","scopes":["user"]}]}"#,
            "ccm:ext-source": #"{"ok":true,"marketplace":"demo","plugins":[{"id":"notes@demo","name":"notes","description":"Demo plugin"}]}"#,
            "ccm:prompts-import": #"{"ok":true,"data":{"prompts":[{"title":"Review","body":"new"}]}}"#,
            "ccm:handoff-list": #"[{"name":"HANDOFF-2026-12-20-1000.md","modifiedAt":1797760800000,"bytes":2048}]"#,
        ].mapValues { JSONValue.parse($0)! })
    }

    func testAddExtensions() async {
        await SceneHarness.run(spec("agent-ext-add", 1150)) { _, _ in
            let model = ExtensionsModel(root: "/work/demo", hub: ChannelHub(channels: fake()))
            await model.loadStatus()
            await model.loadMcp()
            model.openForm(McpEntry.all[2])
            model.form.repo = "owner/repo"
            await model.addSource()
            model.openForm(McpEntry.all[2])
            return VStack(alignment: .leading, spacing: Space.md) {
                McpCatalogList(model: model, status: model.status.value, servers: model.mcp.value ?? [])
                SourceAddForm(model: model)
            }.padding(Space.xl)
        }
    }

    func testHandoffDuplicates() async {
        await SceneHarness.run(spec("agent-handoff-dup", 500)) { _, _ in
            let hub = ChannelHub(channels: fake())
            let store = PromptStore(defaults: SnapDefaults.make("scene-dup"))
            await store.save(PromptDraft(title: "Review", body: "old"))
            let model = HandoffModel(root: "/work/demo", hub: hub)
            await model.load()
            await model.importFile(store)
            return HandoffPanel(model: model, prompts: store) { _ in }
        }
    }
}
