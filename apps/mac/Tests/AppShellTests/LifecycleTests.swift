import XCTest
@testable import AppShell
@preconcurrency import OrreryFFI

final class LifecycleTests: XCTestCase {
    func testQuitWaitsForTheCoreOnlyOnce() {
        XCTAssertEqual(CoreLifecycle.decide(quitting: false, hasHost: true), .later)
        XCTAssertEqual(CoreLifecycle.decide(quitting: false, hasHost: false), .now)
        XCTAssertEqual(CoreLifecycle.decide(quitting: true, hasHost: true), .ignore)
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
