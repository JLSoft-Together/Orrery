import XCTest
import AppKit
import SwiftUI
@testable import OrreryUI

final class PaletteKeysTests: XCTestCase {
    func testSelectorsMapToKeys() {
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.moveDown(_:))), .down)
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.moveUp(_:))), .up)
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.insertNewline(_:))), .submit)
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.cancelOperation(_:))), .cancel)
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.scrollPageDown(_:))), .pageDown)
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.moveLeft(_:))), .left)
        XCTAssertNil(FieldKey.from(#selector(NSResponder.moveWordLeft(_:))))
    }

    func testCursorWrapsAndPages() {
        var c = PaletteCursor()
        XCTAssertTrue(c.handle(.up, count: 3))
        XCTAssertEqual(c.index, 2)
        XCTAssertTrue(c.handle(.down, count: 3))
        XCTAssertEqual(c.index, 0)
        c.handle(.pageDown, count: 20)
        XCTAssertEqual(c.index, PaletteCursor.page)
        c.handle(.pageUp, count: 20)
        XCTAssertEqual(c.index, 0)
        XCTAssertFalse(c.handle(.submit, count: 3))
        XCTAssertTrue(c.handle(.down, count: 0))
        c = PaletteCursor(index: 9)
        c.clamp(count: 4)
        XCTAssertEqual(c.index, 3)
    }

    @MainActor
    func testFieldEditorArrowsReachPalette() {
        var text = ""
        var got: [FieldKey] = []
        let coordinator = KeyFieldCoordinator(text: Binding(get: { text }, set: { text = $0 })) { key in
            got.append(key)
            return key != .submit
        }
        let field = NSTextField()
        let editor = NSTextView()
        XCTAssertTrue(coordinator.control(field, textView: editor, doCommandBy: #selector(NSResponder.moveDown(_:))))
        XCTAssertTrue(coordinator.control(field, textView: editor, doCommandBy: #selector(NSResponder.moveUp(_:))))
        XCTAssertFalse(coordinator.control(field, textView: editor, doCommandBy: #selector(NSResponder.insertNewline(_:))))
        XCTAssertFalse(coordinator.control(field, textView: editor, doCommandBy: #selector(NSResponder.deleteBackward(_:))))
        XCTAssertEqual(got, [.down, .up, .submit])
        field.stringValue = "abc"
        coordinator.controlTextDidChange(Notification(name: NSControl.textDidChangeNotification, object: field))
        XCTAssertEqual(text, "abc")
    }

    @MainActor
    func testArrowKeysThroughRealFieldEditor() throws {
        var got: [FieldKey] = []
        _ = NSApplication.shared
        var text = ""
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 300, height: 60), styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let field = FocusingTextField(frame: NSRect(x: 0, y: 0, width: 280, height: 24))
        let coordinator = KeyFieldCoordinator(text: Binding(get: { text }, set: { text = $0 })) { got.append($0); return true }
        field.delegate = coordinator
        window.contentView?.addSubview(field)
        XCTAssertTrue(window.makeFirstResponder(field))
        let editor = try XCTUnwrap(window.fieldEditor(false, for: field) as? NSTextView)
        editor.doCommand(by: #selector(NSResponder.moveDown(_:)))
        editor.doCommand(by: #selector(NSResponder.moveDown(_:)))
        editor.doCommand(by: #selector(NSResponder.moveUp(_:)))
        XCTAssertEqual(got, [.down, .down, .up])
        window.close()
    }
}
