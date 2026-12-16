import AppKit
import SwiftUI
import XCTest
@testable import OrreryUI

@MainActor
final class FocusA11yTests: XCTestCase {
    struct Node { var role: String; var label: String; var id: String }

    func collect(_ element: Any?, into out: inout [Node], depth: Int = 0) {
        guard depth < 24, let e = element as? NSObject else { return }
        let role = (e.value(forKey: "accessibilityRole") as? NSAccessibility.Role)?.rawValue ?? ""
        let label = (e.value(forKey: "accessibilityLabel") as? String) ?? ""
        let id = (e.value(forKey: "accessibilityIdentifier") as? String) ?? ""
        out.append(Node(role: role, label: label, id: id))
        let kids = (e.value(forKey: "accessibilityChildren") as? [Any]) ?? []
        for k in kids { collect(k, into: &out, depth: depth + 1) }
    }

    func mountAX<V: View>(_ view: V) async throws -> (NSWindow, [Node]) {
        _ = NSApplication.shared
        let (window, host) = TableHarness.mount(view, size: CGSize(width: 320, height: 160))
        window.isReleasedWhenClosed = false
        window.makeKeyAndOrderFront(nil)
        for _ in 0..<12 { try await Task.sleep(nanoseconds: 25_000_000) }
        if !window.isVisible { throw XCTSkip("no window server in this session") }
        NSApp.accessibilitySetValue(true, forAttribute: NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface"))
        var nodes: [Node] = []
        for _ in 0..<10 {
            nodes = []
            collect(host, into: &nodes)
            if nodes.count > 1 { break }
            try await Task.sleep(nanoseconds: 60_000_000)
        }
        return (window, nodes)
    }

    func testWrapIndexMatchesCoreRules() {
        XCTAssertEqual(FocusWrap.index(at: -1, step: 1, count: 4), 0)
        XCTAssertEqual(FocusWrap.index(at: -1, step: -1, count: 4), 3)
        XCTAssertEqual(FocusWrap.index(at: 3, step: 1, count: 4), 0)
        XCTAssertEqual(FocusWrap.index(at: 0, step: -1, count: 4), 3)
        XCTAssertEqual(FocusWrap.index(at: 1, step: 2, count: 4), 3)
        XCTAssertEqual(FocusWrap.index(at: 0, step: 1, count: 0), -1)
        XCTAssertEqual(FocusWrap.index(at: 2, step: -7, count: 4), 3)
    }

    func testAnnounceJoinsNonEmptyPartsAndSkipsEmpty() {
        var heard: [String] = []
        let old = A11yAnnounce.sink
        A11yAnnounce.sink = { heard.append($0) }
        defer { A11yAnnounce.sink = old }
        A11yAnnounce.post("Copied", nil)
        A11yAnnounce.post("Done", "3 files")
        A11yAnnounce.post(nil, "")
        XCTAssertEqual(heard, ["Copied", "Done. 3 files"])
    }

    func testKeyFocusDetectsCaptureAndReservingResponders() {
        final class Reserved: NSView, KeyReserving {}
        let capture = CaptureView()
        XCTAssertFalse(KeyFocus.capturing(capture))
        capture.active = true
        XCTAssertTrue(KeyFocus.capturing(capture))
        XCTAssertFalse(KeyFocus.capturing(NSView()))
        let parent = Reserved()
        let child = NSView()
        parent.addSubview(child)
        XCTAssertTrue(KeyFocus.reserving(child))
        XCTAssertFalse(KeyFocus.reserving(NSView()))
        XCTAssertFalse(KeyFocus.reserving(nil))
    }

    func testIconButtonExposesLabelAndHidesGlyph() async throws {
        let label = L.s("banner.close")
        let (window, nodes) = try await mountAX(IconButton(.close, label: label) {})
        defer { window.orderOut(nil) }
        XCTAssertTrue(nodes.contains { $0.role == "AXButton" && $0.label == label }, "\(nodes)")
        XCTAssertFalse(nodes.contains { $0.role == "AXImage" }, "\(nodes)")
    }

    func testKitButtonAndStandaloneIconAreLabelledOrHidden() async throws {
        let (window, nodes) = try await mountAX(VStack {
            KitButton("Save", id: "save") {}
            KitIcon(.check)
        })
        defer { window.orderOut(nil) }
        XCTAssertTrue(nodes.contains { $0.role == "AXButton" && ($0.label == "Save" || $0.id == "kit.button.save") }, "\(nodes)")
        XCTAssertFalse(nodes.contains { $0.role == "AXImage" && $0.label.isEmpty }, "\(nodes)")
    }

    func testEveryIconButtonCallSiteHasNonEmptyLabelKey() throws {
        let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Sources")
        let fm = FileManager.default
        var bad: [String] = []
        for case let url as URL in fm.enumerator(at: root, includingPropertiesForKeys: nil)! where url.pathExtension == "swift" {
            let text = try String(contentsOf: url, encoding: .utf8)
            for (i, line) in text.split(separator: "\n", omittingEmptySubsequences: false).enumerated() where line.contains("IconButton(.") {
                if line.contains("label: \"\"") || !line.contains("label:") && !line.contains("init(") { bad.append("\(url.lastPathComponent):\(i + 1)") }
            }
        }
        XCTAssertEqual(bad, [])
    }
}
