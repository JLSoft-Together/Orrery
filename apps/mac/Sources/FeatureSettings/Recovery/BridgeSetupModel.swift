import Foundation
import Observation
import OrreryBridge

public enum BridgeKind: String, Sendable, CaseIterable, Identifiable {
    case statusLine, hooks

    public var id: String { rawValue }
    public var stateChannel: String { self == .statusLine ? "ccm:statusline-state" : "ccm:hooks-state" }
}

public enum BridgeState: Sendable, Equatable {
    case on, off, partial, other, unreadable, unknown

    public init(_ raw: String?) {
        switch raw {
        case "ours": self = .on
        case "none": self = .off
        case "partial": self = .partial
        case "other": self = .other
        case "unreadable": self = .unreadable
        default: self = .unknown
        }
    }

    public var canEnable: Bool { self == .off || self == .partial || self == .other }
}

@MainActor
@Observable
public final class BridgeSetupModel {
    @ObservationIgnored public var hub: ChannelHub?
    @ObservationIgnored private let store: SettingsChannelStore
    public private(set) var busy: BridgeKind?
    public private(set) var failure: String?
    @ObservationIgnored private var epoch = 0

    public init(store: SettingsChannelStore) {
        self.store = store
    }

    public func state(_ kind: BridgeKind) -> BridgeState {
        BridgeState(store.value(kind.stateChannel)?.string)
    }

    public var pending: [BridgeKind] {
        BridgeKind.allCases.filter { state($0).canEnable }
    }

    public func load() async {
        for kind in BridgeKind.allCases { await store.fetch(kind.stateChannel) }
    }

    public func enable(_ kind: BridgeKind) async {
        switch kind {
        case .statusLine: await write(kind, "ccm:statusline-enable", [])
        case .hooks: await write(kind, "ccm:hooks-set", [.bool(true)])
        }
    }

    public func disableHooks() async {
        await write(.hooks, "ccm:hooks-set", [.bool(false)])
    }

    private func write(_ kind: BridgeKind, _ channel: String, _ args: [JSONValue]) async {
        guard busy == nil else { return }
        let mine = epoch
        busy = kind
        failure = nil
        let reply = await hub?.call(channel, args) ?? .failure(.offline)
        busy = nil
        if mine == epoch {
            switch reply {
            case .success(let v):
                switch v.string {
                case "ok", "ours", "cancelled": break
                case "unreadable": failure = "m11.setup.err.unreadable"
                default: failure = "m11.setup.err.failed"
                }
            case .failure:
                failure = "m11.setup.err.failed"
            }
        }
        await store.fetch(kind.stateChannel)
    }

    public func leave() {
        epoch += 1
        failure = nil
    }
}
