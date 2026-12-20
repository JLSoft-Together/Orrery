import SwiftUI
import OrreryBridge
import OrreryUI

struct AgentChoiceDialog: View {
    let candidates: [AgentCandidate]
    let pick: (String) -> Void
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.sessions, title: L.s("ws.agentChoice.title"), dismiss: dismiss, size: .sm) {
            KitText(L.s("ws.agentChoice.hint"), .small, tone: .tertiary)
            VStack(spacing: Space.xs) {
                ForEach(candidates) { c in
                    OptionCard(c.title, subtitle: c.subtitle.isEmpty ? nil : c.subtitle, selected: false, compact: true) {
                        pick(c.id)
                    } leading: {
                        if let s = c.status { StatusIcon(s, size: .sm) } else { KitIcon(.terminal, size: .sm, tone: .tertiary) }
                    } trailing: {
                        if let s = c.status { KitText(L.s(s.labelKey), .caption, tone: .secondary) }
                    }
                    .kitID("ws", "agent-choice-\(c.id)")
                }
            }
        } footer: {
            KitButton(L.s("launch.cancel"), key: .cancel, action: dismiss)
        }
    }
}
