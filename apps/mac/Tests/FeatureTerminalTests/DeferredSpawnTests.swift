import XCTest
import AppKit
@testable import FeatureTerminal

@MainActor
final class DeferredSpawnTests: XCTestCase {
    func testMaterializeWakesOnceAndClears() async {
        let reg = TerminalRegistry()
        let woke = expectation(description: "wake")
        var seen: [String] = []
        reg.onWake = { id in
            seen.append(id)
            woke.fulfill()
        }
        reg.deferSpawn(["a", "b"])
        XCTAssertTrue(reg.isParked("a"))
        XCTAssertEqual(reg.deferredIds, ["a", "b"])
        XCTAssertTrue(reg.materialize("a"))
        XCTAssertFalse(reg.materialize("a"))
        XCTAssertFalse(reg.isParked("a"))
        XCTAssertTrue(reg.isParked("b"))
        await fulfillment(of: [woke], timeout: 2)
        XCTAssertEqual(seen, ["a"])
        reg.close("b")
        XCTAssertFalse(reg.isParked("b"))
        XCTAssertTrue(reg.deferredIds.isEmpty)
    }

    func testAgentImagePasteKey() {
        var c = TermKeyContext()
        c.isShell = false
        c.clipboardImage = true
        let cmd = NSEvent.ModifierFlags.command
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: TermKeys.keyV, mods: cmd), c), .send([0x16]))
        c.clipboardImage = false
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: TermKeys.keyV, mods: cmd), c), .pass)
        c.clipboardImage = true
        c.isShell = true
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: TermKeys.keyV, mods: cmd), c), .pass)
        c.isShell = false
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: TermKeys.keyV, mods: [.command, .shift]), c), .pass)
    }

    func testHasImageSkipsFileCopies() {
        XCTAssertTrue(TermKeys.hasImage([.png]))
        XCTAssertFalse(TermKeys.hasImage([.string, .tiff]))
        XCTAssertFalse(TermKeys.hasImage([.fileURL, .tiff]))
        XCTAssertFalse(TermKeys.hasImage([.string]))
    }
}
