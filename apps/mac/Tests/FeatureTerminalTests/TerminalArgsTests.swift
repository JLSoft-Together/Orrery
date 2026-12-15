import XCTest
@testable import FeatureTerminal

final class TerminalArgsTests: XCTestCase {
    func testPlainShellHasNoArgs() {
        XCTAssertEqual(TerminalRegistry.args(command: nil, shell: "/bin/zsh"), [])
    }

    func testAgentCommandRunsThenFallsBackToShell() {
        XCTAssertEqual(TerminalRegistry.args(command: "claude", shell: "/bin/zsh"), ["-i", "-c", "claude; exec '/bin/zsh' -l"])
    }

    func testRejectsUnsafeCommand() {
        XCTAssertEqual(TerminalRegistry.args(command: "claude; rm -rf ~", shell: "/bin/zsh"), [])
    }
}
