import Foundation
import OrreryBridge
import OrreryUI
import FeatureInbox

extension AppModel {
    var inboxActions: InboxActions {
        InboxActions(
            answer: { [weak self] in self?.answer(cardId: $0, choice: $1) },
            openPane: { [weak self] in self?.openSession($0) },
            viewDiff: { [weak self] in self?.viewDiff($0) },
            review: { [weak self] in self?.reviewWithCodex($0) },
            snooze: { [weak self] in self?.snoozeFromInbox($0) },
            close: { [weak self] in self?.page = .workspace },
            dismissed: { [weak self] in self?.inboxDismissed($0) }
        )
    }

    func inboxDismissed(_ cardId: String) {
        showToast(ToastItem(.inbox, title: L.s("inbox.toast.dismissed"), actionTitle: L.s("toast.undo")) { [weak self] in
            self?.inbox.restore(cardId)
        })
    }

    func snoozeFromInbox(_ ref: SessionRef) {
        guard ref.isLocal, let t = session(ref), SnoozeRules.allowed(t), !isSnoozed(ref) else { return }
        snooze(ref, minutes: 15)
        showToast(ToastItem(.snooze, title: L.s("inbox.toast.snoozed"), actionTitle: L.s("toast.undo")) { [weak self] in
            self?.snooze(ref, minutes: nil)
        })
    }

    func openInboxPage() {
        shell.inboxOpen = false
        page = .inbox
    }
}
