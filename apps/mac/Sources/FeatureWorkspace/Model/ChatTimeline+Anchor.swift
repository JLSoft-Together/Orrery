import Foundation
import OrreryBridge

extension ChatTurnCards {
    public static func make(_ turns: [PlanTurn], activity: [ActivityEvent], base: [ChatItem]) -> [ChatTurnCards] {
        guard !turns.isEmpty else { return [] }
        let present = Set(base.map(\.id))
        let timed: [(id: String, at: Double)] = activity.compactMap { e in
            guard present.contains(e.id), let at = ISOFast.seconds(e.at) else { return nil }
            return (e.id, at)
        }
        return turns.map { turn in
            let anchor = turn.nextPromptAt.flatMap { cut in timed.last { $0.at < cut }?.id }
            return ChatTurnCards(anchor: anchor, plan: turn.plan, files: turn.files)
        }
    }
}
