import Foundation

public struct HubPaneInput: PaneInput {
    let hub: any TerminalHub
    let pid: @Sendable (SessionRef) async -> Int?

    public init(hub: any TerminalHub, pid: @escaping @Sendable (SessionRef) async -> Int?) {
        self.hub = hub
        self.pid = pid
    }

    func owner(_ ref: SessionRef) async -> String? {
        guard ref.isLocal, let pid = await pid(ref) else { return nil }
        return await hub.ownerOf(pid)
    }

    public func insert(_ text: String, into target: PaneTarget) async -> PaneInputResult {
        guard case .session(let ref) = target, !PasteText.clean(text).isEmpty else { return .unavailable }
        guard let owner = await owner(ref) else { return .unavailable }
        return await hub.sendKeys(owner: owner, bytes: PasteText.bracketed(text)) ? .pasted : .unavailable
    }

    public func type(key: String, session ref: SessionRef) async -> AnswerOutcome {
        guard HubAnswerSink.allowed(key), ref.isLocal else { return .refused }
        guard let owner = await owner(ref) else { return .unavailable }
        if let menu = await hub.menuChoices(owner: owner), let item = MenuAnswer.item(forKey: key, in: menu) {
            if await hub.answerMenu(owner: owner, item: item) { return .sent }
        }
        return await hub.sendKeys(owner: owner, bytes: Array(key.utf8)) ? .sent : .unavailable
    }

    public func reply(_ text: String, session ref: SessionRef) async -> AnswerOutcome {
        let clean = PasteText.clean(text)
        guard ref.isLocal, !clean.isEmpty else { return .refused }
        guard let owner = await owner(ref) else { return .unavailable }
        return await hub.sendKeys(owner: owner, bytes: Self.replyBytes(clean)) ? .sent : .unavailable
    }

    public static func replyBytes(_ text: String) -> [UInt8] {
        PasteText.bracketed(text) + Array("\r".utf8)
    }
}

public struct HubAnswerSink: AnswerSink {
    let input: HubPaneInput

    public init(input: HubPaneInput) {
        self.input = input
    }

    public static func allowed(_ key: String) -> Bool {
        key.count == 1 && key.unicodeScalars.allSatisfy { $0.isASCII && CharacterSet.alphanumerics.contains($0) }
    }

    public func answer(machine: String, session: String, key: String) async -> AnswerOutcome {
        guard machine == MachineInfo.localId else { return .refused }
        return await input.type(key: key, session: SessionRef(machine: machine, id: session))
    }
}
