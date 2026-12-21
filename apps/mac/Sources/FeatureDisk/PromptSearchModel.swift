import Foundation
import Observation
import OrreryBridge

public enum PromptSearchPhase: Sendable, Equatable {
    case idle, running, done, capped, cancelled, failed
}

@MainActor
@Observable
public final class PromptSearchModel {
    public static let ranges = [7, 30, 90, 0]

    public var query = ""
    public var days = 30
    public private(set) var searchId: String?
    public private(set) var phase = PromptSearchPhase.idle
    public private(set) var hits: [PromptHit] = []
    public private(set) var filesDone = 0
    public private(set) var filesTotal = 0
    public var send: (ClientCommand) -> Void = { _ in }
    @ObservationIgnored public var startDeadline: Duration = .seconds(10)
    @ObservationIgnored public var makeId: () -> String = { UUID().uuidString }
    @ObservationIgnored private var deadline: Task<Void, Never>?
    @ObservationIgnored private var lastText: String?

    public init() {}

    public var trimmed: String { query.trimmingCharacters(in: .whitespacesAndNewlines) }
    public var running: Bool { phase == .running }
    public var canRun: Bool { !trimmed.isEmpty && !running }
    public var terms: [String] { PromptHighlight.terms(trimmed) }

    public var progress: Double {
        filesTotal > 0 ? min(1, Double(filesDone) / Double(filesTotal)) : 0
    }

    public func run() {
        let q = String(trimmed.prefix(200))
        guard !q.isEmpty else { return }
        if let id = searchId, running { send(.promptSearchCancel(searchId: id)) }
        let id = makeId()
        searchId = id
        phase = .running
        hits = []
        filesDone = 0
        filesTotal = 0
        send(.promptSearchStart(searchId: id, query: q, days: days, project: nil))
        armDeadline(id)
    }

    public func cancel() {
        guard running, let id = searchId else { return }
        deadline?.cancel()
        send(.promptSearchCancel(searchId: id))
        phase = .cancelled
    }

    public func rerunIfActive() {
        if searchId != nil, !trimmed.isEmpty { run() }
    }

    public func apply(_ text: String?) {
        guard text != lastText else { return }
        lastText = text
        guard let r = PromptSearchResult.decode(text), r.searchId == searchId, phase == .running || phase == .done || phase == .capped else { return }
        hits = r.hits
        filesDone = r.filesDone
        filesTotal = r.filesTotal
        switch r.state {
        case "done": phase = .done
        case "capped": phase = .capped
        case "cancelled": phase = .cancelled
        case "failed": phase = .failed
        default: phase = .running
        }
        if phase == .running, let id = searchId { armDeadline(id) } else { deadline?.cancel() }
    }

    public func clear() {
        deadline?.cancel()
        if running, let id = searchId { send(.promptSearchCancel(searchId: id)) }
        searchId = nil
        phase = .idle
        hits = []
    }

    private func armDeadline(_ id: String) {
        deadline?.cancel()
        let wait = startDeadline
        deadline = Task { [weak self] in
            try? await Task.sleep(for: wait)
            guard !Task.isCancelled, let self, self.searchId == id, self.phase == .running else { return }
            self.phase = .failed
            self.send(.promptSearchCancel(searchId: id))
        }
    }
}
