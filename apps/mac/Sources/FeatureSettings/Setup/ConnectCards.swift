import Foundation
import OrreryBridge
import OrreryUI

public enum ConnectCard: String, Sendable, CaseIterable, Identifiable {
    case phone, telegram, devices, github

    public var id: String { rawValue }

    public var channel: String {
        switch self {
        case .phone: "ccm:remote-status"
        case .telegram: "ccm:telegram-state"
        case .devices: "ccm:dev-snapshot"
        case .github: "ccm:gh-accounts"
        }
    }

    public var icon: Icon {
        switch self {
        case .phone: .phone
        case .telegram: .send
        case .devices: .device
        case .github: .branch
        }
    }

    public var titleKey: String { "k1.card.\(rawValue).title" }
    public var subKey: String { "k1.card.\(rawValue).sub" }

    public var gate: SettingsGateKind? {
        switch self {
        case .phone: .remote
        case .devices: .devices
        case .telegram, .github: nil
        }
    }
}

public struct ConnectCardState: Sendable, Equatable {
    public var card: ConnectCard
    public var status: SessionStatus
    public var key: String
    public var arg: String?
    public var action: String
    public var primary: Bool

    init(_ card: ConnectCard, _ status: SessionStatus, _ key: String, arg: String? = nil, action: String, primary: Bool = false) {
        self.card = card
        self.status = status
        self.key = "k1.card.\(card.rawValue).\(key)"
        self.arg = arg
        self.action = action
        self.primary = primary
    }

    public static func of(_ card: ConnectCard, _ v: JSONValue?) -> ConnectCardState {
        switch card {
        case .phone: phone(v)
        case .telegram: telegram(v)
        case .devices: devices(v)
        case .github: github(v)
        }
    }

    static func phone(_ v: JSONValue?) -> ConnectCardState {
        let list = PairedDevice.list(v)
        if list.isEmpty { return ConnectCardState(.phone, .idle, "none", action: "k1.card.phone.pair", primary: true) }
        let live = list.contains(where: \.connected)
        return ConnectCardState(.phone, live ? .done : .idle, live ? "live" : "paired", arg: String(list.count), action: "k1.card.manage")
    }

    static func telegram(_ v: JSONValue?) -> ConnectCardState {
        let t = TeleState(v)
        if t.configured, let owner = t.owner {
            let failed = t.lastError != nil
            return ConnectCardState(.telegram, failed ? .error : .done, failed ? "error" : "on", arg: t.botLabel ?? owner, action: "k1.card.manage")
        }
        return ConnectCardState(.telegram, t.configured ? .waiting : .idle, t.configured ? "half" : "none", action: "k1.card.telegram.connect", primary: true)
    }

    static func devices(_ v: JSONValue?) -> ConnectCardState {
        let n = v?["devices"]?.array?.count ?? 0
        return ConnectCardState(.devices, n > 0 ? .done : .idle, n > 0 ? "some" : "none", arg: n > 0 ? String(n) : nil, action: "k1.card.devices.pair")
    }

    static func github(_ v: JSONValue?) -> ConnectCardState {
        let rows = GitHubRow.list(v)
        if let r = rows.first(where: \.isDefault) ?? rows.first {
            return ConnectCardState(.github, .done, "on", arg: r.login, action: "k1.card.manage")
        }
        return ConnectCardState(.github, .idle, "none", action: "k1.card.github.add")
    }
}
