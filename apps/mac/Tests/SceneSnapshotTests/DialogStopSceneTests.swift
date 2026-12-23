import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureRun
@testable import FeatureGit
@testable import FeatureFiles
@testable import FeatureLaunch
@testable import FeatureWorkspace
@testable import FeatureSettings
@testable import FeatureAgentTools
@testable import FeatureOrbit
@testable import FeatureDisk

@MainActor
final class DialogStopSceneTests: XCTestCase {
    private var hub: ChannelHub { ChannelHub(channels: FakeChannels(RunFixtures.replies)) }

    private func check<V: View>(_ id: String, file: StaticString = #filePath, line: UInt = #line, @ViewBuilder _ content: () -> V) {
        L.language = .en
        let view = SceneHarness.host(.orreryDark, spec: SceneSpec(id: id, width: 1100, height: 800, settle: 0.4), content)
        let results = DialogAudit.inspect(view)
        XCTAssertFalse(results.isEmpty, "\(id): no dialog", file: file, line: line)
        for r in results {
            if SceneHarness.env["ORRERY_TAB_AUDIT"] == "1" { print("AUDIT \(id) stops=\(r.stops) missing=\(r.missing)") }
            XCTAssertGreaterThan(r.stops, 0, "\(id): no stop", file: file, line: line)
            XCTAssertEqual(r.missing, [], id, file: file, line: line)
        }
        SceneHarness.keep.removeAll()
    }

    func testRunSheets() async {
        for (id, kind) in [("run-scripts", RunSheetKind.scripts), ("run-libs", .libs)] {
            let m = RunModel(hub: hub)
            m.cwd = "/Users/demo/work/app"
            await m.loading?.value
            m.open(kind)
            await m.sheetTask?.value
            check(id) { RunSheetHost(model: m) }
        }
    }

    func testDeviceTools() {
        for tool in DeviceTool.allCases {
            let session = DeviceToolSession(tool: tool, deviceId: "abc", deviceName: "Pixel", hub: hub, defaults: SnapDefaults.make("stops-device"))
            check("device-\(tool.rawValue)") { DeviceToolDialog(session: session) {} }
        }
    }

    func testAgentAndSignalDialogs() {
        let queue = PromptQueueStore(defaults: SnapDefaults.make("stops-queue"))
        check("queue") { QueueDialog(store: queue, paneKey: "p1", title: "api", fill: { _ in }, dismiss: {}) }
        check("secret-guard") {
            SecretGuardDialog(hits: [SecretHit(path: ".env", line: 1, kind: .env, masked: "****")], unstage: { _ in }, cancel: {}, proceed: {})
        }
        check("session-note") { SessionNoteDialog(title: "api", text: .constant("x"), hasNote: true, save: {}, delete: {}, cancel: {}) }
    }

    func testShellDialogs() {
        let layouts = LayoutStore(defaults: SnapDefaults.make("stops-layouts"))
        layouts.save(SavedLayout(name: "Work", savedAt: Date(timeIntervalSince1970: 0), groups: []))
        check("layouts") { LayoutsDialog(store: layouts, canSave: true, actions: LayoutsActions(save: { _ in }, open: { _ in }, delete: { _ in }, dismiss: {})) }
        check("confirm") { ConfirmCard(.trash, title: "T", message: "m", confirmTitle: "OK", confirm: {}, cancel: {}) }
        let shortcuts = ShortcutsModel(defaults: SnapDefaults.make("stops-keys"))
        let prefs = SettingsPrefStore(defaults: SnapDefaults.make("stops-prefs"))
        check("shortcuts") { ShortcutsDialog(shortcuts: shortcuts, prefs: prefs) {} }
        let news = WhatsNewModel(version: "5.0.0", defaults: SnapDefaults.make("stops-news"))
        check("whats-new") { WhatsNewDialog(model: news) {} }
        let update = UpdateModel()
        check("update") { UpdateDialog(model: update) {} }
        let recap = RecapModel(usage: nil, feed: HistoryFeed())
        check("recap") { HistoryRecapView(recap: recap) {} }
        let drafts = DraftCenter(hub: hub)
        check("drafts") { DraftListDialog(center: drafts) { _ in } }
    }

    func testNewSession() {
        let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        let machines = [LaunchMachine(info: local, sessionCount: 1, projects: [LaunchProject(path: "/w/a", name: "a")])]
        let model = NewSessionModel(machines: machines, preferredProject: "/w/a", defaults: SnapDefaults.make("stops-launch"))
        check("new-session") { NewSessionSheet(model: model, create: { _ in }, dismiss: {}) }
    }
}
