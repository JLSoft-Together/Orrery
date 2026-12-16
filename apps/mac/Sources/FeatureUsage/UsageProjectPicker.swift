import SwiftUI
import OrreryBridge
import OrreryUI

struct PickerItem: Identifiable, Equatable {
    let id: String
    let name: String
}

struct UsageProjectPicker: View {
    @Bindable var model: UsageModel
    let projects: [String]
    let dismiss: () -> Void
    @State private var search = ""

    var body: some View {
        let q = search.trimmingCharacters(in: .whitespaces).lowercased()
        let items = projects.map { PickerItem(id: $0, name: UsageProjectSort.name($0)) }.filter { q.isEmpty || $0.name.lowercased().contains(q) || $0.id.lowercased().contains(q) }
        DialogCard(.folder, title: L.s("usage.pickProject"), dismiss: dismiss, id: "project-picker") {
            KitTextField(L.s("usage.projectSearch"), text: $search, icon: .search, autoFocus: true, id: "usage-picker-search")
            if items.isEmpty {
                KitText(L.s("usage.noMatch"), .small, tone: .tertiary)
            } else {
                KitBigList(items, name: "usage-picker", spacing: 0, maxHeight: 320) { item in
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
                    .accessibilityElement(children: .combine)
                    .accessibilityAddTraits(on ? .isSelected : [])
                    .kitID("row", "usage-picker-\(item.name)")
                }
                .frame(height: min(CGFloat(items.count) * Size.row, 320))
            }
        } footer: {
            Spacer(minLength: 0)
            KitButton(L.s("usage.clearProject"), variant: .ghost, disabled: model.project == nil, id: "usage-picker-clear") { model.project = nil }
            KitButton(L.s("usage.done"), variant: .primary, key: .confirm, id: "usage-picker-done", action: dismiss)
        }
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
