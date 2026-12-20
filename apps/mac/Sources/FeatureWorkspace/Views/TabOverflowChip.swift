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
}

struct TabOverflowChip: View {
    @Environment(ThemeStore.self) private var theme
    @State private var open = false
    let hidden: [PaneTab]
    let tone: Tone
    let activate: (String) -> Void

    var body: some View {
        let p = theme.palette
        Button { open.toggle() } label: {
            KitText("+\(hidden.count)", .small, tone: tone)
                .padding(.horizontal, Space.md)
                .frame(height: Dim.Tabs.height)
                .frame(minWidth: Dim.Tabs.overflowChip)
                .shapeChrome(Capsule(), fill: p.raised, stroke: p.line2)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(L.f("ws.tab.overflow", hidden.count))
        .kitID("tab", "overflow")
        .kitMenuPopover(isPresented: $open, entries: entries())
    }

    private func entries() -> [MenuEntry] {
        hidden.map { tab in
            MenuEntry(id: "tab-hidden-\(tab.id)", title: tab.title, icon: tab.icon) { activate(tab.id) }
        }
    }
}
