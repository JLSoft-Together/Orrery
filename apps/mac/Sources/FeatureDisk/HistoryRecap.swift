import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum RecapSpan: Int, Sendable, CaseIterable {
    case day = 1
    case week = 7
}

public enum RecapInput {
    struct Payload: Encodable {
        var day: String
        var span: Int
        var buckets: [UsageBucket]
        var projectNames: [String: String]
        var nowMs: Int64
        var tzOffsetMin: Int
    }

    public static func json(day: String, span: RecapSpan, usage: UsageSnapshot?, feed: HistoryFeed, now: Date, zone: TimeZone) -> String {
        let buckets = usage?.buckets ?? []
        var names: [String: String] = [:]
        for b in buckets {
            let dir = usage?.roots?[b.project] ?? b.project
            names[b.project] = Format.lastPathComponent(dir) ?? dir
        }
        let payload = Payload(
            day: day, span: span.rawValue, buckets: buckets, projectNames: names, nowMs: Int64(now.timeIntervalSince1970 * 1000),
            tzOffsetMin: zone.secondsFromGMT(for: now) / 60
        )
        let base = (try? JSONEncoder().encode(payload)).map { String(decoding: $0, as: UTF8.self) } ?? "{}"
        var extra = ",\"history\":[" + feed.sessions.joined(separator: ",") + "]"
        if let t = feed.timeline { extra += ",\"timeline\":" + t }
        return String(base.dropLast()) + extra + "}"
    }

    public static func today(now: Date, zone: TimeZone) -> String {
        dayString(now, zone: zone)
    }

    public static func dayString(_ date: Date, zone: TimeZone) -> String {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = zone
        let c = cal.dateComponents([.year, .month, .day], from: date)
        return String(format: "%04d-%02d-%02d", c.year ?? 1970, c.month ?? 1, c.day ?? 1)
    }

    public static func shift(_ day: String, by delta: Int, zone: TimeZone) -> String {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = zone
        let p = day.split(separator: "-").compactMap { Int($0) }
        guard p.count == 3, let d = cal.date(from: DateComponents(year: p[0], month: p[1], day: p[2], hour: 12)), let n = cal.date(byAdding: .day, value: delta, to: d) else { return day }
        return dayString(n, zone: zone)
    }
}

@MainActor
@Observable
public final class RecapModel {
    public var span: RecapSpan = .day { didSet { recompute() } }
    public var day: String { didSet { recompute() } }
    public private(set) var result: CoreRecapResult?
    public private(set) var copied = false
    @ObservationIgnored private var copiedTask: Task<Void, Never>?
    @ObservationIgnored private let usage: UsageSnapshot?
    @ObservationIgnored private let feed: HistoryFeed
    @ObservationIgnored private let zone: TimeZone
    @ObservationIgnored private let now: Date

    public init(usage: UsageSnapshot?, feed: HistoryFeed, zone: TimeZone = .current, now: Date = Date()) {
        self.usage = usage
        self.feed = feed
        self.zone = zone
        self.now = now
        day = RecapInput.today(now: now, zone: zone)
        recompute()
    }

    private var inputJSON: String {
        RecapInput.json(day: day, span: span, usage: usage, feed: feed, now: now, zone: zone)
    }

    public var isToday: Bool { day >= RecapInput.today(now: now, zone: zone) }

    public func recompute() {
        result = HistoryCore.recap(inputJSON)
    }

    public func step(_ delta: Int) {
        let next = RecapInput.shift(day, by: delta * span.rawValue, zone: zone)
        if next <= RecapInput.today(now: now, zone: zone) { day = next }
    }

    public var csv: String? {
        HistoryCore.recapCSV(inputJSON).map { "\u{FEFF}" + $0 }
    }

    public var hasData: Bool {
        guard let r = result?.recap else { return false }
        return r.tokens.messages > 0 || !r.ended.isEmpty
    }

    public var markdown: String? {
        result.map { RecapMarkdown.text($0, span: span) }
    }

    public var fileTag: String { span == .week ? "week-\(day)" : day }

    public func flashCopied() {
        copied = true
        copiedTask?.cancel()
        copiedTask = Task { @MainActor [weak self] in
            try? await Task.sleep(for: .milliseconds(1500))
            guard !Task.isCancelled else { return }
            self?.copied = false
        }
    }
}

public enum RecapMarkdown {
    static func money(_ v: Double) -> String { String(format: "$%.2f", v) }

    static func escape(_ s: String, _ chars: Set<Character>) -> String {
        var out = ""
        for c in s {
            if chars.contains(c) { out.append("\\") }
            out.append(c)
        }
        return out
    }

    public static func text(_ result: CoreRecapResult, span: RecapSpan) -> String {
        let r = result.recap
        let period = span == .week ? "\(r.days.first ?? r.day) - \(r.day)" : r.day
        var lines = ["# " + L.f("recap.mdTitle", period), ""]
        let has = r.tokens.messages > 0
        let cost = has ? money(r.cost) : "-"
        let tokens = has ? Format.tokens(r.tokens.shown) : "-"
        lines.append("- **\(L.s("recap.cost")):** \(cost) (\(L.s("recap.costHint")))")
        lines.append("- **\(L.s("recap.tokens")):** \(tokens) (\(L.f("recap.tokensHint", r.tokens.messages)))")
        lines.append("- **\(L.s("recap.sessions")):** \(max(r.sessionsSeen ?? 0, r.ended.count)) (\(L.f("recap.sessionsHint", r.ended.count)))")
        if span == .week {
            lines += ["", "## " + L.s("recap.byDay"), "", "| \(L.s("recap.day")) | \(L.s("recap.tokens")) | \(L.s("recap.cost")) |", "|---|---:|---:|"]
            for d in r.perDay { lines.append("| \(d.day) | \(Format.tokens(d.tokens)) | \(money(d.cost)) |") }
        }
        table(&lines, title: L.s("recap.byModel"), head: L.s("recap.model"), rows: r.models) { Format.shortModel($0) ?? $0 }
        table(&lines, title: L.s("recap.byProject"), head: L.s("recap.project"), rows: r.projects) { escape(Format.lastPathComponent($0) ?? $0, ["|"]) }
        if !r.ended.isEmpty {
            lines += ["", "## " + L.s("recap.endedTitle"), ""]
            for s in r.ended {
                lines.append("- \(escape(s.title, ["*", "_", "`", "[", "]"])), \(Format.tokens(s.inputTokens + s.outputTokens)) \(L.s("recap.tokensUnit"))")
            }
        }
        lines += ["", "_" + L.s("recap.note") + "_"]
        return lines.joined(separator: "\n")
    }

    static func table(_ lines: inout [String], title: String, head: String, rows: [CoreRecapRow], name: (String) -> String) {
        guard !rows.isEmpty else { return }
        lines += ["", "## " + title, "", "| \(head) | \(L.s("recap.tokens")) | \(L.s("recap.cost")) |", "|---|---:|---:|"]
        for m in rows { lines.append("| \(name(m.id)) | \(Format.tokens(m.tokens)) | \(money(m.cost)) |") }
    }
}
