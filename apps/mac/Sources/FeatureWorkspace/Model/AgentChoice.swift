import Foundation
import OrreryBridge

public struct AgentCandidate: Equatable, Identifiable, Sendable {
    public var id: String
    public var title: String
    public var subtitle: String
    public var status: SessionStatus?
}

public enum AgentChoice {
    public enum Resolution: Equatable, Sendable {
        case none
        case single(String)
        case choose([AgentCandidate])
    }

    public static func candidates(tabs: [PaneTab], mru: [String], status: (PaneTab) -> SessionStatus?, subtitle: (PaneTab) -> String) -> [AgentCandidate] {
        let rank = Dictionary(mru.enumerated().map { ($1, $0) }, uniquingKeysWith: { a, _ in a })
        return tabs
            .filter { $0.session != nil }
            .sorted { (rank[$0.id] ?? Int.max) < (rank[$1.id] ?? Int.max) }
            .map { AgentCandidate(id: $0.id, title: $0.title, subtitle: subtitle($0), status: status($0)) }
    }

    public static func resolve(_ list: [AgentCandidate]) -> Resolution {
        switch list.count {
        case 0: .none
        case 1: .single(list[0].id)
        default: .choose(list)
        }
    }
}

public struct AgentChoiceRequest {
    public var candidates: [AgentCandidate]
    public var pick: (String) -> Void
}

extension WorkspaceModel {
    public func chooseAgent(candidates: [AgentCandidate], pick: @escaping (String) -> Void) {
        switch AgentChoice.resolve(candidates) {
        case .none: break
        case .single(let id): pick(id)
        case .choose(let list): agentChoice = AgentChoiceRequest(candidates: list, pick: pick)
        }
    }
}
