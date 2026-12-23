import AppKit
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
    case relayToken, relayClipboard, relayQuick, relayOff
    case includeContent(id: String, name: String)
    case share(keys: [String], names: [String], ttl: Int)
    case revokeLink(String)
    case sendApk(id: String, name: String)
    case removePush
}

@MainActor
@Observable
public final class RemoteModel {
    static let status = "ccm:remote-status"
    static let guardChannel = "ccm:remote-guard"
    static let event = "ccm:remote-changed"

    public let desk: SetupDesk
    public let pairing = PhonePairing()
    public internal(set) var asking: RemoteAsk?
    public private(set) var checks: [String: PhoneCheck] = [:]
    public private(set) var renaming: String?
    public var alias = ""
    public var trustText = ""
    public var blockText = ""
    public var ttl: BlockTTL = .hour
    public var relayToken = ""
    public internal(set) var relayAccounts: [RelayAccount] = []
    @ObservationIgnored var relayQuickPick = false
    public internal(set) var shareKeys: [String] = []
    public var shareTTL = ShareLimits.presets[0]
    public internal(set) var created: GuestCreated?
    public internal(set) var installLive: InstallLive?
    @ObservationIgnored public var sharePanes: () -> [SharePane] = { [] }
    @ObservationIgnored var copy: (String) -> Void = { text in
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }
    @ObservationIgnored var now: () -> Date = { Date() } {
        didSet { pairing.now = now }
    }
    @ObservationIgnored let store: SettingsChannelStore

    init(store: SettingsChannelStore) {
        self.store = store
        desk = SetupDesk { Self.failure($0) }
        desk.late = { [weak self] channel in Task { await self?.reloadLate(channel) } }
    }

    nonisolated static func failure(_ code: String) -> SetupNote? {
        switch code {
        case "cancelled": nil
        case "token_invalid", "no_account", "no_token", "keyring", "not_configured", "no_device": SetupNote("m4b.err.\(code)")
        case "file_missing", "file_too_big", "bad_json", "bad_service_account", "no_android_client", "mismatch_project": SetupNote("m4b.err.\(code)")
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

    private func reloadLate(_ channel: String) async {
        await reload()
        if channel.hasPrefix("ccm:remote-relay") { await store.fetch(Self.relay) }
        if channel == Self.guest { await reloadGuest() }
        if channel == Self.install { await stopInstall() }
    }

    @discardableResult
    func act(_ channel: String, _ args: [JSONValue]) async -> Bool {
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

    func enableNow() async {
        guard desk.idle else { return }
        await storeStatus("ccm:remote-enable", true)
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

    public func dropAsk() {
        if asking == .relayToken { relayToken = "" }
        asking = nil
    }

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
        case .revokeAll:
            if await act("ccm:remote-revoke-all", []) {
                created = nil
                await reloadGuest()
            }
        case .unblock(let key): await guardOp("unblock", ["key": .string(key)])
        case .notMe(_, _, let args): await act(Self.guardChannel, [args])
        case .block(let cidr, let ttl):
            if await guardOp("block", ["cidr": .string(cidr), "ttl": ttl.json]) { blockText = "" }
        case .trust(let cidr):
            if await guardOp("trust-add", ["cidr": .string(cidr)]) { trustText = "" }
        case .relayToken: await sendRelayToken()
        case .relayClipboard: await clipboardRelay()
        case .relayQuick: await quickRelay()
        case .relayOff: await removeRelay(deleteWorker: false)
        case .includeContent(let id, _):
            if known(id) != nil { await sendPush(id, ["content": .bool(true)]) }
        case .share(let keys, _, let ttl): await createLink(keys, ttl)
        case .revokeLink(let id): await revokeLink(id)
        case .sendApk(let id, _): await sendApk(id)
        case .removePush: await removePush()
        }
    }

    func known(_ id: String) -> PairedDevice? {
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
        let old = statusJSON
        store.put(Self.status, event.payload)
        let changed: ([String]) -> Bool = { keys in keys.contains { old?[$0] != event.payload[$0] } }
        if changed(["guardRev"]) { Task { [store] in await store.fetch(Self.guardChannel) } }
        if changed(["relay", "relayUrl", "relayRegistered"]), store.loaded(Self.relay) { Task { [store] in await store.fetch(Self.relay) } }
        if changed(["enabled", "running"]) {
            if event.payload["running"]?.bool != true { installLive = nil }
            if store.loaded(Self.install) { Task { [store] in await store.fetch(Self.install) } }
        }
        if changed(["guestRev"]), store.loaded(Self.guest) { Task { [weak self] in await self?.reloadGuest() } }
    }

    func leave() {
        pairing.stop()
        if installLive != nil || desk.busy.contains(Self.install) {
            installLive = nil
            Task { await stopInstall() }
        }
        desk.reset()
        asking = nil
        checks = [:]
        rename(nil)
        trustText = ""
        blockText = ""
        ttl = .hour
        relayToken = ""
        relayAccounts = []
        relayQuickPick = false
        shareKeys = []
        shareTTL = ShareLimits.presets[0]
        created = nil
    }
}
