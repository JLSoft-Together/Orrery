import XCTest
import OrreryBridge
@testable import FeatureLaunch

@MainActor
final class LaunchFixB7Tests: XCTestCase {
    private func machines() -> [LaunchMachine] {
        let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        return [LaunchMachine(info: local, sessionCount: 1, projects: ["/w/a", "/w/b"].map { LaunchProject(path: $0, name: $0) })]
    }

    private func item(_ n: Int, cwd: String) -> LaunchResumeItem {
        LaunchResumeItem(id: "s\(n)", title: "S\(n)", cwd: cwd, started: nil, command: "claude --resume s\(n)")
    }

    private func model(calls: Counter, stamp: Counter, loaded: Bool = true, retries: Counter = Counter()) -> NewSessionModel {
        let d = UserDefaults(suiteName: "fixb7-\(UUID().uuidString)")!
        let hooks = LaunchHooks(
            resume: { p in
                calls.n += 1
                return LaunchResumeList(items: [self.item(1, cwd: p)], loaded: loaded)
            },
            stamp: { stamp.n },
            retry: { retries.n += 1 }
        )
        return NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: d, hooks: hooks)
    }

    final class Counter { var n = 0 }

    func testResumeListIsCachedUntilStampOrProjectChanges() {
        let calls = Counter(), stamp = Counter()
        let m = model(calls: calls, stamp: stamp)
        for _ in 0..<20 { _ = m.resumeView }
        XCTAssertEqual(calls.n, 1)
        stamp.n += 1
        _ = m.resumeView
        XCTAssertEqual(calls.n, 2)
        m.projectPath = "/w/b"
        XCTAssertEqual(m.resumeView.rows.first?.cwd, "/w/b")
        XCTAssertEqual(calls.n, 3)
    }

    func testRetryClearsTimeoutAndCacheAndAsksHook() {
        let calls = Counter(), stamp = Counter(), retries = Counter()
        let m = model(calls: calls, stamp: stamp, loaded: false, retries: retries)
        XCTAssertFalse(m.resumeView.loaded)
        XCTAssertFalse(m.resumeView.isHidden)
        m.resumeTimedOut = true
        m.retryResume()
        XCTAssertFalse(m.resumeTimedOut)
        XCTAssertEqual(retries.n, 1)
        _ = m.resumeView
        XCTAssertEqual(calls.n, 2)
        XCTAssertEqual(LaunchResume.loadTimeout, 5)
    }

    func testProjectWithoutDefaultResetsTemplate() {
        let m = model(calls: Counter(), stamp: Counter())
        m.selectedTemplateId = "t1"
        m.projectPath = "/w/b"
        XCTAssertNil(m.selectedTemplateId)
    }
}
