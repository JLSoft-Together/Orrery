import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureRail

@MainActor
final class ShellSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    func testAppRailBesideSessionRail() async {
        await SceneHarness.run(SceneSpec(id: "app-rail", longText: true, width: 1280)) { _, _ in
            let m = RailModel(defaults: UserDefaults(suiteName: "scene-apprail-\(UUID().uuidString)")!, gitFiles: nil)
            let now = Date()
            let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
            m.update([RailMachineInput(info: local, state: MonitorState(snapshot: SampleData.snapshot(now: now)))], noBranch: "-", now: now)
            let actions = RailActions(openSession: { _ in }, search: {}, inbox: {}, settings: {}, help: {})
            return HStack(spacing: 0) {
                AppRailView(selected: AppRailStops.workspace.id, waiting: 2) { _ in }
                RailView(model: m, selectedSession: nil, inboxSelected: false, loading: false, actions: actions, showsPages: false)
                Spacer(minLength: 0)
            }
        }
    }
}
