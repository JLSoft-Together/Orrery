import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureRail
@testable import FeatureInbox
@testable import FeatureWorkspace

@MainActor
final class AdoptSceneTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)

    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func flow(_ stage: String, _ id: String) -> AdoptFlow {
        AdoptFlow(flow: id, terminalId: id, sessionId: "s", preset: "claude", cwd: "/w/app", title: "Fix login crash", stage: stage, reason: nil, fresh: false)
    }

    private func railModel() -> RailModel {
        let m = RailModel(defaults: SnapDefaults.make("adopt-rail"), gitFiles: nil)
        let now = Date()
        let state = MonitorState(snapshot: SampleData.snapshot(now: now))
        m.external = Set(state.terminals.keys)
        m.update([RailMachineInput(info: Self.local, state: state)], noBranch: "-", now: now)
        return m
    }

    func testRail() async {
        await SceneHarness.run(SceneSpec(id: "adopt-rail", longText: true)) { _, _ in
            let actions = RailActions(openSession: { _ in }, search: {}, inbox: {}, settings: {}, help: {})
            return HStack(spacing: 0) {
                RailView(model: railModel(), selectedSession: nil, inboxSelected: false, loading: false, actions: actions, showsPages: false)
                Spacer(minLength: 0)
            }
        }
    }

    func testInbox() async {
        await SceneHarness.run(SceneSpec(id: "adopt-inbox", longText: true)) { _, _ in
            let m = InboxModel()
            let now = Date()
            let state = MonitorState(snapshot: SampleData.snapshot(now: now))
            m.external = Set(state.terminals.keys)
            m.update([InboxMachineInput(info: Self.local, state: state, questions: SampleData.localQuestions())], now: now)
            return InboxView(model: m, actions: InboxActions(answer: { _, _ in }, openPane: { _ in }))
        }
    }

    func testBanners() async {
        await SceneHarness.run(SceneSpec(id: "adopt-banner", longText: true, width: 640, height: 220)) { _, _ in
            VStack(spacing: Space.sm) {
                AdoptBanner(flow: flow("waiting", "a"), name: "Fix login crash") {}
                AdoptBanner(flow: flow("asking", "b"), name: "Fix login crash") {}
                AdoptBanner(flow: flow("stopping", "c"), name: "Fix login crash") {}
            }
            .padding(Space.md)
        }
    }

    func testConfirm() async {
        for plan in [AdoptPlan.idle, .asking] {
            await SceneHarness.run(SceneSpec(id: "adopt-confirm-\(plan.rawValue)", longText: true, width: 640, height: 420)) { _, _ in
                ConfirmCard(
                    .jump, title: AdoptCopy.title(plan, name: "Fix login crash"), message: AdoptCopy.body(plan, fresh: true),
                    confirmTitle: AdoptCopy.confirm(plan), destructive: false, confirm: {}, cancel: {}
                )
            }
        }
    }
}

extension AdoptSceneTests {
    func testPaneHead() async {
        await SceneHarness.run(SceneSpec(id: "adopt-panehead", longText: true, width: 640, height: 120, settle: 0.4)) { _, _ in
            let model = WorkspaceModel(defaults: SnapDefaults.make("adopt-head"))
            model.layout = WorkspaceLayout()
            model.layout.openSession(SessionRef(id: "t1"), title: "Fix login crash", cwd: "/w/app")
            let hooks = WorkspaceHooks(
                header: { _ in
                    var info = PaneHeaderInfo(machine: "Local Mac", project: "orrery", branch: "main", status: .idle, changes: 4)
                    info.external = true
                    return info
                },
                tabStatus: { _ in .idle }, newShell: {}, splitRight: {}, closeTab: { _ in }
            )
            return WorkspaceView(model: model, hooks: hooks) { _, _ in Color.clear }
        }
    }
}
