import Foundation
import Observation
import OrreryBridge

public enum SettingsThen: Sendable, Equatable {
    case store(String)
    case refetch(String)
    case note
}

@MainActor
@Observable
public final class SettingsChannelStore {
    @ObservationIgnored public var hub: ChannelHub?
    public private(set) var data: [String: Load<JSONValue>] = [:]
    public private(set) var busy: String?
    public private(set) var error: ChannelError?
    public private(set) var noteKey: String?

    public init(hub: ChannelHub? = nil) {
        self.hub = hub
    }

    public nonisolated static func channels(for page: SettingsPage, env: SettingsEnv) -> [String] {
        channels(for: page).filter { ch in
            switch ch {
            case "ccm:remote-status": SettingsGate.open(.remote, env)
            case "ccm:dev-snapshot": SettingsGate.open(.devices, env)
            default: true
            }
        }
    }

    public nonisolated static func channels(for page: SettingsPage) -> [String] {
        switch page {
        case .general: ["ccm:login-item", "ccm:awake-state"]
        case .agents: ["ccm:accounts-list"]
        case .connect: ["ccm:telegram-state", "ccm:phone-state", "ccm:remote-status", "ccm:dev-snapshot", "ccm:deepseek-status", "ccm:gh-accounts"]
        case .about: ["ccm:capture-get", "ccm:agentdata-state"]
        case .appearance, .terminal, .notify, .shortcuts: []
        }
    }

    public nonisolated static func readArgs(_ channel: String) -> [JSONValue] {
        channel == "ccm:login-item" ? [.null] : []
    }

    public nonisolated static func failureKey(_ v: JSONValue) -> String? {
        v["ok"]?.bool == false ? "set.actionFailed" : nil
    }

    public func load(_ channel: String) -> Load<JSONValue> { data[channel] ?? .idle }
    public func value(_ channel: String) -> JSONValue? { load(channel).value }

    private func send(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        guard let hub else { return .failure(.offline) }
        return await hub.call(channel, args)
    }

    public func fetch(_ channel: String) async {
        if data[channel]?.value == nil { data[channel] = .loading }
        let r = await send(channel, Self.readArgs(channel))
        data[channel] = Load.from(r) { $0 }
    }

    public func refresh(_ page: SettingsPage, env: SettingsEnv = .mac) async {
        for ch in Self.channels(for: page, env: env) { await fetch(ch) }
    }

    public func act(_ channel: String, _ args: [JSONValue], then: SettingsThen) async {
        guard busy == nil else { return }
        busy = channel
        error = nil
        noteKey = nil
        let r = await send(channel, args)
        busy = nil
        switch (r, then) {
        case (.success(let v), .store(let key)): data[key] = .ready(v)
        case (.success(let v), .refetch(let key)):
            noteKey = Self.failureKey(v)
            await fetch(key)
        case (.success(let v), .note): noteKey = Self.failureKey(v) ?? "set.done"
        case (.failure(let e), _): error = e
        }
    }

    public func clearStatus() {
        error = nil
        noteKey = nil
    }
}

public extension SettingsChannelStore {
    func start(_ channel: String, _ args: [JSONValue], then: SettingsThen) {
        Task { await act(channel, args, then: then) }
    }
}
