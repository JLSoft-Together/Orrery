import CoreGraphics
import Testing
@testable import S5Core

@Suite struct StatsTests {
    @Test func percentileInterpolates() {
        let s = [1.0, 2, 3, 4, 5]
        #expect(percentile(s, 0.5) == 3)
        #expect(percentile(s, 0) == 1)
        #expect(percentile(s, 1) == 5)
        #expect(abs(percentile(s, 0.25) - 2) < 1e-9)
    }

    @Test func summarizeEmptyAndFull() {
        #expect(summarize([]).count == 0)
        let r = summarize((1...100).map(Double.init))
        #expect(r.count == 100)
        #expect(r.min == 1)
        #expect(r.max == 100)
        #expect(abs(r.p50 - 50.5) < 1e-9)
        #expect(abs(r.mean - 50.5) < 1e-9)
    }

    @Test func sequenceDetectsLossOrderDup() {
        let r = checkSequence([0, 1, 3, 2, 4, 4], expected: 6)
        #expect(r.lost == 1)
        #expect(r.outOfOrder == 1)
        #expect(r.duplicates == 1)
        let ok = checkSequence([0, 1, 2], expected: 3)
        #expect(ok.lost == 0 && ok.outOfOrder == 0 && ok.duplicates == 0)
    }
}

@Suite struct RegionTests {
    @Test func hitInside() {
        let rects = [CGRect(x: 0, y: 0, width: 10, height: 10), CGRect(x: 20, y: 0, width: 10, height: 10)]
        #expect(hitInRegions(CGPoint(x: 5, y: 5), rects))
        #expect(!hitInRegions(CGPoint(x: 15, y: 5), rects))
        #expect(hitInRegions(CGPoint(x: 25, y: 5), rects))
    }

    @Test func splitPanesLeavesGapsNative() {
        let p = splitPanes(width: 1000, height: 600, gap: 8, splitter: 400)
        #expect(p.web.count == 3)
        #expect(p.native.count == 2)
        for n in p.native {
            #expect(!p.web.contains { $0.intersects(n) && !$0.intersection(n).isEmpty && $0.intersection(n).width > 0.001 && $0.intersection(n).height > 0.001 })
        }
        let center = CGPoint(x: 400, y: 300)
        #expect(!hitInRegions(center, p.web))
        #expect(hitInRegions(CGPoint(x: 100, y: 300), p.web))
    }

    @Test func maskPathSkipsEmpty() {
        let path = maskPath([CGRect(x: 0, y: 0, width: 5, height: 5), .zero])
        #expect(path.boundingBoxOfPath == CGRect(x: 0, y: 0, width: 5, height: 5))
    }

    @Test func deviationAndEquality() {
        let a = CGRect(x: 0, y: 0, width: 100, height: 100)
        let b = CGRect(x: 1, y: 0, width: 100, height: 100)
        #expect(maxRectDeviation(a, b) == 1)
        #expect(regionsEqual([a], [a]))
        #expect(!regionsEqual([a], [b]))
    }
}

@Suite struct CsvTests {
    @Test func rendersAndEscapes() {
        var t = CsvTable(header: ["a", "b"])
        t.add(["1", "x,y"])
        t.add(["2", "q\"r"])
        #expect(t.render() == "a,b\n1,\"x,y\"\n2,\"q\"\"r\"\n")
    }
}
