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
    @ObservationIgnored var intake: [String: (JSONValue) -> JSONValue] = [:]
    @ObservationIgnored private var seq: [String: Int] = [:]

    public init(hub: ChannelHub? = nil) {
        self.hub = hub
    }

    public nonisolated static func channels(for page: SettingsPage, env: SettingsEnv) -> [String] {
        channels(for: page).filter { ch in
            switch ch {
            case "ccm:remote-status", "ccm:remote-guard", "ccm:remote-relay-status", "ccm:remote-push-status", "ccm:remote-guest", "ccm:remote-install", "ccm:run-sessions": SettingsGate.open(.remote, env)
            case "ccm:dev-snapshot": SettingsGate.open(.devices, env)
            default: true
            }
        }
    }

    public nonisolated static func channels(for page: SettingsPage) -> [String] {
        switch page {
        case .general: ["ccm:login-item", "ccm:awake-state"]
        case .agents: ["ccm:accounts-list", "ccm:gh-accounts", "ccm:statusline-state", "ccm:hooks-state"]
        case .notify: ["ccm:phone-state"]
        case .remote: ["ccm:remote-status", "ccm:remote-guard", "ccm:remote-relay-status", "ccm:remote-push-status", "ccm:remote-guest", "ccm:remote-install", "ccm:run-sessions"]
        case .telegram: ["ccm:telegram-state"]
        case .devices: ["ccm:dev-snapshot"]
        case .about: ["ccm:capture-get", "ccm:agentdata-state", "ccm:full-access"]
        case .appearance, .terminal, .shortcuts: []
        }
    }

    public nonisolated static func readArgs(_ channel: String) -> [JSONValue] {
        switch channel {
        case "ccm:login-item", "ccm:full-access": [.null]
        case "ccm:remote-guard": [.object(["op": .string("get")])]
        case "ccm:remote-guest": [.object(["op": .string("list")])]
        case "ccm:remote-install": [.object(["op": .string("get")])]
        default: []
        }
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

    public func loaded(_ channel: String) -> Bool { data[channel] != nil }

    private func issue(_ channel: String) -> Int {
        let next = (seq[channel] ?? 0) + 1
        seq[channel] = next
        return next
    }

    public func put(_ channel: String, _ value: JSONValue) {
        _ = issue(channel)
        data[channel] = .ready(intake[channel]?(value) ?? value)
    }

    public func fetch(_ channel: String) async {
        let mine = issue(channel)
        if data[channel]?.value == nil { data[channel] = .loading }
        let r = await send(channel, Self.readArgs(channel))
        guard seq[channel] == mine else { return }
        data[channel] = Load.from(r) { intake[channel]?($0) ?? $0 }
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
        case (.success(let v), .store(let key)): put(key, v)
        case (.success(let v), .refetch(let key)):
            noteKey = Self.failureKey(v)
            await fetch(key)
        case (.success(let v), .note): noteKey = Self.failureKey(v) ?? "set.done"
        case (.failure(let e), _): error = e
        }
    }

    func report(sent: Bool) {
        error = sent ? nil : .offline
        noteKey = sent ? "set.done" : nil
    }

    public func clearStatus() {
        error = nil
        noteKey = nil
    }
}

public extension SettingsModel {
    func sendNotifyTest() {
        channels.report(sent: onNotifyTest?() ?? false)
    }
}

public extension SettingsChannelStore {
    func start(_ channel: String, _ args: [JSONValue], then: SettingsThen) {
        Task { await act(channel, args, then: then) }
    }
}
