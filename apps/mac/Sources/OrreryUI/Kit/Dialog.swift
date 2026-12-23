import SwiftUI

public struct DialogCard<Content: View, Footer: View>: View {
    @Environment(ThemeStore.self) private var theme
    let icon: Icon
    let title: String
    let dismiss: () -> Void
    let feedback: FeedbackPhase
    let step: String?
    let size: KitDialogSize
    let id: String
    let content: Content
    let footer: Footer
    @State private var ring = DialogRing()

    public init(_ icon: Icon, title: String, dismiss: @escaping () -> Void, feedback: FeedbackPhase = .none, step: String? = nil, size: KitDialogSize = .xl, id: String = "dialog", @ViewBuilder content: () -> Content, @ViewBuilder footer: () -> Footer) {
        self.id = id
        self.feedback = feedback
        self.step = step
        self.size = size
        self.icon = icon
        self.title = title
        self.dismiss = dismiss
        self.content = content()
        self.footer = footer()
    }

    public var body: some View {
        ZStack {
            theme.palette.scrim.onTapGesture(perform: guardedDismiss).kitID("dialog.scrim", id)
            VStack(alignment: .leading, spacing: Dim.Dialog.gap) {
                HStack(spacing: Space.md) {
                    KitIcon(icon, size: .lg, tone: .secondary)
                    KitText(title, .title).frame(maxWidth: .infinity, alignment: .leading).accessibilityAddTraits(.isHeader)
                    KeyHint("esc")
                }
                VStack(alignment: .leading, spacing: Space.xxl) { content }
                    .padding(.vertical, Space.xs)
                HStack(spacing: Space.md) {
                    if feedback.hasIndicator { FeedbackStatus(phase: feedback, step: step) }
                    footer
                }
            }
            .padding(Dim.Dialog.pad)
            .frame(width: size.width)
            .environment(\.dialogRing, ring)
            .background { DialogKeyAnchor(ring: ring, dismiss: guardedDismiss) }
            .elevation(.floating, surface: .raised, radius: Dim.Dialog.radius)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(title)
            .accessibilityHint(L.s("kit.dialog.hint"))
            .accessibilityAddTraits(.isModal)
            .kitID("dialog", id)
        }
        .onExitCommand(perform: guardedDismiss)
    }

    private func guardedDismiss() {
        if !feedback.disablesInput { dismiss() }
    }
}

public struct FieldGroup<Content: View>: View {
    let label: String
    let content: Content

    public init(_ label: String, @ViewBuilder content: () -> Content) {
        self.label = label
        self.content = content()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            KitText(label.uppercased(), .label, tone: .tertiary).tracking(0.3).accessibilityAddTraits(.isHeader)
            content
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

public struct OptionCard<Leading: View, Trailing: View>: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let title: String
    let subtitle: String?
    let selected: Bool
    let disabled: Bool
    let compact: Bool
    let action: () -> Void
    let leading: Leading
    let trailing: Trailing

    public init(
        _ title: String, subtitle: String? = nil, selected: Bool, disabled: Bool = false, compact: Bool = false,
        action: @escaping () -> Void, @ViewBuilder leading: () -> Leading, @ViewBuilder trailing: () -> Trailing
    ) {
        self.title = title
        self.subtitle = subtitle
        self.selected = selected
        self.disabled = disabled
        self.compact = compact
        self.action = action
        self.leading = leading()
        self.trailing = trailing()
    }

    public var body: some View {
        let p = theme.palette
        let shape = compact ? KitShape.control : KitShape.card
        Button(action: action) {
            HStack(spacing: Space.lg) {
                if !compact { Radio(on: selected) }
                leading
                VStack(alignment: .leading, spacing: 0) {
                    KitText(title, .bodyStrong)
                    if let subtitle { KitText(subtitle, .small, tone: .tertiary) }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                trailing
            }
            .padding(.horizontal, Space.xl)
            .padding(.vertical, Space.sm)
            .frame(minHeight: compact ? Size.optionCompact : Size.option)
            .background((hovering && !disabled && !selected ? p.hover.over(p.surface) : p.surface).color, in: shape)
            .overlay(shape.strokeBorder((selected ? p.ink : p.line2).color, lineWidth: selected ? 2 : 1))
            .contentShape(shape)
            .opacity(disabled ? 0.55 : 1)
        }
        .buttonStyle(.plain)
        .dialogStop(!disabled, outline: shape, press: action)
        .disabled(disabled)
        .onHover { hovering = $0 }
        .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
    }
}

struct Radio: View {
    @Environment(ThemeStore.self) private var theme
    let on: Bool

    var body: some View {
        let p = theme.palette
        Circle()
            .strokeBorder((on ? p.ink : p.line2).color, lineWidth: on ? 4 : 1.5)
            .frame(width: Dim.Toggle.radio, height: Dim.Toggle.radio)
            .accessibilityHidden(true)
    }
}

public struct MenuField: View {
    @Environment(ThemeStore.self) private var theme
    @State private var open = false
    @State private var hovering = false
    let icon: Icon
    let value: String
    let hint: String?
    let entries: [MenuEntry]

    public init(_ icon: Icon, value: String, hint: String? = nil, entries: [MenuEntry]) {
        self.icon = icon
        self.value = value
        self.hint = hint
        self.entries = entries
    }

    public var body: some View {
        let p = theme.palette
        Button { open.toggle() } label: {
            HStack(spacing: Space.md) {
                KitIcon(icon, size: .md, tone: .secondary)
                KitText(value, .body).frame(maxWidth: .infinity, alignment: .leading)
                if let hint { KitText(hint, .monoSmall, tone: .tertiary, truncation: .middle) }
                KitIcon(.chevronDown, size: .xs, tone: .tertiary)
            }
            .padding(.horizontal, Space.xl)
            .frame(height: Size.optionCompact)
            .shapeChrome(KitShape.card, fill: hovering ? p.hover.over(p.surface) : p.surface, stroke: p.line2)
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .dialogStop(!entries.isEmpty, outline: KitShape.card, opensMenu: true) { open.toggle() }
        .onHover { hovering = $0 }
        .disabled(entries.isEmpty)
        .kitMenuPopover(isPresented: $open, entries: entries)
    }
}
