import Foundation
import OrreryBridge

public struct ChatTurnCards: Sendable, Equatable {
    public var anchor: String?
    public var plan: PlanCardModel?
    public var files: ChangedFilesModel?

    public init(anchor: String? = nil, plan: PlanCardModel? = nil, files: ChangedFilesModel? = nil) {
        self.anchor = anchor
        self.plan = plan
        self.files = files
    }
}

extension ChatTimeline {
    public static func inserting(_ turns: [ChatTurnCards], into items: [ChatItem]) -> [ChatItem] {
        guard !turns.isEmpty else { return items }
        var out = items
        let tail = out.last.map { if case .needsYou = $0.kind { return true } else { return false } } ?? false
        var placed: [String: Int] = [:]
        for turn in turns {
            var cards: [ChatItem] = []
            if let plan = turn.plan { cards.append(ChatItem(id: "plan:\(plan.id)", kind: .plan(plan))) }
            if let files = turn.files { cards.append(ChatItem(id: "files:\(files.id)", kind: .changedFiles(files))) }
            guard !cards.isEmpty else { continue }
            if let anchor = turn.anchor, let i = out.firstIndex(where: { $0.id == anchor }) {
                let shift = placed[anchor, default: 0]
                out.insert(contentsOf: cards, at: i + 1 + shift)
                placed[anchor] = shift + cards.count
            } else {
                out.insert(contentsOf: cards, at: tail ? out.count - 1 : out.count)
            }
        }
        return out
    }

    public static func lastPlanItemId(in items: [ChatItem]) -> String? {
        items.last { if case .plan = $0.kind { return true } else { return false } }?.id
    }
}
