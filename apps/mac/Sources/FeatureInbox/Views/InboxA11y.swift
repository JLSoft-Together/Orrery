import Foundation
import OrreryBridge
import OrreryUI

public enum InboxA11y {
    public static func cardLabel(_ card: InboxCard) -> String {
        A11yText.joined(
            A11yText.tone(.status(card.status)),
            L.s("inbox.kind.\(card.kind.rawValue)"),
            card.provider.rawValue,
            card.message,
            card.diff.map { L.f("inbox.diff", $0.files, $0.insertions, $0.deletions) }
        )
    }

    public static func groupLabel(_ group: InboxGroup) -> String {
        A11yText.joined(
            group.machine.name,
            [group.project, group.branch].compactMap { $0 }.joined(separator: " / "),
            group.sessionTitle
        )
    }
}
