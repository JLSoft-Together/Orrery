import XCTest
import OrreryBridge
@testable import OrreryUI

@MainActor
final class KitGeomModelTests: XCTestCase {
    func testQrModelMatchesCoreMatrix() throws {
        let m = try XCTUnwrap(QrModel("orrery://pair?code=abc123"))
        XCTAssertEqual(m.width, m.version * 4 + 17)
        XCTAssertEqual(m.rowsHex.count, m.width)
        XCTAssertGreaterThan(m.darkCount, m.width)
        XCTAssertEqual(m.side(module: 5), CGFloat(m.width + 4) * 5)
        XCTAssertEqual(QrModel("same")?.rowsHex, QrModel("same")?.rowsHex)
        XCTAssertNotEqual(QrModel("one")?.rowsHex, QrModel("two")?.rowsHex)
    }

    func testQrRunsCoverOnlyDarkCells() throws {
        let m = try XCTUnwrap(QrModel("hello"))
        var dark = 0
        for row in m.rowsHex {
            for ch in row { dark += ch.hexDigitValue.map { $0.nonzeroBitCount } ?? 0 }
        }
        XCTAssertEqual(m.darkCount, dark)
    }

    func testMarkdownBlocksAndLinks() {
        let src = "# Title\n\nhello **bold** *it* `code` [go](https://a.dev)\n\n- one\n- two\n\n```rs\nlet a;\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n> quote\n\n---\n"
        let blocks = MarkdownModel.blocks(src)
        XCTAssertEqual(blocks.count, 7)
        guard case .heading(let level, let scale, let hs) = blocks[0] else { return XCTFail() }
        XCTAssertEqual(level, 1)
        XCTAssertEqual(scale, 1.6, accuracy: 1e-9)
        XCTAssertEqual(MarkdownModel.plain(hs), "Title")
        guard case .para(let spans) = blocks[1] else { return XCTFail() }
        XCTAssertTrue(spans.contains { $0.bold })
        XCTAssertTrue(spans.contains { $0.italic })
        XCTAssertTrue(spans.contains { $0.code })
        XCTAssertEqual(MarkdownModel.allLinks(blocks), [MarkdownLink(text: "go", href: "https://a.dev")])
        XCTAssertEqual(MarkdownModel.weights(blocks[4]).reduce(0, +), 1, accuracy: 0.01)
        guard case .rule = blocks[6] else { return XCTFail() }
    }

    func testMarkdownDropsUnsafeLinks() {
        let blocks = MarkdownModel.blocks("[x](javascript:alert(1)) [y](https://ok.dev)")
        XCTAssertEqual(MarkdownModel.allLinks(blocks).map(\.href), ["https://ok.dev"])
    }

    func testAttributedRunsKeepTextAndLinks() {
        let blocks = MarkdownModel.blocks("a **b** [c](https://x.dev)")
        guard case .para(let spans) = blocks[0] else { return XCTFail() }
        let a = MarkdownModel.attributed(spans, size: 13, weight: .regular, palette: ThemeCatalog.palette(for: .orreryDark))
        XCTAssertEqual(String(a.characters), "a b c")
        XCTAssertEqual(a.runs.filter { $0.link != nil }.count, 1)
    }

    private func spec(_ kind: ChartKind = .line) -> KitChartSpec {
        KitChartSpec(width: 300, height: 140, pad: ChartPad(left: 30, right: 10, top: 10, bottom: 20), kind: kind, categories: ["a", "b", "c"], series: [[1, 3, 2], [2, 2, 4]])
    }

    func testChartModelGeometryAndHit() {
        let m = ChartModel(spec: spec(), names: ["x", "y"])
        XCTAssertEqual(m.geom.xCenters.count, 3)
        XCTAssertEqual(m.geom.lines.count, 2)
        XCTAssertEqual(m.hit(x: m.geom.xCenters[2]), 2)
        XCTAssertNil(m.hit(x: -10))
        XCTAssertEqual(m.altRows.count, 3)
        XCTAssertEqual(m.altRows[0].values.first, "x 1")
        XCTAssertTrue(m.summary.hasPrefix("a x 1, y 2"))
        let bars = ChartModel(spec: spec(.bar), names: [])
        XCTAssertEqual(bars.geom.bars.count, 2)
        XCTAssertTrue(bars.geom.lines.isEmpty)
        let area = ChartModel(spec: spec(.area), names: [])
        XCTAssertEqual(area.geom.areas.count, 2)
    }

    func testSmallCharts() {
        XCTAssertEqual(KitGeomBridge.sparkline([0, 10, 5], width: 100, height: 20).first?.y, 20)
        XCTAssertEqual(KitGeomBridge.gauge(value: 95, max: 100, width: 48, height: 6).level, .crit)
        XCTAssertEqual(KitGeomBridge.gauge(value: 75, max: 100, width: 48, height: 6).level, .warn)
        XCTAssertEqual(KitGeomBridge.gauge(value: 10, max: 100, width: 48, height: 6).level, .ok)
        XCTAssertEqual(GaugeTone.tone(.crit), .status(.error))
        let cells = KitGeomBridge.heatmap([0, 1, 4], columns: 2, cell: 10, gap: 2)
        XCTAssertEqual(cells.map(\.level), [0, 1, 4])
        XCTAssertEqual(KitGeomBridge.heatmapSize(count: 3, columns: 2, cell: 10, gap: 2), CGSize(width: 22, height: 22))
    }

    func testIdsAndStringsExistInBothLanguages() {
        XCTAssertEqual(KitID.make("qr", "pair"), "kit.qr.pair")
        XCTAssertEqual(KitID.part("qr", "pair", "label"), "kit.qr.pair.label")
        XCTAssertEqual(KitID.part("markdown", "doc", "2.table"), "kit.markdown.doc.2.table")
        XCTAssertEqual(KitID.part("chart", "usage", "plot"), "kit.chart.usage.plot")
        let keys = ["kit.qr.label", "kit.qr.failed", "kit.chart.label", "kit.chart.table", "kit.gauge.label", "kit.gauge.ok", "kit.gauge.warn", "kit.gauge.crit", "kit.heatmap.label", "kit.heatmap.value", "kit.sparkline.label", "kit.sparkline.value", "kit.markdown.label", "kit.markdown.code", "kit.markdown.table"]
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for k in keys { XCTAssertNotEqual(L.s(k), k, "\(lang) \(k)") }
        }
        L.language = .en
        XCTAssertEqual(L.f("kit.sparkline.value", 5), "5 points")
        L.language = .vi
        XCTAssertEqual(L.s("kit.qr.label"), "Mã QR")
        L.language = .system
    }
}
