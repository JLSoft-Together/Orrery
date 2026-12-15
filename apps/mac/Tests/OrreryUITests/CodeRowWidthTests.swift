import XCTest
import SwiftUI
import AppKit
import OrreryBridge
@testable import OrreryUI

@MainActor
final class CodeRowWidthTests: XCTestCase {
    func widths(wrap: Bool, lines: [CodeLine], viewport: CGFloat) -> [Int: CGFloat] {
        var seen: [Int: CGFloat] = [:]
        let store = ThemeStore(defaults: UserDefaults(suiteName: "rows-\(UUID().uuidString)")!, override: ThemeId.galaxy.rawValue)
        let root = CodeLines(lines, style: CodeLineStyle(wrap: wrap, twoGutters: true))
            .frame(width: viewport, height: 240)
            .environment(store)
            .environment(\.codeRowProbe, CodeRowProbe { id, w in seen[id] = w })
        let view = NSHostingView(rootView: root)
        view.frame = CGRect(x: 0, y: 0, width: viewport, height: 240)
        let window = NSWindow(contentRect: view.frame, styleMask: [.borderless], backing: .buffered, defer: false)
        window.contentView = view
        for _ in 0..<4 {
            view.layoutSubtreeIfNeeded()
            RunLoop.main.run(until: Date().addingTimeInterval(0.05))
        }
        return seen
    }

    func sample(long: Bool) -> [CodeLine] {
        [
            CodeLine(id: 0, gutter: "1", gutter2: "1", text: "@@ -1,2 +1,3 @@", tone: .hunk),
            CodeLine(id: 1, gutter: "2", gutter2: "", text: "-a", tone: .removed),
            CodeLine(id: 2, gutter: "", gutter2: "2", text: long ? String(repeating: "added ", count: 60) : "+b", tone: .added),
            CodeLine(id: 3, gutter: "3", gutter2: "3", text: " c"),
        ]
    }

    func testWrappedRowsSpanViewport() {
        let w = widths(wrap: true, lines: sample(long: false), viewport: 420)
        XCTAssertEqual(w.count, 4)
        for (_, width) in w { XCTAssertEqual(width, 420, accuracy: 0.5) }
    }

    func testUnwrappedShortRowsSpanViewport() {
        let w = widths(wrap: false, lines: sample(long: false), viewport: 420)
        XCTAssertEqual(w.count, 4)
        for (_, width) in w { XCTAssertEqual(width, 420, accuracy: 0.5) }
    }

    func testUnwrappedRowsShareWidestWidth() {
        let w = widths(wrap: false, lines: sample(long: true), viewport: 420)
        XCTAssertEqual(w.count, 4)
        let widest = w.values.max() ?? 0
        XCTAssertGreaterThan(widest, 420)
        for (_, width) in w { XCTAssertEqual(width, widest, accuracy: 0.5) }
    }

    func testRowMetrics() {
        XCTAssertEqual(CodeRowMetrics.rowWidth(viewport: 400, content: 900, wrap: true), 400)
        XCTAssertEqual(CodeRowMetrics.rowWidth(viewport: 400, content: 900, wrap: false), 900)
        XCTAssertEqual(CodeRowMetrics.rowWidth(viewport: 400, content: 100, wrap: false), 400)
        XCTAssertGreaterThan(CodeRowMetrics.gutterWidth(twoGutters: true), CodeRowMetrics.gutterWidth(twoGutters: false))
    }

    func testControlColorsStatesDiffer() {
        let p = ThemeId.orreryLight.palette
        for v in [ButtonVariant.primary, .secondary, .ghost, .danger] {
            let normal = ControlColors.of(v, palette: p, enabled: true, pressed: false, hovering: false)
            let hover = ControlColors.of(v, palette: p, enabled: true, pressed: false, hovering: true)
            XCTAssertNotEqual(normal.bg, hover.bg, "\(v)")
        }
    }
}
