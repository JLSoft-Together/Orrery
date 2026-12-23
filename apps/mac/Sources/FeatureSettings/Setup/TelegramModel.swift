import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum TeleAsk: Sendable, Equatable {
    case clearToken, unpair
}

@MainActor
@Observable
public final class TelegramModel {
    static let state = "ccm:telegram-state"
    static let set = "ccm:telegram-set"
    static let pair = "ccm:telegram-pair"
    static let event = "ccm:telegram-event"
    public static let botFather = "https://t.me/BotFather"

    public let desk: SetupDesk
    public var token = ""
    public private(set) var editing = false
    public private(set) var asking: TeleAsk?
    public private(set) var pairing: TelePairing?
    public private(set) var left = 0
    public private(set) var project: String?
    public private(set) var chats: [TeleChat]?
    public var templateLabel = ""
    public var templateText = ""
    @ObservationIgnored var now: () -> Date = { Date() }
    @ObservationIgnored var onOwner: (() -> Void)?
    @ObservationIgnored private var active = false
    @ObservationIgnored private var ticker: Task<Void, Never>?
    @ObservationIgnored private let store: SettingsChannelStore

    init(store: SettingsChannelStore) {
        self.store = store
        desk = SetupDesk { SetupNote(Self.errorKey($0)) }
        desk.late = { [weak self] channel in self?.arrivedLate(channel) }
    }

    nonisolated static func errorKey(_ code: String) -> String {
        switch code {
        case "keychain": "m4.tele.err.keychain"
        case "invalid-token": "m4.tele.err.token"
        case "not-paired": "m4.tele.err.notPaired"
        case "offline", "network", "timeout": "m4.tele.err.network"
        case "invalid-project": "m4.tele.err.project"
        case "invalid-link": "m4.tele.err.link"
        case "too-many": "m4.tele.err.tooMany"
        case "no-rights": "m4.tele.err.rights"
        default: "m4.tele.err.failed"
        }
    }

    public var current: TeleState { TeleState(store.value(Self.state)) }

    private var nowMs: Double { now().timeIntervalSince1970 * 1000 }

    func intake(_ v: JSONValue) -> JSONValue {
        if active, let next = TelePairing(v, now: nowMs) {
            pairing = next
            left = next.left(nowMs)
            startTicker()
        } else {
            endPairing()
        }
        return TelePairing.scrub(v)
    }

    private func startTicker() {
        guard ticker == nil else { return }
        ticker = KitTimer.every({ .seconds(1) }) { [weak self] in self?.tick() ?? false }
    }

    private func endPairing() {
        pairing = nil
        left = 0
        ticker?.cancel()
        ticker = nil
    }

    @discardableResult
    func tick() -> Bool {
        guard let p = pairing else { return false }
        left = max(0, p.left(nowMs))
        guard left == 0 else { return true }
        endPairing()
        desk.say(SetupNote("m4.tele.pairExpired"))
        return false
    }

    private func keep(_ v: JSONValue) {
        guard let next = v["state"], next.object != nil else { return }
        let had = current.owner != nil
        store.put(Self.state, next)
        if !had, current.owner != nil { onOwner?() }
    }

    @discardableResult
    func change(_ channel: String, _ args: [JSONValue], secret: String? = nil, done: String? = nil, force: Bool = false) async -> Bool {
        guard let v = await desk.run(channel, args, secret: secret, force: force) else { return false }
        keep(v)
        if let done { desk.say(SetupNote(done, ok: true)) }
        return true
    }

    public func saveToken() async {
        guard desk.idle else { return }
        guard let secret = SetupText.take(&token) else {
            desk.say(SetupNote("m4.err.empty"))
            return
        }
        if await change(Self.set, [.object(["token": .string(secret)])], secret: secret, done: "m4.tele.saved") { editing = false }
    }

    public func edit(_ on: Bool) {
        editing = on
        token = ""
        asking = nil
    }

    public func ask(_ a: TeleAsk) {
        guard desk.idle else { return }
        asking = a
    }

    public func dropAsk() { asking = nil }

    public func confirm() async {
        guard let a = asking else { return }
        asking = nil
        switch a {
        case .clearToken: await change(Self.set, [.object(["token": .string("")])], done: "m4.tele.cleared")
        case .unpair: await change("ccm:telegram-unpair", [], done: "m4.tele.unpaired")
        }
    }

    public func setFlag(_ key: String, _ on: Bool) async {
        await change(Self.set, [.object([key: .bool(on)])])
    }

    public func startPairing() async {
        guard current.configured else { return }
        await change(Self.pair, [.bool(true)])
    }

    public func stopPairing() async {
        guard desk.idle else { return }
        endPairing()
        await change(Self.pair, [.bool(false)])
    }

    @discardableResult
    public func sendTest(force: Bool = false) async -> Bool {
        guard !current.routes.isEmpty else {
            desk.say(SetupNote("m4.tele.noRoute"))
            return false
        }
        guard await desk.run("ccm:telegram-test", [], force: force) != nil else { return false }
        desk.say(SetupNote("m4.tele.sent", ok: true))
        return true
    }

    public func choose(project dir: String?) {
        guard active else { return }
        project = dir.flatMap { $0.trimmingCharacters(in: .whitespaces).isEmpty ? nil : $0 }
    }

    public func linkTopic(_ chat: String, thread: Int) async {
        guard let project else { return desk.say(SetupNote("m4.tele.err.project")) }
        let args: JSONValue = .object(["project": .string(project), "chatId": .string(chat), "threadId": .number(Double(thread))])
        if await change("ccm:telegram-route-set", [args], done: "m4.tele.route.added") { self.project = nil }
    }

    public func removeRoute(_ project: String) async {
        await change("ccm:telegram-route-remove", [.string(project)])
    }

    public func findGroups() async {
        guard let v = await desk.run("ccm:telegram-discover", [.bool(false)]) else { return }
        chats = TeleChat.forums(v)
    }

    public func createTopic(_ chat: String) async {
        guard let project else { return desk.say(SetupNote("m4.tele.err.project")) }
        let name = String(TeleState.projectName(project).prefix(128))
        let args: JSONValue = .object(["chatId": .string(chat), "project": .string(project), "name": .string(name)])
        if await change("ccm:telegram-create-topic", [args], done: "m4.tele.route.topicMade") { self.project = nil }
    }

    func handle(_ event: ChannelEvent) {
        guard event.name == Self.event, store.loaded(Self.state) else { return }
        keep(event.payload)
    }

    private func arrivedLate(_ channel: String) {
        Task { [weak self] in
            guard let self else { return }
            if channel == Self.pair, self.pairing == nil, self.desk.idle { await self.closeCode() }
            await self.store.fetch(Self.state)
        }
    }

    private func closeCode() async {
        _ = await desk.hub?.call(Self.pair, [.bool(false)])
    }

    func enter() { active = true }

    func leave() {
        let open = pairing != nil
        active = false
        endPairing()
        token = ""
        editing = false
        asking = nil
        project = nil
        chats = nil
        templateLabel = ""
        templateText = ""
        desk.reset()
        if open { Task { await closeCode() } }
    }
}
