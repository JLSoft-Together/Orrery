import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureAgentTools

@MainActor
final class AgentSheetSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func dialog(_ tab: AgentTab, _ prepare: (AgentToolsModel, FakeChannels) async -> Void) async -> AgentToolsDialog {
        let replies: [String: String] = [
            "ccm:notes-read": #"{"ok":true,"text":"Release on Friday.\nAsk before touching billing.\n"}"#,
            "ccm:perm-read": #"{"ok":true,"root":"/work/demo","asks":[{"at":"2","tool":"Bash","rules":[],"prefix":"npm test"},{"at":"3","tool":"Edit","rules":[]},{"at":"1","tool":"Bash","rules":[],"prefix":"rm"}],"shared":{"state":"ok","allow":["Read"],"deny":["Bash(curl:*)"]},"local":{"state":"none","allow":[],"deny":[]}}"#,
            "ccm:ext-status": #"{"cli":true,"prereqs":{"node":true},"plugins":[{"id":"frontend-design@claude-plugins-official","scope":"user","enabled":true}],"marketplaces":["claude-plugins-official"],"skills":{"user":["a"],"project":[]}}"#,
            "ccm:ext-mcp": #"{"servers":[{"name":"linear","state":"needsAuth","scopes":["user"]}]}"#,
            "ccm:hooks-list": #"{"ok":true,"rows":[{"id":"h1","event":"PreToolUse","matcher":"Bash","text":"./scripts/check.sh","source":"project","enabled":true,"toggleable":true,"testable":true}]}"#,
        ]
        let fake = FakeChannels(replies.mapValues { JSONValue.parse($0)! })
        let model = AgentToolsModel(hub: ChannelHub(channels: fake))
        model.point(root: "/work/demo", session: nil, others: [])
        model.tab = tab
        await model.load()
        await prepare(model, fake)
        return AgentToolsDialog(model: model, prompts: PromptStore(defaults: SnapDefaults.make("scene-agent"))) {}
    }

    private func spec(_ id: String) -> SceneSpec {
        SceneSpec(id: id, width: 900, height: 700, themes: [.orreryLight, .orreryDark])
    }

    func testNotesConflict() async {
        await SceneHarness.run(spec("agent-notes")) { _, _ in
            await dialog(.notes) { model, fake in
                model.notes.draft += "My new line.\n"
                fake.set("ccm:notes-read", JSONValue.parse(#"{"ok":true,"text":"Changed elsewhere.\n"}"#)!)
                await model.notes.refresh()
            }
        }
    }

    func testPermissions() async {
        await SceneHarness.run(spec("agent-perm")) { _, _ in
            await dialog(.perm) { model, _ in model.perm.toggle("Edit") }
        }
    }

    func testExtensions() async {
        await SceneHarness.run(spec("agent-extensions")) { _, _ in
            await dialog(.extensions) { _, _ in }
        }
    }
}
