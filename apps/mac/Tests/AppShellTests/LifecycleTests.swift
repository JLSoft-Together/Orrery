import XCTest
@testable import AppShell
@preconcurrency import OrreryFFI

final class LifecycleTests: XCTestCase {
    func testQuitWaitsForTheCoreOnlyOnce() {
        XCTAssertEqual(CoreLifecycle.decide(quitting: false, hasHost: true), .later)
        XCTAssertEqual(CoreLifecycle.decide(quitting: false, hasHost: false), .now)
        XCTAssertEqual(CoreLifecycle.decide(quitting: true, hasHost: true), .ignore)
    }

    func testSingleInstanceSeesOnlyOtherCopiesOfTheSameBundle() {
        let running: [(pid: Int32, bundle: String?)] = [(1, "dev.ccm.orrery.shell.dev"), (2, "dev.ccm.orrery.shell"), (3, "dev.ccm.orrery.shell.dev"), (4, nil)]
        XCTAssertEqual(SingleInstance.others(running, me: 1, bundle: "dev.ccm.orrery.shell.dev"), [3])
        XCTAssertEqual(SingleInstance.others(running, me: 3, bundle: "dev.ccm.orrery.shell.dev"), [1])
        XCTAssertEqual(SingleInstance.others([(9, "dev.ccm.monitor")], me: 1, bundle: "dev.ccm.orrery.shell.dev"), [])
    }

    func testDialogIndexFallsBackToCancel() {
        XCTAssertEqual(MacDialogs.index(0, count: 2, cancel: 1), 0)
        XCTAssertEqual(MacDialogs.index(1, count: 2, cancel: 0), 1)
        XCTAssertEqual(MacDialogs.index(5, count: 2, cancel: 1), 1)
        XCTAssertEqual(MacDialogs.index(-1000, count: 2, cancel: 1), 1)
    }

    func testUserDirsResolve() {
        XCTAssertEqual(MacDialogs.userDir(.home), FileManager.default.homeDirectoryForCurrentUser.path)
        XCTAssertNotNil(MacDialogs.userDir(.download))
        XCTAssertTrue(MacDialogs.contentTypes([.init(name: "img", extensions: ["png", "*"])]).count == 1)
    }

    func testMainHopRunsOnMainFromABackgroundThread() async {
        let onMain = await Task.detached { MainHop.run { Thread.isMainThread } }.value
        XCTAssertTrue(onMain)
    }
}
