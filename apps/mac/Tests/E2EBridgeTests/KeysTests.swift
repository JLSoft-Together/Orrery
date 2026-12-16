import AppKit
import XCTest
@testable import E2EBridge

final class KeysTests: XCTestCase {
    func testParsesModifiersAndKey() throws {
        let k = try E2EKeyCombo.parse("Cmd+Shift+P")
        XCTAssertEqual(k.mods, [.command, .shift])
        XCTAssertEqual(k.keyCode, 35)
        XCTAssertEqual(k.charsPlain, "p")
        let c = try E2EKeyCombo.parse("Ctrl+K")
        XCTAssertEqual(c.mods, [.control])
        XCTAssertEqual(c.keyCode, 40)
        XCTAssertEqual(c.chars, "k")
    }

    func testNamedAndFunctionKeys() throws {
        XCTAssertEqual(try E2EKeyCombo.parse("Alt+ArrowLeft").keyCode, 123)
        XCTAssertEqual(try E2EKeyCombo.parse("Enter").keyCode, 36)
        XCTAssertEqual(try E2EKeyCombo.parse("Escape").chars, "\u{1b}")
        XCTAssertEqual(try E2EKeyCombo.parse("F1").keyCode, 122)
        XCTAssertEqual(try E2EKeyCombo.parse("F12").keyCode, 111)
        XCTAssertEqual(try E2EKeyCombo.parse("Cmd+Plus").mods, [.command, .shift])
    }

    func testRejectsBadCombos() {
        for bad in ["", "Hyper+K", "Cmd+", "Cmd+Nope", "F13"] {
            XCTAssertThrowsError(try E2EKeyCombo.parse(bad), bad) { XCTAssertEqual(($0 as? E2EFailure)?.code, .badArgs) }
        }
    }

    func testModifierNames() throws {
        XCTAssertEqual(try E2EKeyCombo.modifiers(["shift", "Cmd"]), [.shift, .command])
        XCTAssertThrowsError(try E2EKeyCombo.modifiers(["fn"]))
    }

    @MainActor
    func testBuildsDownAndUpEvents() throws {
        let events = try E2EKeyCombo.parse("Cmd+K").events(windowNumber: 0)
        XCTAssertEqual(events.map(\.type), [.keyDown, .keyUp])
        XCTAssertEqual(events[0].keyCode, 40)
        XCTAssertTrue(events[0].modifierFlags.contains(.command))
    }
}
