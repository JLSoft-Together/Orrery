import SwiftUI
import OrreryBridge
import OrreryUI

public struct TerminalMarksButton: View {
    let registry: TerminalRegistry
    let tabId: String
    let revision: Int
    @State private var open = false

    public init(registry: TerminalRegistry, tabId: String, revision: Int) {
        self.registry = registry
        self.tabId = tabId
        self.revision = revision
    }

    public var body: some View {
        VStack(alignment: .trailing, spacing: Space.xs) {
            IconButton(open ? .bookmarkOn : .bookmark, label: L.s("term.marks.open")) { open.toggle() }
            if open {
                MarksPanelView(panel: MarksPresentation.make(registry.marks(tabId) ?? ShellMarks()), toggle: toggle, close: { open = false })
            }
        }
    }

    private func toggle(_ line: Int) {
        registry.toggleBookmark(tabId, line: line)
    }
}

struct MarksPanelView: View {
    let panel: MarksPanel
    let toggle: (Int) -> Void
    let close: () -> Void

    var body: some View {
        PopoverCard(width: Size.peek + Space.x4 * 4) {
            VStack(alignment: .leading, spacing: Space.md) {
                HStack {
                    KitText(L.s("term.marks.title"), .bodyStrong)
                    Spacer(minLength: Space.sm)
                    if panel.running { Chip(L.s("term.marks.running"), icon: .working, tone: .status(.working)) }
                    IconButton(.close, label: L.s("action.close"), size: .sm, action: close)
                }
                ScrollView(.vertical) {
                    VStack(alignment: .leading, spacing: Space.md) {
                        bookmarks
                        commands
                        history
                    }
                }
                .frame(maxHeight: Size.peek + Space.x4 * 6)
            }
            .padding(Space.lg)
        }
    }

    @ViewBuilder private var bookmarks: some View {
        SectionLabel(L.s("term.marks.bookmarks"))
        if panel.bookmarks.isEmpty {
            KitText(L.s("term.marks.noBookmarks"), .small, tone: .tertiary)
        } else {
            ForEach(panel.bookmarks) { b in
                HStack(spacing: Space.sm) {
                    KitIcon(.bookmarkOn, size: .sm, tone: .accent)
                    KitText(L.f("term.marks.line", b.line), .small, tone: .secondary).monospacedDigit()
                    KitText(b.detail, .small, tone: .tertiary, truncation: .tail)
                    Spacer(minLength: Space.sm)
                    IconButton(.close, label: L.s("term.marks.remove"), size: .sm) { toggle(b.line) }
                }
            }
        }
    }

    @ViewBuilder private var commands: some View {
        SectionLabel(L.s("term.marks.commands"))
        if panel.commands.isEmpty {
            KitText(L.s("term.marks.noCommands"), .small, tone: .tertiary)
        } else {
            ForEach(panel.commands) { c in
                HStack(spacing: Space.sm) {
                    KitIcon(Icon.status(c.status), size: .sm, tone: .status(c.status))
                    KitText(c.command, .monoSmall, truncation: .tail)
                    Spacer(minLength: Space.sm)
                    KitText(c.exitCode == 0 ? L.s("term.marks.ok") : L.f("term.marks.exit", c.exitCode), .caption, tone: .status(c.status))
                    if let e = c.elapsed { KitText(e, .caption, tone: .tertiary) }
                    IconButton(c.bookmarked ? .bookmarkOn : .bookmark, label: c.bookmarked ? L.s("term.marks.remove") : L.s("term.marks.add"), size: .sm) { toggle(c.line) }
                }
                .accessibilityElement(children: .combine)
            }
        }
    }

    @ViewBuilder private var history: some View {
        SectionLabel(L.s("term.marks.history"))
        if panel.history.isEmpty {
            KitText(L.s("term.marks.noHistory"), .small, tone: .tertiary)
        } else {
            ForEach(panel.history) { h in
                HStack(spacing: Space.sm) {
                    KitIcon(Icon.status(h.status), size: .sm, tone: .status(h.status))
                    KitText(h.command, .monoSmall, tone: .secondary, truncation: .tail)
                    Spacer(minLength: Space.sm)
                    if let e = h.elapsed { KitText(e, .caption, tone: .tertiary) }
                }
                .accessibilityElement(children: .combine)
            }
        }
    }
}
