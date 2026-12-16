import AppKit
import SwiftUI
import XCTest
import OrreryBridge
@testable import E2EBridge

@MainActor
final class Counter: NSObject {
    var n = 0
    @objc func bump() { n += 1 }
}

@MainActor
final class AppKitUITests: XCTestCase {
    var window: NSWindow!
    let counter = Counter()
    var out: URL!

    override func setUp() async throws {
        _ = NSApplication.shared
        out = FileManager.default.temporaryDirectory.appendingPathComponent("e2e-ax-\(UUID().uuidString)", isDirectory: true)
        window = NSWindow(contentRect: NSRect(x: 80, y: 120, width: 360, height: 240), styleMask: [.titled, .closable], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let host = NSHostingView(rootView: VStack {
            Button("Go") { MainActor.assumeIsolated { self.counter.bump() } }.accessibilityIdentifier("kit.button.go")
            Text("Hello world").accessibilityIdentifier("kit.text.hello")
            Button("Nope") {}.disabled(true).accessibilityIdentifier("kit.button.nope")
        }.padding(20))
        window.contentView = host
        window.makeKeyAndOrderFront(nil)
        for _ in 0..<20 { try await Task.sleep(nanoseconds: 25_000_000) }
        if !window.isVisible { throw XCTSkip("no window server in this session") }
    }

    override func tearDown() async throws {
        window?.orderOut(nil)
        window = nil
        try? FileManager.default.removeItem(at: out)
    }

    func testSnapshotListsKitIdsWithRolesAndBounds() throws {
        let ui = AppKitUI(outDir: out)
        let root = try ui.snapshot()
        XCTAssertEqual(root.id, "window")
        let ids = root.flat.map(\.id)
        XCTAssertTrue(ids.contains("kit.button.go"), "\(ids)")
        let go = try XCTUnwrap(root.flat.first { $0.id == "kit.button.go" })
        XCTAssertEqual(go.role, "button")
        XCTAssertEqual(go.label, "Go")
        XCTAssertTrue(go.visible)
        XCTAssertGreaterThan(go.bounds.w, 10)
        XCTAssertTrue(root.bounds.contains(go.bounds))
        let nope = try XCTUnwrap(root.flat.first { $0.id == "kit.button.nope" })
        XCTAssertFalse(nope.enabled)
    }

    func testClickDeliversToControl() async throws {
        let ui = AppKitUI(outDir: out)
        _ = try ui.click(id: "kit.button.go", button: nil, count: 1, mods: [])
        try await Task.sleep(nanoseconds: 100_000_000)
        XCTAssertEqual(counter.n, 1)
        XCTAssertThrowsError(try ui.click(id: "kit.button.nope", button: nil, count: 1, mods: [])) { XCTAssertEqual(($0 as? E2EFailure)?.code, .disabled) }
        XCTAssertThrowsError(try ui.click(id: "kit.button.missing", button: nil, count: 1, mods: [])) { XCTAssertEqual(($0 as? E2EFailure)?.code, .notFound) }
    }

    func testScreenshotWritesPngAndElementCrop() throws {
        let ui = AppKitUI(outDir: out)
        let full = try ui.screenshot(target: "window", id: nil, scale: nil, name: "full/shot")
        let path = try XCTUnwrap(full["path"]?.string)
        XCTAssertTrue(path.hasSuffix("full_shot.png"))
        XCTAssertTrue(FileManager.default.fileExists(atPath: path))
        let el = try ui.screenshot(target: "element", id: "kit.button.go", scale: 1, name: "el")
        XCTAssertLessThan(try XCTUnwrap(el["w"]?.number), try XCTUnwrap(full["w"]?.number))
        XCTAssertThrowsError(try ui.screenshot(target: "element", id: nil, scale: nil, name: "x"))
    }

    func testTypeAndKeyReachTheFirstResponder() throws {
        let field = NSTextField(frame: NSRect(x: 10, y: 10, width: 200, height: 24))
        window.contentView?.addSubview(field)
        field.setAccessibilityIdentifier("kit.input.name")
        window.makeFirstResponder(field)
        let ui = AppKitUI(outDir: out)
        try ui.type(text: "héllo", id: nil)
        XCTAssertEqual(field.stringValue, "héllo")
        try ui.key(combo: "Backspace", id: nil)
        XCTAssertEqual(field.stringValue, "héll")
        window.makeFirstResponder(nil)
        XCTAssertThrowsError(try ui.type(text: "x", id: nil)) { XCTAssertEqual(($0 as? E2EFailure)?.code, .notFound) }
    }

    func testAgentFocusBlocksInputWithoutId() {
        let ui = AppKitUI(outDir: out, agentFocusProbe: { true })
        XCTAssertThrowsError(try ui.type(text: "x", id: nil)) { XCTAssertEqual(($0 as? E2EFailure)?.code, .forbidden) }
        XCTAssertThrowsError(try ui.key(combo: "Enter", id: nil)) { XCTAssertEqual(($0 as? E2EFailure)?.code, .forbidden) }
    }

    func testWindowResize() throws {
        let ui = AppKitUI(outDir: out)
        let before = window.frame.size
        try ui.window(op: "resize", w: 500, h: 400)
        XCTAssertEqual(window.frame.width, 500, accuracy: 1)
        XCTAssertNotEqual(window.frame.size, before)
        XCTAssertThrowsError(try ui.window(op: "spin", w: nil, h: nil))
    }
}
