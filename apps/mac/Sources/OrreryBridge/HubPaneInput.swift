import Foundation

public struct HubPaneInput: PaneInput {
    let hub: any TerminalHub
    let pid: @Sendable (SessionRef) async -> Int?
    let wait: Duration

    public init(hub: any TerminalHub, wait: Duration = .seconds(3), pid: @escaping @Sendable (SessionRef) async -> Int?) {
        self.hub = hub
        self.pid = pid
        self.wait = wait
    }

    public func insert(_ text: String, into target: PaneTarget) async -> PaneInputResult {
        guard case .session(let ref) = target, ref.isLocal, !PasteText.clean(text).isEmpty else { return .unavailable }
        guard let pid = await pid(ref), let owner = await hub.owners([pid])[pid] else { return .unavailable }
        guard let session = await hub.open(.attach(id: owner, view: true), cols: 0, rows: 0) else { return .unavailable }
        let ready = await Self.firstReady(session.events, within: wait)
        defer { session.pane.detach() }
        guard ready else { return .unavailable }
        return session.pane.input(PasteText.bracketed(text)) ? .pasted : .unavailable
    }

    public func type(key: String, session ref: SessionRef) async -> AnswerOutcome {
        guard HubAnswerSink.allowed(key), ref.isLocal else { return .refused }
        guard let pid = await pid(ref), let owner = await hub.owners([pid])[pid] else { return .unavailable }
        guard let session = await hub.open(.attach(id: owner, view: true), cols: 0, rows: 0) else { return .unavailable }
        let ready = await Self.firstReady(session.events, within: wait)
        defer { session.pane.detach() }
        guard ready else { return .unavailable }
        return session.pane.input(Array(key.utf8)) ? .sent : .unavailable
    }

    public func reply(_ text: String, session ref: SessionRef) async -> AnswerOutcome {
        let clean = PasteText.clean(text)
        guard ref.isLocal, !clean.isEmpty else { return .refused }
        guard let pid = await pid(ref), let owner = await hub.owners([pid])[pid] else { return .unavailable }
        guard let session = await hub.open(.attach(id: owner, view: true), cols: 0, rows: 0) else { return .unavailable }
        let ready = await Self.firstReady(session.events, within: wait)
        defer { session.pane.detach() }
        guard ready else { return .unavailable }
        return session.pane.input(Self.replyBytes(clean)) ? .sent : .unavailable
    }

    public static func replyBytes(_ text: String) -> [UInt8] {
        PasteText.bracketed(text) + Array("\r".utf8)
    }

    static func firstReady(_ events: AsyncStream<HubEvent>, within limit: Duration) async -> Bool {
        await withTaskGroup(of: Bool.self) { group in
            group.addTask {
                for await ev in events {
                    if case .ready = ev { return true }
                    if ev.ends { return false }
                }
                return false
            }
            group.addTask {
                try? await Task.sleep(for: limit)
                return false
            }
            let first = await group.next() ?? false
            group.cancelAll()
            return first
        }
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
