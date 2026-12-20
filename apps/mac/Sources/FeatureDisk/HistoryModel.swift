import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class HistoryModel {
    public private(set) var data = HistoryData()
    public private(set) var feed = HistoryFeed()
    public var timeZone: TimeZone
    public var open: (String) -> Void
    public var resume: (HistoryRow) -> Void
    public var requestFeed: () -> Void = {}
    public var hasTerminals = true {
        didSet { if hasTerminals != oldValue { revision &+= 1 } }
    }
    public private(set) var revision = 0
    public var search = ""
    @ObservationIgnored private var asked = false
    @ObservationIgnored private var sessions: [HistorySession] = []
    @ObservationIgnored private var spans: [HistorySpan] = []

    public init(
        sessions: [HistorySession] = [], spans: [HistorySpan] = [], timeZone: TimeZone = .current, open: @escaping (String) -> Void = { _ in },
        resume: @escaping (HistoryRow) -> Void = { _ in }
    ) {
        self.timeZone = timeZone
        self.open = open
        self.resume = resume
        update(sessions: sessions, spans: spans)
    }

    public func update(sessions: [HistorySession], spans: [HistorySpan], feed: HistoryFeed? = nil, now: Date = Date()) {
        self.sessions = sessions
        self.spans = spans
        if let feed, feed != self.feed {
            self.feed = feed
            revision &+= 1
        }
        let next = HistoryData.derive(sessions: sessions, spans: spans, feed: self.feed, now: now, timeZone: timeZone)
        if next != data {
            data = next
            revision &+= 1
        }
    }

    public func appeared() {
        asked = false
    }

    public func askIfNeeded() {
        guard !asked else { return }
        asked = true
        requestFeed()
    }

    public var isEmpty: Bool { data.totalSessions == 0 }

    public var shown: [HistoryRow] {
        let q = search.trimmingCharacters(in: .whitespaces)
        guard !q.isEmpty else { return data.sessions }
        let rows = data.all.map { ["title": $0.title, "cwd": $0.cwd ?? $0.project] }
        let hits = HistoryCore.filterSessions(rows: rows, query: q)
        return Array(hits.compactMap { $0 < data.all.count ? data.all[$0] : nil }.prefix(HistoryData.recentMax))
    }

    public func resumeState(_ row: HistoryRow) -> CoreResumeState? {
        row.live ? nil : HistoryResume.state(for: row, hasTerminals: hasTerminals)
    }
}
