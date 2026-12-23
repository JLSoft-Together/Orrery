import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureRail
@testable import FeatureInbox
@testable import FeatureOrbit

@MainActor
final class MonitorSceneTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)

    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func defaults() -> UserDefaults {
        UserDefaults(suiteName: "scene-mon-\(UUID().uuidString)")!
    }

    func testRail() async {
        await SceneHarness.run(SceneSpec(id: "rail", longText: true, width: 1280)) { _, _ in
            let m = RailModel(defaults: defaults(), gitFiles: nil)
            let now = Date()
            var inputs = [RailMachineInput(info: Self.local, state: MonitorState(snapshot: SampleData.snapshot(now: now)))]
            inputs += SampleData.peers(now: now).map { RailMachineInput(info: $0.info, state: $0.state) }
            m.update(inputs, noBranch: "-", now: now)
            let actions = RailActions(
                openSession: { _ in }, search: {}, inbox: {}, orbit: {}, settings: {}, help: {}, sessionMenu: { _ in [] }, projectMenu: { _ in [] },
                rename: { _, _ in }, bulkMenu: { _ in [] }, movePin: { _, _ in }
            )
            return HStack(spacing: 0) {
                RailView(model: m, selectedSession: nil, inboxSelected: false, loading: false, actions: actions)
                Spacer(minLength: 0)
            }
        }
    }

    func testInbox() async {
        await SceneHarness.run(SceneSpec(id: "inbox", longText: true)) { _, _ in
            let m = InboxModel()
            let now = Date()
            var inputs = [InboxMachineInput(info: Self.local, state: MonitorState(snapshot: SampleData.snapshot(now: now)), questions: SampleData.localQuestions())]
            for p in SampleData.peers(now: now) { inputs.append(InboxMachineInput(info: p.info, state: p.state, questions: p.questions)) }
            m.update(inputs, now: now)
            return InboxView(model: m, actions: InboxActions(answer: { _, _ in }, openPane: { _ in }))
        }
    }

    private func orbit(_ layout: OrbitLayout) -> some View {
        let m = OrbitModel(defaults: defaults())
        m.layout = layout
        let now = Calendar.current.startOfDay(for: Date()).addingTimeInterval(12 * 3_600)
        m.today = { now }
        var inputs = [OrbitMachineInput(info: Self.local, state: MonitorState(snapshot: SampleData.snapshot(now: now)))]
        for p in SampleData.peers(now: now) { inputs.append(OrbitMachineInput(info: p.info, state: p.state)) }
        m.update(inputs, pins: [], now: now)
        let actions = OrbitActions(open: { _ in }, viewChanges: { _ in }, menu: { _ in [] }, rename: { _, _ in }, togglePin: { _ in }, stop: { _ in }, dismiss: { _ in })
        return OrbitView(model: m, actions: actions, loading: false).environment(AgeClock(now: now))
    }

    func testOrbitGrid() async {
        await SceneHarness.run(SceneSpec(id: "orbit-grid", longText: true)) { _, _ in orbit(.grid) }
    }

    func testBoard() async {
        await SceneHarness.run(SceneSpec(id: "orbit-board", longText: true)) { _, _ in orbit(.board) }
    }
}
