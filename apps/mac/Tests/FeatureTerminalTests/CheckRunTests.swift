import XCTest
@testable import FeatureTerminal

@MainActor
final class CheckRunTests: XCTestCase {
    func testCheckRunsOnceWithoutKeepingAShell() {
        XCTAssertEqual(TerminalRegistry.checkArgs(script: "make test"), ["-i", "-c", "make test"])
    }

    func testClosingTheTabReportsNoResultOnce() {
        let r = TerminalRegistry()
        var codes: [Int32?] = []
        r.runCheck("t1", script: "make") { codes.append($0) }
        XCTAssertEqual(r.pendingStartup("t1"), "make")
        r.close("t1")
        r.close("t1")
        XCTAssertEqual(codes, [nil])
    }
}
