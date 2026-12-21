import Foundation
import OrreryBridge

public enum LaneState: String, Sendable, Equatable, CaseIterable {
    case working, waiting, idle

    var session: SessionStatus {
        switch self {
        case .working: .working
        case .waiting: .waiting
        case .idle: .idle
        }
    }
}

public struct TimelineSegment: Sendable, Equatable {
    public var from: Date
    public var to: Date
    public var state: LaneState
    public var open: Bool
    public var length: TimeInterval { max(0, to.timeIntervalSince(from)) }
}

public struct TimelineLane: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var segments: [TimelineSegment]
    public var totals: [LaneState: TimeInterval]
    public var current: LaneState?
    public var live: Bool

    public var start: Date { segments.first?.from ?? .distantPast }
    public func total(_ s: LaneState) -> TimeInterval { totals[s] ?? 0 }
    public var sum: TimeInterval { LaneState.allCases.reduce(0) { $0 + total($1) } }
    public func share(_ s: LaneState) -> Double { sum > 0 ? total(s) / sum : 0 }
    public var active: TimeInterval { total(.working) + total(.waiting) }
}

public struct TimelineTick: Sendable, Equatable {
    public var at: Date
    public var fraction: Double
}

public struct TimelineSpan: Sendable, Equatable {
    public var start: Date
    public var end: Date
    public var ticks: [TimelineTick]

    static let hour: TimeInterval = 3600

    public func fraction(_ d: Date) -> Double {
        let range = end.timeIntervalSince(start)
        return range > 0 ? min(max(d.timeIntervalSince(start) / range, 0), 1) : 0
    }

    static func make(first: Date, now: Date) -> TimelineSpan {
        let start = (first.timeIntervalSince1970 / hour).rounded(.down) * hour
        let end = max(start + hour, (now.timeIntervalSince1970 / hour).rounded(.up) * hour)
        let hours = (end - start) / hour
        let step = hours <= 6 ? 1.0 : hours <= 12 ? 2.0 : 3.0
        var ticks: [TimelineTick] = []
        var at = start
        while at <= end {
            ticks.append(TimelineTick(at: Date(timeIntervalSince1970: at), fraction: (at - start) / (end - start)))
            at += step * hour
        }
        return TimelineSpan(start: Date(timeIntervalSince1970: start), end: Date(timeIntervalSince1970: end), ticks: ticks)
    }
}

public struct TimelineData: Sendable, Equatable {
    public var lanes: [TimelineLane] = []
    public var span: TimelineSpan?
    public var now = Date.distantPast

    public init() {}

    public var overall: [LaneState: TimeInterval] {
        var out: [LaneState: TimeInterval] = [:]
        for l in lanes { for s in LaneState.allCases { out[s, default: 0] += l.total(s) } }
        return out
    }

    public var rows: [TimelineLane] {
        lanes.sorted { $0.total(.working) > $1.total(.working) }
    }

    public var activeRows: [TimelineLane] { rows.filter { $0.active > 0 } }

    public var idleOnly: (count: Int, idle: TimeInterval) {
        let list = rows.filter { $0.active == 0 }
        return (list.count, list.reduce(0) { $0 + $1.total(.idle) })
    }

    public static func parse(_ json: String?, now: Date, titles: [String: String] = [:], live: Set<String> = []) -> TimelineData {
        var out = TimelineData()
        out.now = now
        guard let json, let raw = try? JSONDecoder().decode(Raw.self, from: Data(json.utf8)) else { return out }
        out.lanes = raw.lanes.compactMap { lane in
            let segs: [TimelineSegment] = lane.segments.compactMap { s in
                guard let from = Format.date(s.from), let state = LaneState(rawValue: s.status) else { return nil }
                let end = s.to.flatMap { Format.date($0) }
                return TimelineSegment(from: from, to: end ?? now, state: state, open: s.to == nil)
            }
            guard !segs.isEmpty else { return nil }
            var totals: [LaneState: TimeInterval] = [:]
            for s in segs { totals[s.state, default: 0] += s.length }
            let isLive = live.contains(lane.id)
            let current = segs.last.flatMap { $0.open ? $0.state : nil }
            let title = titles[lane.id].flatMap { $0.isEmpty ? nil : $0 } ?? lane.title
            return TimelineLane(id: lane.id, title: title, segments: segs, totals: totals, current: current, live: isLive)
        }
        .sorted { $0.start < $1.start }
        if let first = out.lanes.first?.start { out.span = TimelineSpan.make(first: first, now: now) }
        return out
    }

    struct Raw: Decodable {
        struct Seg: Decodable {
            var from: String
            var to: String?
            var status: String
        }

        struct Lane: Decodable {
            var id: String
            var title: String
            var segments: [Seg]
        }

        var lanes: [Lane]
    }
}
