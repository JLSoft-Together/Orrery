import Foundation
import OrreryUI
@preconcurrency import OrreryFFI

enum TrayIconState: Equatable, Sendable, CaseIterable {
    case idle, running, needs, error

    init(_ dto: TrayStateDto) {
        switch dto {
        case .idle: self = .idle
        case .running: self = .running
        case .needs: self = .needs
        case .error: self = .error
        }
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

struct TrayModel {
    typealias Resolve = (String, [String: Any]) -> String
    typealias Summarize = (String, String) -> TrayStateSummaryDto

    var waitingJson = "{}"
    var login: Bool?
    var text: Resolve = { HostL10n.t($0, $1) }
    var summarize: Summarize = { trayState(locale: $0, waitingJson: $1) }

    func view() -> TrayView {
        let s = summarize(HostL10n.localeCode, waitingJson)
        return TrayView(
            items: items(s),
            icon: TrayIconState(s.state),
            title: s.waiting > 0 ? String(s.waiting) : "",
            tooltip: s.tooltip
        )
    }

    private func items(_ s: TrayStateSummaryDto) -> [TrayItem] {
        var out: [TrayItem] = []
        if s.waiting > 0 || !s.rows.isEmpty {
            out.append(.header(s.header))
            for r in s.rows { out.append(.waiting(id: r.id, label: r.label)) }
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
