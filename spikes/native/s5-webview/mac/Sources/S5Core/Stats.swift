import Foundation

public struct Summary: Equatable, Sendable {
    public let count: Int
    public let min: Double
    public let p50: Double
    public let p95: Double
    public let p99: Double
    public let max: Double
    public let mean: Double
}

public func percentile(_ sorted: [Double], _ p: Double) -> Double {
    guard !sorted.isEmpty else { return 0 }
    let rank = Swift.min(Swift.max(p, 0), 1) * Double(sorted.count - 1)
    let lo = Int(rank.rounded(.down))
    let hi = Int(rank.rounded(.up))
    if lo == hi { return sorted[lo] }
    let frac = rank - Double(lo)
    return sorted[lo] * (1 - frac) + sorted[hi] * frac
}

public func summarize(_ values: [Double]) -> Summary {
    guard !values.isEmpty else {
        return Summary(count: 0, min: 0, p50: 0, p95: 0, p99: 0, max: 0, mean: 0)
    }
    let s = values.sorted()
    return Summary(
        count: s.count,
        min: s[0],
        p50: percentile(s, 0.5),
        p95: percentile(s, 0.95),
        p99: percentile(s, 0.99),
        max: s[s.count - 1],
        mean: s.reduce(0, +) / Double(s.count)
    )
}

public struct SequenceReport: Equatable, Sendable {
    public let received: Int
    public let lost: Int
    public let outOfOrder: Int
    public let duplicates: Int
}

public func checkSequence(_ seqs: [Int], expected: Int) -> SequenceReport {
    var seen = Set<Int>()
    var dup = 0
    var ooo = 0
    var last = -1
    for s in seqs {
        if !seen.insert(s).inserted { dup += 1; continue }
        if s < last { ooo += 1 } else { last = s }
    }
    let lost = (0..<expected).reduce(0) { $0 + (seen.contains($1) ? 0 : 1) }
    return SequenceReport(received: seqs.count, lost: lost, outOfOrder: ooo, duplicates: dup)
}
