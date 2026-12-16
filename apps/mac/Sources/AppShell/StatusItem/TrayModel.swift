import Foundation
import OrreryUI

enum TrayIconState: Equatable, Sendable, CaseIterable {
    case idle, running, needs, error

    static func resolve(waiting: Int, running: Int, errors: Int) -> TrayIconState {
        if errors > 0 { return .error }
        if waiting > 0 { return .needs }
        if running > 0 { return .running }
        return .idle
    }

    var symbol: String {
        switch self {
        case .idle: Icon.orbit.rawValue
        case .running: Icon.working.rawValue
        case .needs: Icon.waiting.rawValue
        case .error: Icon.error.rawValue
        }
    }

    var isTemplate: Bool { self == .idle || self == .running }
}

enum TrayAction: Equatable, Sendable {
    case open, compact, login, logs, quit
}

struct TrayRow: Equatable, Sendable {
    var id: String
    var agent: String
    var project: String
    var question: String
}

struct TrayWaiting: Equatable, Sendable {
    static let maxRows = 8
    static let maxText = 60

    var total = 0
    var running = 0
    var errors = 0
    var rows: [TrayRow] = []
}

enum TrayItem: Equatable, Sendable {
    case header(String)
    case waiting(id: String, label: String)
    case separator
    case action(TrayAction, label: String, enabled: Bool)
    case check(TrayAction, label: String, enabled: Bool, checked: Bool)
}

struct TrayView: Equatable, Sendable {
    var items: [TrayItem]
    var icon: TrayIconState
    var title: String
    var tooltip: String
}

enum TrayText {
    typealias Resolve = (String, [String: Any]) -> String

    static func clip(_ text: String, max: Int) -> String {
        let flat = text.split(whereSeparator: \.isWhitespace).joined(separator: " ")
        guard flat.count > max else { return flat }
        let head = String(flat.prefix(max - 1)).trimmingCharacters(in: .whitespaces)
        return head + "\u{2026}"
    }

    static func rowLabel(_ row: TrayRow) -> String {
        let who: String
        switch (row.agent.isEmpty, row.project.isEmpty) {
        case (false, false): who = "\(row.agent) - \(row.project)"
        case (false, true): who = row.agent
        case (true, false): who = row.project
        case (true, true): who = ""
        }
        if row.question.isEmpty { return who }
        return who.isEmpty ? row.question : "\(who): \(row.question)"
    }

    static func tooltip(_ waiting: TrayWaiting, text: Resolve) -> String {
        var parts: [String] = []
        if waiting.errors > 0 { parts.append(text("host.tray.tip.error", ["n": waiting.errors])) }
        if waiting.total > 0 { parts.append(text("host.tray.tooltip", ["n": waiting.total])) }
        if waiting.running > 0 { parts.append(text("host.tray.tip.running", ["n": waiting.running])) }
        return parts.isEmpty ? "Orrery" : "Orrery - " + parts.joined(separator: ", ")
    }
}

struct TrayModel {
    var waiting = TrayWaiting()
    var login: Bool?
    var text: TrayText.Resolve = { HostL10n.t($0, $1) }

    func view() -> TrayView {
        TrayView(
            items: items(),
            icon: .resolve(waiting: waiting.total, running: waiting.running, errors: waiting.errors),
            title: waiting.total > 0 ? String(waiting.total) : "",
            tooltip: TrayText.tooltip(waiting, text: text)
        )
    }

    private func items() -> [TrayItem] {
        var out: [TrayItem] = []
        let rows = waiting.rows.prefix(TrayWaiting.maxRows)
        if waiting.total > 0 || !rows.isEmpty {
            out.append(.header(text("host.tray.waiting", ["n": max(waiting.total, rows.count)])))
            for r in rows {
                var row = r
                row.agent = TrayText.clip(r.agent, max: 30)
                row.project = TrayText.clip(r.project, max: 30)
                row.question = TrayText.clip(r.question, max: TrayWaiting.maxText)
                out.append(.waiting(id: r.id, label: TrayText.rowLabel(row)))
            }
            out.append(.separator)
        }
        out.append(.action(.open, label: text("host.tray.open", [:]), enabled: true))
        out.append(.action(.compact, label: text("host.tray.compact", [:]), enabled: true))
        out.append(.separator)
        out.append(.check(.login, label: text("host.tray.login.mac", [:]), enabled: login != nil, checked: login == true))
        out.append(.action(.logs, label: text("host.tray.logs", [:]), enabled: true))
        out.append(.separator)
        out.append(.action(.quit, label: text("host.tray.quit", [:]), enabled: true))
        return out
    }
}

struct TrayGate {
    static let minGap: TimeInterval = 1

    enum Poll: Equatable {
        case skip
        case apply(TrayView)
        case wait(TimeInterval)
    }

    private var applied: TrayView?
    private var last: Date?
    private var pending = false

    mutating func poll(_ want: TrayView, now: Date) -> Poll {
        if applied == want {
            pending = false
            return .skip
        }
        if let last {
            let elapsed = now.timeIntervalSince(last)
            if elapsed < Self.minGap {
                if pending { return .skip }
                pending = true
                return .wait(Self.minGap - max(elapsed, 0))
            }
        }
        applied = want
        last = now
        pending = false
        return .apply(want)
    }

    mutating func release() {
        pending = false
    }
}
