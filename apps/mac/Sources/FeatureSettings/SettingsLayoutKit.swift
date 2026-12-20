import SwiftUI
import OrreryBridge
import OrreryUI

private typealias D = Dim.SettingsPage

struct SetCard: ViewModifier {
    @Environment(ThemeStore.self) private var theme

    func body(content: Content) -> some View {
        let p = theme.palette
        content
            .padding(.horizontal, D.cardPadX)
            .frame(maxWidth: .infinity, alignment: .leading)
            .shapeChrome(RoundedRectangle(cornerRadius: D.cardRadius, style: .continuous), fill: p.surface, stroke: p.line)
    }
}

struct SetGroup<Content: View>: View {
    let title: String
    let content: Content

    init(_ title: String, @ViewBuilder content: () -> Content) {
        self.title = title
        self.content = content()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: D.titleGap) {
            KitText(title, .title)
                .accessibilityAddTraits(.isHeader)
            VStack(alignment: .leading, spacing: 0) { content }
                .modifier(SetCard())
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct SetAdvanced<Content: View>: View {
    @Bindable var model: SettingsModel
    let page: SettingsPage
    let content: Content

    init(model: SettingsModel, page: SettingsPage, @ViewBuilder content: () -> Content) {
        self.model = model
        self.page = page
        self.content = content()
    }

    var body: some View {
        let open = model.isAdvancedOpen(page)
        let count = SettingsGate.hits(SettingsRegistry.index, model.env).filter { $0.page == page && $0.advanced }.count
        VStack(alignment: .leading, spacing: D.titleGap) {
            Button { model.toggleAdvanced(page) } label: {
                HStack(spacing: Space.sm) {
                    KitIcon(open ? .chevronDown : .chevronRight, size: .sm, tone: .secondary)
                    KitText(L.s("set2.advanced"), .title)
                    KitText(L.f("set2.advancedCount", count), .small, tone: .tertiary)
                    Spacer(minLength: 0)
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(L.s("set2.advanced"))
            .accessibilityValue(L.s(open ? "set2.expanded" : "set2.collapsed"))
            .kitID("button", "settings-advanced-\(page.id)")
            if open {
                VStack(alignment: .leading, spacing: 0) { content }
                    .modifier(SetCard())
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct SetPageHeader: View {
    let page: SettingsPage

    var body: some View {
        VStack(alignment: .leading, spacing: D.headerGap) {
            KitText(L.s(page.titleKey), .pageTitle)
                .accessibilityAddTraits(.isHeader)
                .kitID("text", "settings-title")
            KitText(L.s(page.detailKey), .small, tone: .secondary, lines: 2)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct SetLockNote: View {
    let lock: SettingsPageLock
    var open: (() -> Void)?

    var body: some View {
        EmptyState(.info, title: L.s("v117set.lock.title"), message: L.s(lock.reasonKey)) {
            if let open { KitButton(L.s(lock.actionKey), id: "settings-locked-open") { open() } }
        }
        .kitID("empty", "settings-locked")
        .frame(maxWidth: .infinity)
        .padding(.vertical, Space.md)
    }
}
