import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class HistoryModel {
    public private(set) var data = HistoryData()
    public private(set) var feed = HistoryFeed()
    public private(set) var timeline = TimelineData()
    public let promptSearch = PromptSearchModel()
    public var timeZone: TimeZone
    public var open: (String) -> Void
    public var resume: (HistoryRow) -> Void
    public var requestFeed: () -> Void = {}
    public var requestExt: () -> Void = {}
    public private(set) var unused: [CoreUnusedItem] = []
    @ObservationIgnored private var extStatus: String?
    @ObservationIgnored private var unusedKey: [String?]?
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
        let nextTimeline = cachedTimeline(sessions: sessions, now: now)
        if nextTimeline != timeline { timeline = nextTimeline; revision &+= 1 }
        promptSearch.apply(self.feed.promptSearch)
        refreshUnused()
        if next != data {
            data = next
            revision &+= 1
        }
    }

    public func setExtStatus(_ json: String?) {
        extStatus = json
        refreshUnused()
    }

    private func refreshUnused() {
        let key = [extStatus, feed.toolStats]
        guard key != unusedKey else { return }
        unusedKey = key
        let next: [CoreUnusedItem]
        if let status = extStatus, let stats = feed.toolStats {
            next = HistoryCore.unusedItems(status: status, stats: stats)
        } else {
            next = []
        }
        if next != unused {
            unused = next
            revision &+= 1
        }
    }

    public func appeared() {
        asked = false
    }

    public func disappeared() {
        promptSearch.clear()
    }

    public func askIfNeeded() {
        guard !asked else { return }
        asked = true
        requestFeed()
        requestExt()
    }

    public var isEmpty: Bool { data.totalSessions == 0 }

    public var shown: [HistoryRow] {
        let q = search.trimmingCharacters(in: .whitespaces)
        guard !q.isEmpty else { return data.sessions }
        let rows = data.all.map { ["title": $0.title, "cwd": $0.cwd ?? $0.project] }
        let hits = HistoryCore.filterSessions(rows: rows, query: q)
        return Array(hits.compactMap { $0 < data.all.count ? data.all[$0] : nil }.prefix(HistoryData.recentMax))
    }

    struct TimelineKey: Equatable {
        let text: String?
        let minute: Date
        let live: Set<String>
        let titles: [String: String]
    }

    @ObservationIgnored private var timelineKey: TimelineKey?
    @ObservationIgnored private(set) var timelineParses = 0

    private func cachedTimeline(sessions: [HistorySession], now: Date) -> TimelineData {
        let key = Self.timelineKey(feed: feed, sessions: sessions, now: now)
        if key == timelineKey { return timeline }
        timelineKey = key
        timelineParses += 1
        return TimelineData.parse(key.text, now: key.minute, titles: key.titles, live: key.live)
    }

    static func timelineKey(feed: HistoryFeed, sessions: [HistorySession], now: Date) -> TimelineKey {
        let live = Set(sessions.filter { $0.status != .stale && $0.endedAt == nil }.map(\.id))
        let titles = Dictionary(sessions.map { ($0.id, $0.title) }, uniquingKeysWith: { a, _ in a })
        let minute = Date(timeIntervalSince1970: (now.timeIntervalSince1970 / 60).rounded(.down) * 60)
        return TimelineKey(text: feed.timeline, minute: minute, live: live, titles: titles)
    }

    static func timeline(feed: HistoryFeed, sessions: [HistorySession], now: Date) -> TimelineData {
        let k = timelineKey(feed: feed, sessions: sessions, now: now)
        return TimelineData.parse(k.text, now: k.minute, titles: k.titles, live: k.live)
    }

    public func liveRow(forSession sessionId: String) -> HistoryRow? {
        data.all.first { $0.live && ($0.sessionId ?? $0.id) == sessionId }
    }

    public func promptResumeReason(_ hit: PromptHit) -> String? {
        let state = HistoryCore.resumeState(
            hasTerminals: hasTerminals, sessionId: hit.sessionId, cwd: hit.cwdExists ? hit.cwd : nil, runningElsewhere: liveRow(forSession: hit.sessionId) != nil, hasOpenPane: false, paneKey: nil
        )
        return HistoryResume.reasonKey(state)
    }

    public func resumePrompt(_ hit: PromptHit) {
        guard promptResumeReason(hit) == nil else { return }
        let title = hit.title.flatMap { $0.isEmpty ? nil : $0 } ?? Format.lastPathComponent(hit.cwd) ?? hit.cwd
        resume(HistoryRow(id: hit.sessionId, title: title, project: Format.lastPathComponent(hit.cwd) ?? "", status: .done, started: Format.date(hit.startedAt), minutes: nil, live: false, cwd: hit.cwd, sessionId: hit.sessionId))
    }

    public func resumeState(_ row: HistoryRow) -> CoreResumeState? {
        row.live ? nil : HistoryResume.state(for: row, hasTerminals: hasTerminals)
    }
}
