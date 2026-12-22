import XCTest
@testable import FeatureTerminal

@MainActor
final class StartupScriptTests: XCTestCase {
    func testScriptRunsThenKeepsALoginShell() {
        XCTAssertEqual(TerminalRegistry.startupArgs(script: "npm ci && make", shell: "/bin/zsh"), ["-i", "-c", "npm ci && make; exec '/bin/zsh' -l"])
        XCTAssertTrue(TerminalRegistry.args(command: "npm ci && make", shell: "/bin/zsh").isEmpty)
    }

    func testScriptIsDroppedWhenTheTabCloses() {
        let r = TerminalRegistry()
        r.runOnStart("t1", script: "make")
        XCTAssertEqual(r.pendingStartup("t1"), "make")
        r.close("t1")
        XCTAssertNil(r.pendingStartup("t1"))
    }
}
