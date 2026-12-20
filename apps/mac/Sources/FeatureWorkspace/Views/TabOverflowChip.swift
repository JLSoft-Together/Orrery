import SwiftUI
import OrreryBridge
import OrreryUI

enum TabOverflowTone {
    static func tone(_ statuses: [SessionStatus?]) -> Tone {
        let present = statuses.compactMap { $0 }
        if present.contains(.error) { return .status(.error) }
        if present.contains(.waiting) { return .status(.waiting) }
        return .secondary
    }

    static func status(_ tone: Tone) -> SessionStatus? {
        if case .status(let s) = tone, s == .error || s == .waiting { return s }
        return nil
    }
}

struct TabOverflowChip: View {
    @Environment(ThemeStore.self) private var theme
    @State private var open = false
    let hidden: [PaneTab]
    let tone: Tone
    let activate: (String) -> Void
    let close: (String) -> Void

    var body: some View {
        let p = theme.palette
        Button { open.toggle() } label: {
            HStack(spacing: Space.xs) {
                if let status = TabOverflowTone.status(tone) { StatusIcon(status, size: .sm) }
                KitText("+\(hidden.count)", .small, tone: tone)
            }
            .padding(.horizontal, Space.md)
            .frame(height: Dim.Tabs.height)
            .frame(minWidth: Dim.Tabs.overflowChip)
            .shapeChrome(Capsule(), fill: p.raised, stroke: p.line2)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(A11yText.joined(A11yText.tone(tone), L.f("ws.tab.overflow", hidden.count)))
        .kitID("tab", "overflow")
        .kitMenuPopover(isPresented: $open, entries: entries())
    }

    private func entries() -> [MenuEntry] {
        hidden.enumerated().flatMap { index, tab in
            [
                MenuEntry(id: "tab-hidden-\(tab.id)", title: tab.title, icon: tab.icon, separatorBefore: index > 0) { activate(tab.id) },
                MenuEntry(id: "tab-hidden-close-\(tab.id)", title: L.f("ws.tab.overflow.close", tab.title), icon: .close, destructive: true) { close(tab.id) }
            ]
        }
    }
}
