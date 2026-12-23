import SwiftUI
import OrreryBridge
import OrreryUI

struct PickerItem: Identifiable, Equatable {
    let id: String
    let name: String
}

public enum UsagePickerSize {
    public static let compact = CGSize(width: KitDialogSize.lg.width, height: Size.row * 15)
    public static let expandedShare: CGFloat = 0.9

    public static func size(expanded: Bool, in bounds: CGSize) -> CGSize {
        let base = compact
        guard expanded else {
            return CGSize(width: min(base.width, bounds.width), height: min(base.height, bounds.height))
        }
        return CGSize(width: max(base.width, bounds.width * expandedShare), height: max(base.height, bounds.height * expandedShare))
    }
}

struct UsageProjectPicker: View {
    @Bindable var model: UsageModel
    let projects: [String]
    let dismiss: () -> Void
    @State private var search = ""
    @State private var expanded = false

    var body: some View {
        let q = search.trimmingCharacters(in: .whitespaces).lowercased()
        let items = projects.map { PickerItem(id: $0, name: UsageProjectSort.name($0)) }.filter { q.isEmpty || $0.name.lowercased().contains(q) || $0.id.lowercased().contains(q) }
        GeometryReader { geo in
            SizedDialog(.folder, title: L.s("usage.pickProject"), size: UsagePickerSize.size(expanded: expanded, in: geo.size), dismiss: dismiss) {
                VStack(alignment: .leading, spacing: Space.lg) {
                    KitTextField(L.s("usage.projectSearch"), text: $search, icon: .search, autoFocus: true, id: "usage-picker-search")
                    if items.isEmpty {
                        KitText(L.s("usage.noMatch"), .small, tone: .tertiary)
                    } else {
                        list(items)
                    }
                    Spacer(minLength: 0)
                }
                .padding(Space.x3)
            } footer: {
                KitButton(L.s(expanded ? "usage.picker.shrink" : "usage.picker.expand"), icon: .expand, variant: .ghost, id: "usage-picker-zoom") { expanded.toggle() }
                Spacer(minLength: 0)
                KitButton(L.s("usage.clearProject"), variant: .ghost, disabled: model.project == nil, id: "usage-picker-clear") { model.project = nil }
                KitButton(L.s("usage.done"), variant: .primary, key: .confirm, id: "usage-picker-done", action: dismiss)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .kitID("dialog", "project-picker")
        }
    }

    private func list(_ items: [PickerItem]) -> some View {
        KitBigList(items, name: "usage-picker", spacing: 0, maxHeight: expanded ? nil : UsagePickerSize.compact.height) { item in
            let on = model.project == item.id
            Button {
                model.project = on ? nil : item.id
            } label: {
                HStack(spacing: Space.sm) {
                    KitIcon(on ? .checkOn : .checkOff, size: .sm, tone: on ? .accent : .tertiary)
                    KitText(item.name, .small)
                    KitText(item.id, .caption, tone: .tertiary, lines: 1, truncation: .middle).frame(maxWidth: .infinity, alignment: .leading)
                }
                .frame(height: Size.row)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .kitFocusable(outline: KitShape.control) { model.project = on ? nil : item.id }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(on ? .isSelected : [])
            .kitID("row", "usage-picker-\(item.name)")
        }
        .frame(maxHeight: expanded ? .infinity : min(CGFloat(items.count) * Size.row, UsagePickerSize.compact.height))
    }
}

struct UsageInfo: View {
    @State private var shown = false

    var body: some View {
        IconButton(.help, label: L.s("usage.info.title"), id: "usage-info") { shown.toggle() }
            .popover(isPresented: $shown, arrowEdge: .bottom) {
                PopoverCard(width: 320, id: "usage-info") {
                    VStack(alignment: .leading, spacing: Space.sm) {
                        KitText(L.s("usage.info.title"), .bodyStrong)
                        ForEach(["tokens", "cost", "unpriced", "cache"], id: \.self) { k in
                            KitText(L.s("usage.info.\(k)"), .small, tone: .secondary, lines: 4)
                        }
                    }
                    .padding(Space.xl)
                }
            }
    }
}
