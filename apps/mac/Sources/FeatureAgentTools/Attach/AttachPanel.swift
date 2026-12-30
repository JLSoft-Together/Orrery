import SwiftUI
import OrreryUI

struct AttachPanel: View {
    @Environment(ThemeStore.self) private var theme
    @State private var dropping = false
    let model: AttachModel
    let dismiss: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            ToolScroll {
                ToolHint(L.s("agent.attach.hint"))
                if let n = model.note { InlineNote(n, tone: .secondary, icon: .info) }
                if model.items.isEmpty {
                    EmptyState(.importFile, title: L.s("agent.attach.emptyTitle"), message: L.s("agent.attach.emptyBody"))
                }
                ForEach(model.items, id: \.self) { row($0) }
            }
            footer
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .contentShape(Rectangle())
        .dropDestination(for: URL.self) { urls, _ in model.drop(urls) } isTargeted: { dropping = $0 }
        .overlay {
            if dropping {
                KitShape.card.strokeBorder(theme.palette.accent.color, lineWidth: Size.focusRing).allowsHitTesting(false)
            }
        }
        .background { pasteKey }
    }

    private var pasteKey: some View {
        Button("") { model.paste() }
            .keyboardShortcut("v", modifiers: .command)
            .buttonStyle(.plain)
            .frame(width: 0, height: 0)
            .opacity(0)
            .accessibilityHidden(true)
    }

    private func row(_ path: String) -> some View {
        let on = model.picked.contains(path)
        let name = (path as NSString).lastPathComponent
        return HStack(spacing: Space.sm) {
            Button { model.toggle(path) } label: {
                KitIcon(on ? .checkOn : .checkOff, size: .lg, tone: on ? .accent : .tertiary)
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .kitFocusable(outline: KitShape.tag) { model.toggle(path) }
            .accessibilityLabel(name)
            .accessibilityAddTraits(on ? .isSelected : [])
            AttachThumbView(path: path)
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(name, .small)
                KitText(path, .caption, tone: .tertiary, truncation: .middle)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if model.sent.contains(path) { Tag(L.s("agent.attach.sent"), tone: .status(.done)) }
            IconButton(.trash, label: L.s("agent.attach.remove"), size: .sm) { model.remove(path) }
        }
        .padding(.vertical, Space.xxs)
        .accessibilityElement(children: .contain)
    }

    private var footer: some View {
        HStack(spacing: Space.md) {
            KitButton(L.s("agent.attach.add"), icon: .plus, disabled: model.picking) { Task { await model.pick() } }
            KitMenuButton(L.s("agent.attach.more"), icon: .more, entries: [
                MenuEntry(id: "attach-paste", title: L.s("agent.attach.paste"), icon: .copy) { model.paste() },
                MenuEntry(id: "attach-clear", title: L.s("agent.attach.clearSent"), icon: .trash, disabled: model.sent.isEmpty) { model.clearSent() },
            ])
            Spacer(minLength: 0)
            KitButton(L.f("agent.attach.insert", model.chosen.count), icon: .send, variant: .primary, disabled: model.chosen.isEmpty || !model.canInsert()) {
                model.send()
                dismiss()
            }
        }
        .padding(.horizontal, Space.x3)
        .padding(.vertical, Space.md)
    }
}
