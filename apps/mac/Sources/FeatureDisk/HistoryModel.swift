import Foundation
import Observation

@MainActor
@Observable
public final class HistoryModel {
    public private(set) var data = HistoryData()
    public var timeZone: TimeZone
    public var open: (String) -> Void
    @ObservationIgnored private var sessions: [HistorySession] = []
    @ObservationIgnored private var spans: [HistorySpan] = []

    public init(sessions: [HistorySession] = [], spans: [HistorySpan] = [], timeZone: TimeZone = .current, open: @escaping (String) -> Void = { _ in }) {
        self.timeZone = timeZone
        self.open = open
        update(sessions: sessions, spans: spans)
    }

    public func update(sessions: [HistorySession], spans: [HistorySpan], now: Date = Date()) {
        self.sessions = sessions
        self.spans = spans
        data = HistoryData.derive(sessions: sessions, spans: spans, now: now, timeZone: timeZone)
    }

    public var isEmpty: Bool { data.totalSessions == 0 }
}
