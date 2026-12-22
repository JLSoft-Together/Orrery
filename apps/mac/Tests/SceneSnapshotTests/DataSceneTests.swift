import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureSettings
@testable import FeatureRun
@testable import FeatureDisk
@testable import FeatureAgentTools
@testable import FeaturePalette

@MainActor
final class DataSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func settings(_ page: SettingsPage) async -> SettingsModel {
        let d = SnapDefaults.make("scene-set")
        let m = SettingsModel(theme: ThemeStore(defaults: d, override: ThemeId.orreryDark.rawValue), defaults: d)
        m.hub = ChannelHub(channels: FakeChannels(SettingsFixtures.replies))
        m.remote.now = { Date(timeIntervalSince1970: 1_765_803_600) }
        m.page = page
        await m.refreshPage()
        return m
    }

    func testSettingsGeneral() async {
        await SceneHarness.run(SceneSpec(id: "settings-general", longText: true)) { _, _ in
            SettingsView(model: await settings(.general))
        }
    }

    func testSettingsRemote() async {
        await SceneHarness.run(SceneSpec(id: "settings-remote")) { _, _ in
            SettingsView(model: await settings(.connect))
        }
    }

    func testDevices() async {
        await SceneHarness.run(SceneSpec(id: "devices", longText: true)) { _, _ in
            let m = DevicesModel(hub: ChannelHub(channels: FakeChannels(RunFixtures.replies)))
            await m.reload()
            return DevicesView(model: m)
        }
    }

    func testDisk() async {
        await SceneHarness.run(SceneSpec(id: "disk")) { _, _ in
            let m = DiskModel(hub: ChannelHub(channels: FakeChannels(DiskFixtures.replies)))
            await m.reload()
            return DiskView(model: m)
        }
    }

    func testDiskClean() async {
        await SceneHarness.run(SceneSpec(id: "disk-clean", themes: [.orreryLight, .orreryDark])) { _, _ in
            let decode = { (text: String) in try! JSONDecoder().decode(JSONValue.self, from: Data(text.utf8)) }
            var replies = DiskFixtures.replies
            replies["ccm:diskclean-categories"] = decode(#"[{"id":"node_modules","preselect":true},{"id":"xcode","preselect":true},{"id":"cache","preselect":false}]"#)
            replies["ccm:diskclean-scan"] = decode(#"{"items":[{"path":"/Users/demo/work/app/node_modules","size":734003200,"category":"node_modules"},{"path":"/Users/demo/work/site/node_modules","size":209715200,"category":"node_modules","locked":"run"},{"path":"/Users/demo/Library/Developer/Xcode/DerivedData","size":5368709120,"category":"xcode","warn":true}]}"#)
            let m = DiskModel(hub: ChannelHub(channels: FakeChannels(replies)))
            await m.reload()
            m.tools.tab = .clean
            await m.tools.clean.load()
            await m.tools.clean.scan(root: "/Users/demo/work")
            if let first = m.tools.clean.items.first { m.tools.clean.toggle(first) }
            return DiskView(model: m)
        }
    }

    func testPrompts() async {
        await SceneHarness.run(SceneSpec(id: "prompts")) { _, _ in
            let d = SnapDefaults.make("scene-pr")
            let s = PromptStore(defaults: d, hub: ChannelHub(channels: FakeChannels(AgentToolsFixtures.replies)))
            await s.load()
            return PromptEditorView(store: s).padding(Space.x3)
        }
    }

    private func items() -> [PaletteItem] {
        let sessions = [("Sửa lỗi đăng nhập", "orrery / feat/native-ui"), ("Refactor rail", "orrery / fix/palette-keys"), ("Docs release", "orrery / release-notes"), ("Deploy landing", "landing / main")]
        var out = sessions.enumerated().map { i, s in
            PaletteItem(id: "s\(i)", title: s.0, subtitle: s.1, icon: .terminal, scope: "sessions") {}
        }
        out += ["Open settings", "Toggle theme", "New session", "Show inbox"].enumerated().map { i, t in
            PaletteItem(id: "c\(i)", title: t, icon: .search, scope: "commands") {}
        }
        out += ["orrery", "landing", "api-server"].enumerated().map { i, t in
            PaletteItem(id: "p\(i)", title: t, subtitle: "/Users/demo/work/\(t)", icon: .folder, scope: "projects") {}
        }
        return out
    }

    func testPalette() async {
        await SceneHarness.run(SceneSpec(id: "dialog-palette", longText: true)) { _, _ in
            PaletteView(model: PaletteModel(items: items(), files: ["apps/mac/Package.swift", "apps/mac/Sources/Router/RootView.swift"]))
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                .padding(.top, 120)
        }
    }

    func testJump() async {
        await SceneHarness.run(SceneSpec(id: "dialog-jump", longText: true)) { _, _ in
            PaletteView(model: PaletteModel.jump(items: items()), placeholder: L.s("jump.placeholder"))
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                .padding(.top, 120)
        }
    }
}
