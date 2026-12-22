import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum RemoteAsk: Sendable, Equatable {
    case enable
    case raise(id: String, name: String, role: PhoneRole)
    case revoke(id: String, name: String)
    case revokeAll
    case unblock(String)
    case notMe(who: String, row: Int, args: JSONValue)
    case block(String, BlockTTL)
    case trust(String)
}

@MainActor
@Observable
public final class RemoteModel {
    static let status = "ccm:remote-status"
    static let guardChannel = "ccm:remote-guard"
    static let event = "ccm:remote-changed"

    public let desk: SetupDesk
    public let pairing = PhonePairing()
    public private(set) var asking: RemoteAsk?
    public private(set) var checks: [String: PhoneCheck] = [:]
    public private(set) var renaming: String?
    public var alias = ""
    public var trustText = ""
    public var blockText = ""
    public var ttl: BlockTTL = .hour
    @ObservationIgnored var now: () -> Date = { Date() } {
        didSet { pairing.now = now }
    }
    @ObservationIgnored private let store: SettingsChannelStore

    init(store: SettingsChannelStore) {
        self.store = store
        desk = SetupDesk { Self.failure($0) }
        desk.late = { [weak self] _ in Task { await self?.reload() } }
    }

    nonisolated static func failure(_ code: String) -> SetupNote {
        switch code {
        case "invalid", "live", "full": SetupNote("m4.remote.cidr.\(code)")
        default: SetupNote("m4.remote.failed", arg: String(SetupText.clean(code).prefix(40)))
        }
    }

    public var statusJSON: JSONValue? { store.value(Self.status) }
    public var phones: [PairedDevice] { PairedDevice.list(statusJSON) }
    public var guardState: GuardState { GuardState(store.value(Self.guardChannel)) }
    public var keepAwake: Bool { statusJSON?["keepAwake"]?.bool ?? true }

    public var canPair: Bool {
        statusJSON?["enabled"]?.bool == true && statusJSON?["running"]?.bool == true
    }

    func reload() async {
        await store.fetch(Self.status)
        await store.fetch(Self.guardChannel)
    }

    @discardableResult
    private func act(_ channel: String, _ args: [JSONValue]) async -> Bool {
        guard desk.idle else { return false }
        let mine = desk.epoch
        let ok = await desk.run(channel, args, falseFails: true) != nil
        guard mine == desk.epoch else { return false }
        await reload()
        return ok
    }

    @discardableResult
    private func guardOp(_ op: String, _ extra: [String: JSONValue] = [:]) async -> Bool {
        await act(Self.guardChannel, [.object(extra.merging(["op": .string(op)]) { a, _ in a })])
    }

    private func storeStatus(_ channel: String, _ on: Bool) async {
        guard let v = await desk.run(channel, [.bool(on)], falseFails: true) else { return }
        if v["devices"]?.array != nil { store.put(Self.status, v) } else { await reload() }
    }

    public func setEnabled(_ on: Bool) async {
        guard desk.idle else { return }
        if on {
            asking = .enable
        } else {
            pairing.stop()
            await storeStatus("ccm:remote-enable", false)
        }
    }

    public func setKeepAwake(_ on: Bool) async {
        await storeStatus("ccm:remote-keep-awake", on)
    }

    public func setRole(_ phone: PairedDevice, _ role: PhoneRole) async {
        guard desk.idle else { return }
        if role > phone.phoneRole {
            asking = .raise(id: phone.id, name: phone.name, role: role)
        } else if role < phone.phoneRole {
            await sendRole(phone.id, role)
        }
    }

    private func sendRole(_ id: String, _ role: PhoneRole) async {
        await act("ccm:remote-device-role", [.object(["deviceId": .string(id), "role": .string(role.rawValue)])])
    }

    public func ask(_ a: RemoteAsk) {
        guard desk.idle else { return }
        asking = a
    }

    public func askTrust() { askCidr(trustText) { .trust($0) } }

    public func askBlock() { askCidr(blockText) { .block($0, ttl) } }

    private func askCidr(_ text: String, _ make: (String) -> RemoteAsk) {
        let typed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !typed.isEmpty else {
            desk.say(SetupNote("m4.remote.cidr.empty"))
            return
        }
        ask(make(typed))
    }

    public func dropAsk() { asking = nil }

    public func confirm() async {
        guard let a = asking else { return }
        asking = nil
        switch a {
        case .enable: await storeStatus("ccm:remote-enable", true)
        case .raise(let id, _, let role):
            guard let phone = known(id) else { return }
            if phone.phoneRole != role { await sendRole(id, role) }
        case .revoke(let id, _):
            if known(id) != nil { await act("ccm:remote-revoke", [.string(id)]) }
        case .revokeAll: await act("ccm:remote-revoke-all", [])
        case .unblock(let key): await guardOp("unblock", ["key": .string(key)])
        case .notMe(_, _, let args): await act(Self.guardChannel, [args])
        case .block(let cidr, let ttl):
            if await guardOp("block", ["cidr": .string(cidr), "ttl": ttl.json]) { blockText = "" }
        case .trust(let cidr):
            if await guardOp("trust-add", ["cidr": .string(cidr)]) { trustText = "" }
        }
    }

    private func known(_ id: String) -> PairedDevice? {
        let phone = phones.first { $0.id == id }
        if phone == nil { desk.say(SetupNote("m4.remote.gone")) }
        return phone
    }

    public func untrust(_ cidr: String) async {
        await guardOp("trust-remove", ["cidr": .string(cidr)])
    }

    public func rename(_ phone: PairedDevice?) {
        renaming = phone?.id
        alias = phone?.name ?? ""
    }

    public func saveName() async {
        guard let id = renaming else { return }
        if await act("ccm:remote-device-rename", [.object(["deviceId": .string(id), "name": .string(alias)])]), renaming == id { rename(nil) }
    }

    public func check(_ id: String) async {
        guard checks[id] != .running else { return }
        let mine = desk.epoch
        checks[id] = .running
        let reply = await desk.hub?.call("ccm:remote-check", [.string(id)]) ?? .failure(.offline)
        guard mine == desk.epoch else { return }
        if case .success(let v) = reply { checks[id] = PhoneCheck(v) } else { checks[id] = .failed }
    }

    public func startPairing() {
        guard canPair else { return }
        pairing.begin(from: statusJSON)
    }

    func handle(_ event: ChannelEvent) {
        guard event.name == Self.event, event.payload["devices"]?.array != nil else { return }
        pairing.seen(event.payload)
        guard store.loaded(Self.status) else { return }
        let before = statusJSON?["guardRev"]?.number
        store.put(Self.status, event.payload)
        if before != event.payload["guardRev"]?.number { Task { [store] in await store.fetch(Self.guardChannel) } }
    }

    func leave() {
        pairing.stop()
        desk.reset()
        asking = nil
        checks = [:]
        rename(nil)
        trustText = ""
        blockText = ""
        ttl = .hour
    }
}
