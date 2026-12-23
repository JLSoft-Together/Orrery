import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum TeleSheetStep: Int, Sendable, CaseIterable {
    case token, start, done

    public var key: String {
        switch self {
        case .token: "k1.tele.step.token"
        case .start: "k1.tele.step.start"
        case .done: "k1.tele.step.done"
        }
    }

    public static func of(configured: Bool, owner: Bool, editing: Bool) -> TeleSheetStep {
        if !configured || editing { return .token }
        return owner ? .done : .start
    }
}

public enum BotToken {
    public static func shaped(_ raw: String?) -> String? {
        guard let s = raw?.trimmingCharacters(in: .whitespacesAndNewlines), s.wholeMatch(of: /[0-9]{5,15}:[A-Za-z0-9_-]{30,64}/) != nil else { return nil }
        return s
    }

    public static func masked(_ token: String) -> String {
        "\(token.prefix { $0 != ":" }.prefix(4))\u{2026}:\u{2022}\u{2022}\u{2022}\u{2022}"
    }
}

public struct FoundToken: Equatable, CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable {
    let token: String
    public var bot: String?
    public var bad = false
    public var failure: SetupNote?

    public var masked: String { BotToken.masked(token) }
    public var description: String { masked }
    public var debugDescription: String { masked }
    public var customMirror: Mirror { Mirror(self, children: ["token": masked, "bot": bot ?? "", "bad": bad, "failure": failure?.key ?? ""]) }
}

@MainActor
@Observable
public final class TeleSheetModel {
    static let check = "ccm:telegram-check-token"

    public private(set) var isOpen = false
    public private(set) var found: FoundToken?
    public var manual = false
    public var more = false
    public private(set) var testSent = false
    public let telegram: TelegramModel
    @ObservationIgnored private let store: SettingsChannelStore
    @ObservationIgnored private let readClipboard: @MainActor () -> String?
    @ObservationIgnored private var ticket = 0
    @ObservationIgnored private var armed = false

    init(telegram: TelegramModel, store: SettingsChannelStore, readClipboard: @escaping @MainActor () -> String?) {
        self.telegram = telegram
        self.store = store
        self.readClipboard = readClipboard
        telegram.onOwner = { [weak self] in self?.ownerArrived() }
    }

    public var state: TeleState { telegram.current }

    public var step: TeleSheetStep {
        TeleSheetStep.of(configured: state.configured, owner: state.owner != nil, editing: telegram.editing)
    }

    private func alive(_ mine: Int) -> Bool { isOpen && mine == ticket }

    public func open() async {
        ticket += 1
        isOpen = true
        reset()
        telegram.enter()
        telegram.desk.say(nil)
        await store.fetch(TelegramModel.state)
    }

    private func reset() {
        found = nil
        manual = false
        more = false
        testSent = false
        armed = false
    }

    public func close() {
        guard isOpen else { return }
        isOpen = false
        ticket += 1
        reset()
        telegram.leave()
    }

    public func windowFocused() async {
        guard isOpen, step == .token, store.value(TelegramModel.state) != nil else { return }
        guard let token = BotToken.shaped(readClipboard()), found?.token != token || found?.failure != nil else { return }
        await verify(token)
    }

    public func recheck() async {
        guard isOpen, let f = found, f.failure != nil else { return }
        await verify(f.token)
    }

    private func verify(_ token: String) async {
        found = FoundToken(token: token)
        let mine = ticket
        let reply = await telegram.desk.hub?.call(Self.check, [.string(token)]) ?? .failure(.offline)
        guard alive(mine), found?.token == token else { return }
        switch reply {
        case .failure(let e):
            found = FoundToken(token: token, failure: SetupNote(e.key))
        case .success(let v):
            if v["ok"]?.bool == true, let bot = v["bot"]?.string {
                found = FoundToken(token: token, bot: "@\(bot)")
                return
            }
            let code = SetupText.failure(v) ?? "failed"
            found = code == "token" ? FoundToken(token: token, bad: true) : FoundToken(token: token, failure: SetupNote(TelegramModel.errorKey(code)))
        }
    }

    public func useFound() async {
        guard let f = found, !f.bad, f.bot != nil else { return }
        await save(f.token)
    }

    public func useTyped() async {
        guard let token = SetupText.take(&telegram.token) else {
            telegram.desk.say(SetupNote("m4.err.empty"))
            return
        }
        await save(token)
    }

    private func save(_ token: String) async {
        let mine = ticket
        let ok = await telegram.change(TelegramModel.set, [.object(["token": .string(token)])], secret: token)
        guard ok, alive(mine) else { return }
        telegram.edit(false)
        found = nil
        manual = false
        if state.owner == nil { await startPairing() }
    }

    public func startPairing() async {
        guard isOpen else { return }
        armed = true
        await telegram.startPairing()
    }

    private func ownerArrived() {
        guard isOpen, armed else { return }
        armed = false
        let mine = ticket
        Task { [weak self] in await self?.finish(mine) }
    }

    private func finish(_ mine: Int) async {
        guard alive(mine) else { return }
        let on = await telegram.change(TelegramModel.set, [.object(["enabled": .bool(true), "receiving": .bool(true)])], force: true)
        guard on, alive(mine), !state.routes.isEmpty else { return }
        let sent = await telegram.sendTest(force: true)
        if alive(mine) { testSent = sent }
    }
}
