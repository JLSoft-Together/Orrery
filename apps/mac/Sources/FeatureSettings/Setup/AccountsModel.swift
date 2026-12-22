import Foundation
import Observation
import OrreryBridge

public enum LoginPhase: Sendable, Equatable {
    case waiting, done, failed, duplicate, cancelled
}

public struct AccountLogin: Sendable, Equatable {
    public var id: String
    public var phase: LoginPhase
    public var reason: String?

    public init(id: String, phase: LoginPhase, reason: String? = nil) {
        self.id = id
        self.phase = phase
        self.reason = reason
    }

    public var key: String {
        switch phase {
        case .waiting: "m4.acc.login.waiting"
        case .done: "m4.acc.login.done"
        case .cancelled: "m4.acc.login.cancelled"
        case .duplicate: "m4.acc.login.duplicate"
        case .failed:
            switch reason {
            case "timeout": "m4.acc.login.timeout"
            case "listener", "exit": "m4.acc.login.exit"
            default: "m4.acc.login.failed"
            }
        }
    }

    static func event(_ v: JSONValue) -> (provider: String, login: AccountLogin)? {
        guard let provider = v["provider"]?.string, !provider.isEmpty, let id = v["id"]?.string, !id.isEmpty,
              let state = v["state"]?.string, !state.isEmpty else { return nil }
        let phase: LoginPhase = switch state {
        case "waiting": .waiting
        case "done": .done
        case "cancelled": .cancelled
        case "duplicate": .duplicate
        default: .failed
        }
        return (provider, AccountLogin(id: id, phase: phase, reason: phase == .duplicate ? nil : v["reason"]?.string))
    }
}

public struct AccountLine: Sendable, Equatable, Identifiable {
    public static let system = "system"

    public var id: String
    public var email: String?
    public var plan: String?
    public var loggedIn: Bool
    public var picked: Bool
    public var expiry: AccountExpiry?

    public var isSystem: Bool { id == Self.system }
    public var canRelogin: Bool { !isSystem }
    public var canRemove: Bool { !isSystem && !picked }
}

public struct AccountBlock: Sendable, Equatable, Identifiable {
    public var provider: String
    public var auto: Bool?
    public var rows: [AccountLine]
    public var id: String { provider }

    public static func list(_ v: JSONValue?, now: Date) -> [AccountBlock] {
        guard let v else { return [] }
        return AccountChips.menus(list: v, now: now).map { menu in
            let raw = v[menu.provider]?["list"]?.array ?? []
            return AccountBlock(provider: menu.provider, auto: menu.autoRow, rows: menu.rows.map { r in
                let plan = raw.first { $0["id"]?.string == r.id }?["plan"]?.string
                return AccountLine(id: r.id, email: r.email, plan: plan, loggedIn: r.loggedIn, picked: r.checked, expiry: r.expiry)
            })
        }
    }
}

public struct AccountRef: Sendable, Equatable {
    public var provider: String
    public var id: String
}

@MainActor
@Observable
public final class AccountsModel {
    static let list = "ccm:accounts-list"
    static let loginEvent = "ccm:accounts-login"
    static let changedEvent = "ccm:accounts-changed"

    public let desk: SetupDesk
    public private(set) var logins: [String: AccountLogin] = [:]
    public private(set) var removing: AccountRef?
    @ObservationIgnored public var inUse: (String) -> [String] = { _ in [] }
    @ObservationIgnored public var willPick: () -> Void = {}
    @ObservationIgnored public var onChanged: () -> Void = {}
    @ObservationIgnored var now: () -> Date = { Date() }
    @ObservationIgnored private let store: SettingsChannelStore

    init(store: SettingsChannelStore) {
        self.store = store
        desk = SetupDesk { SetupNote(Self.errorKey($0)) }
        desk.late = { [weak self] _ in self?.reload() }
    }

    nonisolated static func errorKey(_ code: String) -> String {
        switch code {
        case "busy", "system", "unknown", "nobinary", "io": "m4.acc.err.\(code)"
        default: "m4.acc.err.failed"
        }
    }

    public var blocks: [AccountBlock] { AccountBlock.list(store.value(Self.list), now: now()) }

    public func waiting(_ provider: String) -> Bool { logins[provider]?.phase == .waiting }

    public func add(_ provider: String) async {
        guard desk.idle, !waiting(provider) else { return }
        logins[provider] = nil
        guard let v = await desk.run("ccm:accounts-add", [.string(provider)]) else { return }
        guard let id = v["id"]?.string, !id.isEmpty else {
            desk.say(SetupNote("m4.acc.err.start"))
            return
        }
        started(provider, id)
    }

    public func relogin(_ provider: String, _ id: String) async {
        guard desk.idle, !waiting(provider) else { return }
        logins[provider] = nil
        guard await desk.run("ccm:accounts-relogin", [.string(provider), .string(id)]) != nil else { return }
        started(provider, id)
    }

    private func started(_ provider: String, _ id: String) {
        guard logins[provider]?.id != id else { return }
        logins[provider] = AccountLogin(id: id, phase: .waiting)
    }

    public func cancelLogin(_ provider: String) async {
        guard let login = logins[provider], login.phase == .waiting else { return }
        guard await desk.run("ccm:accounts-cancel", [.string(provider), .string(login.id)], force: true) != nil else { return }
        guard logins[provider] == login else { return }
        logins[provider] = AccountLogin(id: login.id, phase: .cancelled)
    }

    public func pick(_ provider: String, _ id: String) async {
        guard desk.idle else { return }
        willPick()
        guard await desk.run("ccm:accounts-pick", [.string(provider), .string(id)]) != nil else { return }
        await store.fetch(Self.list)
        onChanged()
    }

    public func askRemove(_ provider: String, _ id: String) {
        guard desk.idle, removable(provider, id) else { return }
        removing = AccountRef(provider: provider, id: id)
    }

    public func dropRemove() { removing = nil }

    private func removable(_ provider: String, _ id: String) -> Bool {
        blocks.first { $0.provider == provider }?.rows.contains { $0.id == id && $0.canRemove } ?? false
    }

    public func confirmRemove() async {
        guard let ref = removing else { return }
        removing = nil
        guard removable(ref.provider, ref.id) else {
            desk.say(SetupNote("m4.acc.err.changed"))
            return
        }
        let used = inUse(ref.provider).map { JSONValue.string($0) }
        guard await desk.run("ccm:accounts-remove", [.string(ref.provider), .string(ref.id), .array(used)]) != nil else { return }
        desk.say(SetupNote("m4.acc.removed", ok: true))
        reload()
    }

    func reload() {
        if store.loaded(Self.list) { Task { [store] in await store.fetch(Self.list) } }
        onChanged()
    }

    func handle(_ event: ChannelEvent) {
        if event.name == Self.changedEvent {
            reload()
            return
        }
        guard event.name == Self.loginEvent, let (provider, login) = AccountLogin.event(event.payload) else { return }
        let settled = login.phase != .waiting
        if let current = logins[provider], current.phase == .waiting, current.id != login.id, settled {
            reload()
            return
        }
        logins[provider] = login
        if settled { reload() }
    }

    func leave() {
        desk.reset()
        removing = nil
        logins = logins.filter { $0.value.phase == .waiting }
    }
}
