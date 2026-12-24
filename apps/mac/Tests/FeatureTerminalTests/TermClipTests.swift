import AppKit
import XCTest
import OrreryBridge
@testable import FeatureTerminal

final class TermClipTests: XCTestCase {
    func testFilesPasteAsQuotedPaths() {
        let urls = [URL(fileURLWithPath: "/tmp/a.txt"), URL(fileURLWithPath: "/tmp/my file.png")]
        XCTAssertEqual(TermClip.paths(urls), "/tmp/a.txt '/tmp/my file.png' ")
        XCTAssertNil(TermClip.paths([]))
    }

    func testLinkTextIsTheTarget() {
        XCTAssertEqual(TermClip.linkText(.url("https://a.dev/x")), "https://a.dev/x")
        XCTAssertEqual(TermClip.linkText(.file(path: "src/a.rs", line: 3, col: nil)), "src/a.rs")
    }

    func testAgentStartedInsideAShellGetsNewlineAndImageKey() {
        var c = TermKeyContext()
        c.agentInside = true
        c.clipboardImage = true
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: 36, mods: .shift), c), .send([0x0a]))
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: 36, mods: .control), c), .send([0x0a]))
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: 9, mods: .command), c), .send([0x16]))
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: 36, mods: []), c), .pass)
    }
}
