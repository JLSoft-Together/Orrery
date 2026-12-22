import SwiftUI
import OrreryBridge
import OrreryUI
import FeatureInbox

struct InboxChip: View {
    let app: AppModel
    var anchor: InboxAnchor = .statusBar

    var body: some View {
        let waiting = app.inbox.waitingCount
        let total = app.inbox.total
        let tone: Tone = waiting > 0 ? .status(.waiting) : (total > 0 ? .secondary : .tertiary)
        let answerable = app.inbox.nextAnswerable(after: nil) != nil
        Button { app.shell.toggleInbox(anchor: anchor) } label: {
            HStack(spacing: Space.xs) {
                KitIcon(waiting > 0 ? Icon.status(.waiting) : .inbox, size: .sm, tone: tone)
                KitText(L.f("inbox.chip", total), waiting > 0 ? .smallStrong : .small, tone: waiting > 0 ? .primary : .secondary).fixedSize()
                if answerable, anchor == .statusBar, app.settings.prefs.flag("keyHints"), let key = CommandId.answerNext.shortcut { KeyHint(key) }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(L.f("inbox.chip.help", CommandId.answerNext.shortcut?.display ?? ""))
        .accessibilityLabel(A11yText.joined(A11yText.tone(tone), L.f("inbox.chip", total)))
        .accessibilityValue(A11yText.fold(app.shell.inboxOpen && app.shell.inboxAnchor == anchor) ?? "")
        .accessibilityHint(L.f("inbox.chip.help", CommandId.answerNext.shortcut?.display ?? ""))
        .kitID("chip", anchor == .titleBar ? "inbox-title" : "inbox")
        .popover(isPresented: Binding(get: { app.shell.inboxOpen && app.shell.inboxAnchor == anchor }, set: { if !$0, app.shell.inboxAnchor == anchor { app.shell.closeInbox() } }), arrowEdge: anchor == .titleBar ? .bottom : .top) {
            InboxPanel(model: app.inbox, actions: panelActions, openPage: { app.openInboxPage() })
        }
    }

    private var panelActions: InboxActions {
        var a = app.inboxActions
        a.close = { app.shell.closeInbox() }
        return a
    }
}
