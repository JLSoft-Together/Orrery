import XCTest
import SwiftUI
import AppKit
import Observation
@testable import OrreryUI

@MainActor
@Observable
final class MeasureModel {
    var rows: [TRow]
    init(_ rows: [TRow]) { self.rows = rows }
}

@MainActor
struct MeasureRow: View {
    let row: TRow

    var body: some View {
        HStack(spacing: Space.sm) {
            KitIcon(.file, size: .sm, tone: .tertiary)
            KitText(row.title, .body, tone: .secondary)
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.md)
        .frame(height: Size.row)
    }
}

@MainActor
struct SwiftUIListHost: View {
    let model: MeasureModel

    var body: some View {
        ScrollView(.vertical) {
            LazyVStack(alignment: .leading, spacing: Space.xxs) {
                ForEach(model.rows) { MeasureRow(row: $0) }
            }
        }
    }
}

@MainActor
struct TableListHost: View {
    let model: MeasureModel

    var body: some View {
        KitTable(model.rows, name: "measure", rowHeight: Size.row + Space.xxs) { r, _ in MeasureRow(row: r) }
    }
}

@MainActor
final class KitTableMeasureTests: XCTestCase {
    static let sizes = [2_000, 10_000, 50_000]

    private func ms(_ block: () -> Void) -> Double {
        let t = DispatchTime.now().uptimeNanoseconds
        block()
        return Double(DispatchTime.now().uptimeNanoseconds - t) / 1_000_000
    }

    private func scrollView(in v: NSView) -> NSScrollView? {
        TableHarness.find(NSScrollView.self, in: v)
    }

    private func sweep(_ host: NSView, steps: Int = 60) -> Double {
        guard let scroll = scrollView(in: host), let doc = scroll.documentView else { return -1 }
        let span = max(doc.frame.height - scroll.contentView.bounds.height, 0)
        let total = ms {
            for i in 1...steps {
                scroll.contentView.scroll(to: NSPoint(x: 0, y: span * Double(i) / Double(steps)))
                scroll.reflectScrolledClipView(scroll.contentView)
                host.layoutSubtreeIfNeeded()
                host.displayIfNeeded()
            }
        }
        return total / Double(steps)
    }

    private func run<V: View>(_ n: Int, _ make: (MeasureModel) -> V) -> (mount: Double, update: Double, scroll: Double) {
        let model = MeasureModel((0..<n).map { TRow($0) })
        var window: NSWindow?
        var host: NSHostingView<AnyView>?
        let mount = ms {
            let h = TableHarness.mount(make(model), size: CGSize(width: 480, height: 600))
            window = h.0
            host = h.1
            h.1.layoutSubtreeIfNeeded()
            RunLoop.main.run(until: Date().addingTimeInterval(0.0005))
            h.1.layoutSubtreeIfNeeded()
        }
        guard let host else { return (mount, -1, -1) }
        let reps = 5
        let update = ms {
            for i in 0..<reps {
                model.rows.append(TRow(n + i))
                host.layoutSubtreeIfNeeded()
                RunLoop.main.run(until: Date().addingTimeInterval(0.0005))
                host.layoutSubtreeIfNeeded()
            }
        } / Double(reps)
        let scroll = sweep(host)
        _ = window
        return (mount, update, scroll)
    }

    func testMeasureSwiftUIListVersusTable() {
        for n in Self.sizes {
            let s = run(n) { SwiftUIListHost(model: $0) }
            let t = run(n) { TableListHost(model: $0) }
            print(String(format: "KITTABLE-MEASURE n=%d swiftui[mount=%.1fms append=%.1fms scrollStep=%.2fms] table[mount=%.1fms append=%.1fms scrollStep=%.2fms]", n, s.mount, s.update, s.scroll, t.mount, t.update, t.scroll))
            XCTAssertLessThan(t.mount, 3_000, "table mount \(n)")
        }
    }
}
