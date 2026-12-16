import AppKit
import SwiftUI
import XCTest
import OrreryBridge
@testable import OrreryUI

@MainActor
enum AXProbe {
    struct Node { var role: String; var label: String; var value: String; var id: String }

    static func collect(_ element: Any?, into out: inout [Node], depth: Int = 0) {
        guard depth < 24, let e = element as? NSObject else { return }
        let role = (e.value(forKey: "accessibilityRole") as? NSAccessibility.Role)?.rawValue ?? ""
        let label = (e.value(forKey: "accessibilityLabel") as? String) ?? ""
        let raw = e.value(forKey: "accessibilityValue")
        let value = (raw as? String) ?? (e.value(forKey: "accessibilityValueDescription") as? String) ?? raw.map { "\($0)" } ?? ""
        let id = (e.value(forKey: "accessibilityIdentifier") as? String) ?? ""
        out.append(Node(role: role, label: label, value: value, id: id))
        for k in (e.value(forKey: "accessibilityChildren") as? [Any]) ?? [] { collect(k, into: &out, depth: depth + 1) }
    }

    static func mount<V: View>(_ view: V) async throws -> (NSWindow, [Node]) {
        _ = NSApplication.shared
        let (window, host) = TableHarness.mount(view, size: CGSize(width: 360, height: 200))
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
}

@MainActor
final class A11yKitTests: XCTestCase {
    func testToneLabelOnlyForMeaningfulStatuses() {
        XCTAssertEqual(A11yText.tone(.status(.error)), L.s("status.error"))
        XCTAssertEqual(A11yText.tone(.status(.waiting)), L.s("status.waiting"))
        XCTAssertEqual(A11yText.tone(.status(.done)), L.s("status.done"))
        XCTAssertNil(A11yText.tone(.status(.idle)))
        XCTAssertNil(A11yText.tone(.status(.unknown)))
        XCTAssertNil(A11yText.tone(.accent))
        XCTAssertNil(A11yText.tone(.secondary))
    }

    func testAnnouncesOnlyErrorAndWaiting() {
        XCTAssertTrue(A11yText.announces(.status(.error)))
        XCTAssertTrue(A11yText.announces(.status(.waiting)))
        XCTAssertFalse(A11yText.announces(.status(.done)))
        XCTAssertFalse(A11yText.announces(.accent))
    }

    func testStatusSummaryCountsAllAndOrdersBySeverity() {
        let all: [SessionStatus] = [.working, .error, .working, .waiting, .done]
        XCTAssertEqual(
            A11yText.statusSummary(all),
            "1 \(L.s("status.error")), 1 \(L.s("status.waiting")), 2 \(L.s("status.working")), 1 \(L.s("status.done"))"
        )
        XCTAssertEqual(A11yText.statusSummary([]), "")
    }

    func testTimelineValueCarriesStatusOpenAndFailures() {
        let spec = TimelineSpec(start: 0, end: 1, status: .working, open: true, marks: [TimelineMark(at: 0.2, failed: true), TimelineMark(at: 0.5, failed: false)])
        let text = A11yText.timeline(spec)
        XCTAssertTrue(text.contains(L.s("status.working")))
        XCTAssertTrue(text.contains(L.s("kit.timeline.open")))
        XCTAssertTrue(text.contains(L.f("kit.timeline.failed", 1)))
        let closed = A11yText.timeline(TimelineSpec(start: 0, end: 1, status: .done, open: false))
        XCTAssertEqual(closed, L.s("status.done"))
    }

    func testPercentClamps() {
        XCTAssertEqual(A11yText.percent(0.456), "46%")
        XCTAssertEqual(A11yText.percent(-1), "0%")
        XCTAssertEqual(A11yText.percent(7), "100%")
    }

    func testJoinedSkipsEmptyAndNil() {
        XCTAssertEqual(A11yText.joined(nil, "", "a", "b"), "a, b")
        XCTAssertEqual(A11yText.joined(nil, nil), "")
    }

    func testFoldValue() {
        XCTAssertNil(A11yText.fold(nil))
        XCTAssertEqual(A11yText.fold(true), L.s("control.expanded"))
        XCTAssertEqual(A11yText.fold(false), L.s("control.collapsed"))
    }

    func testRegionFallsBackToNameWhenNoKey() {
        XCTAssertEqual(A11yText.region("zz-unknown-region"), "zz-unknown-region")
        XCTAssertNotEqual(A11yText.region("git.log"), "git.log")
    }

    func testKnownRegionNamesAreLocalised() {
        for n in ["git.log", "git.log.files", "files", "disk", "history", "log"] {
            XCTAssertNotEqual(A11yText.region(n), A11yText.regionKey(n), n)
            XCTAssertFalse(A11yText.region(n).hasPrefix("kit.region"), n)
        }
    }

