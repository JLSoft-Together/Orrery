import AppKit
import SwiftUI
import XCTest
@testable import OrreryUI

@MainActor
final class DialogFocusTests: XCTestCase {
    @Observable
    final class Log {
        var pressed: [String] = []
        var dismissed = 0
        var shown = true
        var checked = false
    }

    struct FieldDialog: View {
        let log: Log
        @State var name = ""

        var body: some View {
            ZStack {
                Button("behind") {}.focusable(true)
                if log.shown {
                    DialogCard(.layouts, title: "T", dismiss: { log.dismissed += 1 }) {
                        KitTextField("ph", text: $name, autoFocus: true)
                        KitButton("Off", disabled: true) { log.pressed.append("off") }
                    } footer: {
                        KitButton("A") { log.pressed.append("a") }
                        KitButton("B") { log.pressed.append("b") }
                    }
                }
            }
        }
    }

    struct PlainDialog: View {
        let log: Log

        var body: some View {
            DialogCard(.layouts, title: "T", dismiss: { log.dismissed += 1 }) {
                KitText("body", .body)
            } footer: {
                KitButton("A") { log.pressed.append("a") }
                KitButton("B") { log.pressed.append("b") }
            }
        }
    }

    final class Rig {
        let window: NSWindow
        let host: NSHostingView<AnyView>

        init(_ window: NSWindow, _ host: NSHostingView<AnyView>) {
            self.window = window
            self.host = host
        }

        @MainActor
        func settle() async throws {
            for _ in 0..<12 { try await Task.sleep(nanoseconds: 25_000_000) }
        }

        @MainActor
        func key(_ chars: String, _ code: UInt16, _ flags: NSEvent.ModifierFlags = []) async throws {
            for type in [NSEvent.EventType.keyDown, .keyUp] {
                let e = NSEvent.keyEvent(with: type, location: .zero, modifierFlags: flags, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber, context: nil, characters: chars, charactersIgnoringModifiers: chars, isARepeat: false, keyCode: code)!
                NSApp.sendEvent(e)
            }
            try await settle()
        }

        @MainActor
        func tab(back: Bool = false) async throws {
            try await key("\t", 48, back ? .shift : [])
        }

        @MainActor
        func focused() -> [String] {
            var out: [String] = []
            walk(host, &out, 0)
            return out.filter { !$0.isEmpty }
        }

        @MainActor
        private func walk(_ element: Any?, _ out: inout [String], _ depth: Int) {
            guard depth < 24, let e = element as? NSObject else { return }
            if e.responds(to: NSSelectorFromString("isAccessibilityFocused")), (e.value(forKey: "accessibilityFocused") as? Bool) == true {
                out.append((e.value(forKey: "accessibilityLabel") as? String) ?? "")
            }
            for k in (e.value(forKey: "accessibilityChildren") as? [Any]) ?? [] { walk(k, &out, depth + 1) }
        }

        var editing: Bool { (window.firstResponder as? NSTextView)?.isFieldEditor == true }
    }

    func rig<V: View>(_ view: V) async throws -> Rig {
        _ = NSApplication.shared
        let (window, host) = TableHarness.mount(view.frame(width: 800, height: 600), size: CGSize(width: 800, height: 600))
        window.isReleasedWhenClosed = false
        window.makeKeyAndOrderFront(nil)
        if !window.isVisible { throw XCTSkip("no window server in this session") }
        NSApp.accessibilitySetValue(true, forAttribute: NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface"))
        let r = Rig(window, host)
        try await r.settle()
        return r
    }

    func testOrderGoesRowByRowFromTheTop() {
        let frames = [CGRect(x: 200, y: 10, width: 40, height: 24), CGRect(x: 10, y: 100, width: 40, height: 24), CGRect(x: 10, y: 12, width: 40, height: 28)]
        XCTAssertEqual(DialogOrder.order(frames), [1, 2, 0])
        XCTAssertEqual(DialogOrder.order([]), [])
    }

    func testTabCyclesInsideTheDialogAndSkipsDisabledControls() async throws {
        let log = Log()
        let r = try await rig(FieldDialog(log: log))
        defer { r.window.orderOut(nil) }
        XCTAssertTrue(r.editing)
        try await r.tab()
        XCTAssertEqual(r.focused(), ["A"])
        try await r.tab()
        XCTAssertEqual(r.focused(), ["B"])
        try await r.tab()
        XCTAssertTrue(r.editing)
        try await r.tab(back: true)
        XCTAssertEqual(r.focused(), ["B"])
        try await r.tab(back: true)
        XCTAssertEqual(r.focused(), ["A"])
        XCTAssertEqual(log.pressed, [])
    }

    func testSpacePressesTheFocusedButtonAndEscapeDismisses() async throws {
        let log = Log()
        let r = try await rig(FieldDialog(log: log))
        defer { r.window.orderOut(nil) }
        try await r.tab()
        try await r.key(" ", 49)
        XCTAssertEqual(log.pressed, ["a"])
        try await r.key("\u{1b}", 53)
        XCTAssertEqual(log.dismissed, 1)
    }

    func testDialogWithoutFieldTakesKeysAndReturnsFocusWhenClosed() async throws {
        let log = Log()
        let r = try await rig(PlainDialog(log: log))
        defer { r.window.orderOut(nil) }
        XCTAssertTrue(r.window.firstResponder is DialogKeyView)
        XCTAssertEqual(r.focused().filter { $0 == "A" || $0 == "B" }, [])
        try await r.key("\u{1b}", 53)
        XCTAssertEqual(log.dismissed, 1)
        try await r.tab()
        XCTAssertEqual(r.focused(), ["A"])
    }

    func testClosingRestoresThePreviousResponder() async throws {
        let log = Log()
        log.shown = false
        let outside = NSTextField(string: "x")
        let r = try await rig(FieldDialog(log: log))
        defer { r.window.orderOut(nil) }
        outside.frame = CGRect(x: 0, y: 0, width: 60, height: 20)
        let container = NSView(frame: r.host.frame)
        r.window.contentView = container
        container.addSubview(r.host)
        container.addSubview(outside)
        try await r.settle()
        r.window.makeFirstResponder(outside)
        log.shown = true
        try await r.settle()
        XCTAssertFalse(outside.currentEditor() != nil)
        log.shown = false
        try await r.settle()
        XCTAssertNotNil(outside.currentEditor())
    }
}

@MainActor
final class FocusFallbackTests: XCTestCase {
    func testFocusCountsAsLostOnlyWhenItFellBack() {
        _ = NSApplication.shared
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 100, height: 100), styleMask: [.titled], backing: .buffered, defer: true)
        window.isReleasedWhenClosed = false
        let container = NSView()
        let previous = NSView()
        let elsewhere = NSView()
        container.addSubview(previous)
        container.addSubview(elsewhere)
        window.contentView = container
        XCTAssertTrue(FocusMemory.fellBack(nil, from: previous, in: window))
        XCTAssertTrue(FocusMemory.fellBack(window, from: previous, in: window))
        XCTAssertTrue(FocusMemory.fellBack(container, from: previous, in: window))
        XCTAssertTrue(FocusMemory.fellBack(NSView(), from: previous, in: window))
        XCTAssertFalse(FocusMemory.fellBack(elsewhere, from: previous, in: window))
        XCTAssertFalse(FocusMemory.fellBack(previous, from: previous, in: window))
    }
}
