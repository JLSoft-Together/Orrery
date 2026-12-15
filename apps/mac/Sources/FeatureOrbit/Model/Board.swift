import Foundation
import OrreryBridge

public enum BoardColumnKind: String, Sendable, CaseIterable {
    case running, needs, failed, done

    public static func of(_ card: OrbitCard) -> BoardColumnKind {
        if card.failed { return .failed }
        switch card.bucket {
        case .needs: return .needs
        case .running: return .running
        case .idle, .ended: return .done
        }
    }

    public var status: SessionStatus {
        switch self {
        case .running: .working
        case .needs: .waiting
        case .failed: .error
        case .done: .done
        }
    }
}

public struct BoardColumn: Sendable, Equatable, Identifiable {
    public var kind: BoardColumnKind
    public var cards: [OrbitCard]
    public var strip: Bool
    public var id: String { kind.rawValue }
}

public enum BoardBuilder {
    public static func columns(_ cards: [OrbitCard], expanded: Set<BoardColumnKind>) -> [BoardColumn] {
        var groups: [BoardColumnKind: [OrbitCard]] = [:]
        for c in cards { groups[BoardColumnKind.of(c), default: []].append(c) }
        return BoardColumnKind.allCases.map { kind in
            let list = groups[kind] ?? []
            return BoardColumn(kind: kind, cards: list, strip: list.isEmpty && !expanded.contains(kind))
        }
    }
}

public struct CommandRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var ref: SessionRef
    public var title: String
    public var command: String
    public var tool: String
    public var provider: Provider
    public var subagent: Bool
    public var startedAt: String?
    public var waiting: Bool
}

public enum CommandRows {
    public static func build(_ inputs: [OrbitMachineInput]) -> [CommandRow] {
        var rows: [(CommandRow, Double?)] = []
        for input in inputs {
            for a in input.state.agents.values {
                guard let tool = a.currentTool, a.status == .working || a.status == .waiting else { continue }
                guard let t = input.state.terminals[a.terminalId], t.status != .stale, !t.isEnded else { continue }
                let started = a.currentToolStartedAt.flatMap { Format.date($0)?.timeIntervalSince1970 }
                let row = CommandRow(
                    id: "\(input.info.id)|\(a.id)", ref: SessionRef(machine: input.info.id, id: t.id), title: t.displayName,
                    command: String((a.currentToolSummary?.isEmpty == false ? a.currentToolSummary! : tool).prefix(200)), tool: tool,
                    provider: a.provider ?? t.provider ?? .claude, subagent: a.role == .subagent,
                    startedAt: started == nil ? nil : a.currentToolStartedAt,
                    waiting: a.status == .waiting || (a.role == .main && t.status == .waiting)
                )
                rows.append((row, started))
            }
        }
        return rows.sorted { x, y in
            switch (x.1, y.1) {
            case (nil, .some): return false
            case (.some, nil): return true
            case let (.some(a), .some(b)) where a != b: return a < b
            default: return x.0.id < y.0.id
            }
        }.map(\.0)
    }

    public static func longest(_ rows: [CommandRow]) -> CommandRow? {
        rows.first { $0.startedAt != nil } ?? rows.first
    }
}

public struct CompactGroups: Sendable, Equatable {
    public static let longWait: TimeInterval = 5 * 60

    public var waiting: [OrbitCard] = []
    public var running: [OrbitCard] = []
    public var other: [OrbitCard] = []

    public var isEmpty: Bool { waiting.isEmpty && running.isEmpty && other.isEmpty }

    public static func build(_ cards: [OrbitCard], now: Date) -> CompactGroups {
        var g = CompactGroups()
        for c in cards where c.bucket != .ended {
            switch c.bucket {
            case .needs: g.waiting.append(c)
            case .running: g.running.append(c)
            default: g.other.append(c)
            }
        }
        g.waiting.sort { a, b in
            let sa = a.snoozed(at: now)
            let sb = b.snoozed(at: now)
            if sa != sb { return sb }
            return (a.detailSince ?? "", a.id) < (b.detailSince ?? "", b.id)
        }
        return g
    }

    public static func isLong(_ card: OrbitCard, now: Date) -> Bool {
        guard card.bucket == .needs, let d = Format.date(card.detailSince) else { return false }
        return now.timeIntervalSince(d) >= longWait
    }
}