    func testCatalogHasEnAndViForA11yKeys() throws {
        let url = kitRoot().deletingLastPathComponent().appendingPathComponent("Resources/Localizable.xcstrings")
        let json = try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any]
        let strings = try XCTUnwrap(json?["strings"] as? [String: Any])
        let keys = [
            "kit.timeline.label", "kit.timeline.open", "kit.timeline.failed", "kit.count.label", "kit.meter.label",
            "kit.progress.label", "kit.log.label", "kit.code.label", "kit.dialog.hint", "kit.region.git.log",
            "kit.region.git.log.files", "kit.region.log", "kit.region.files", "kit.region.disk", "kit.region.history",
            "status.error", "status.waiting", "status.working", "status.done", "control.expanded", "control.collapsed",
            "control.on", "control.off", "rail.expand", "rail.collapse", "banner.close", "field.clear", "state.loading",
        ]
        for k in keys {
            let entry = try XCTUnwrap(strings[k] as? [String: Any], k)
            let loc = try XCTUnwrap(entry["localizations"] as? [String: Any], k)
            for lang in ["en", "vi"] {
                let unit = (loc[lang] as? [String: Any])?["stringUnit"] as? [String: Any]
                XCTAssertFalse((unit?["value"] as? String ?? "").isEmpty, "\(k) \(lang)")
            }
        }
    }

    func testEveryCanvasInKitIsLabelledOrHidden() throws {
        var bad: [String] = []
        for url in swiftFiles(kitRoot()) {
            let text = try String(contentsOf: url, encoding: .utf8)
            if text.contains("Canvas {") || text.contains("Canvas(") {
                if !text.contains("accessibilityHidden") && !text.contains("accessibilityLabel") { bad.append(url.lastPathComponent) }
            }
        }
        XCTAssertEqual(bad, [])
    }

    func testDecorativeKitIconIsHiddenButStatusIconIsNot() async throws {
        let (window, nodes) = try await AXProbe.mount(HStack {
            KitIcon(.check)
            StatusIcon(.error)
        })
        defer { window.orderOut(nil) }
        XCTAssertTrue(nodes.contains { $0.label == L.s("status.error") }, "\(nodes)")
        XCTAssertFalse(nodes.contains { $0.role == "AXImage" && $0.label.isEmpty }, "\(nodes)")
    }

    func testBannerExposesToneLabelNotOnlyColour() async throws {
        let (window, nodes) = try await AXProbe.mount(Banner(.info, title: "Disk full", tone: .status(.error)) {})
        defer { window.orderOut(nil) }
        XCTAssertTrue(nodes.contains { $0.label == L.s("status.error") }, "\(nodes)")
    }

    func testMeterAndProgressExposeLabelAndPercent() async throws {
        let (window, nodes) = try await AXProbe.mount(VStack {
            Meter(fraction: 0.5, tone: .accent)
            ProgressBar(fraction: 0.25)
        })
        defer { window.orderOut(nil) }
        XCTAssertTrue(nodes.contains { $0.label == L.s("kit.meter.label") && $0.value == "50%" }, "\(nodes)")
        XCTAssertTrue(nodes.contains { $0.label == L.s("kit.progress.label") && $0.value == "25%" }, "\(nodes)")
    }

    func testStatusDotsSpeakCounts() async throws {
        let (window, nodes) = try await AXProbe.mount(StatusDots([.working, .working, .waiting], limit: 2))
        defer { window.orderOut(nil) }
        XCTAssertTrue(nodes.contains { $0.label == A11yText.statusSummary([.working, .working, .waiting]) }, "\(nodes)")
    }

    func testChipAndCountBadgeAreSingleLabelledElements() async throws {
        let (window, nodes) = try await AXProbe.mount(HStack {
            Chip("Main", icon: .info, tone: .status(.error))
            CountBadge(3)
        })
        defer { window.orderOut(nil) }
        XCTAssertTrue(nodes.contains { $0.label == "\(L.s("status.error")), Main" }, "\(nodes)")
        XCTAssertTrue(nodes.contains { $0.label == A11yText.count(3) }, "\(nodes)")
    }

    func testListRowReportsExpandedValueAndFoldAction() async throws {
        let (window, nodes) = try await AXProbe.mount(ListRow("Folder", fold: true, onTap: {}, leading: { EmptyView() }, trailing: { EmptyView() }))
        defer { window.orderOut(nil) }
        XCTAssertTrue(nodes.contains { $0.label.contains("Folder") && $0.value == L.s("control.expanded") }, "\(nodes)")
    }

    private func kitRoot() -> URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Sources/OrreryUI/Kit")
    }

    private func swiftFiles(_ root: URL) -> [URL] {
        var out: [URL] = []
        for case let url as URL in FileManager.default.enumerator(at: root, includingPropertiesForKeys: nil)! where url.pathExtension == "swift" { out.append(url) }
        return out
    }
}
