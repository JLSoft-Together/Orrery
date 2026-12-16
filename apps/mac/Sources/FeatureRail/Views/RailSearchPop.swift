import SwiftUI
import OrreryBridge
import OrreryUI

struct RailSearchPop: View {
    let model: RailModel
    let actions: RailActions
    let dismiss: () -> Void
    @State private var query = ""
    @State private var picked = 0

    private var results: [RailRow] {
        let tree = RailFilter.apply(model.tree, query: query)
        return Array(RailFlatten.rows(tree, collapsed: []).filter(\.isSession).prefix(30))
    }

    var body: some View {
        let list = results
        PopoverCard(width: Size.peek, id: "rail.searchPop") {
            VStack(alignment: .leading, spacing: Space.sm) {
                KitTextField(L.s("rail.filter.placeholder"), text: $query, icon: .search, autoFocus: true, id: "rail.searchPop") { key in
                    switch key {
                    case .down:
                        picked = min(picked + 1, max(list.count - 1, 0))
                        return true
                    case .up:
                        picked = max(picked - 1, 0)
                        return true
                    case .submit:
                        open(list, picked)
                        return true
                    case .cancel:
                        dismiss()
                        return true
                    default:
                        return false
                    }
                }
                .frame(height: Size.row)
                if list.isEmpty {
                    VStack(spacing: Space.sm) {
                        KitText(L.s("rail.filter.none"), .small, tone: .tertiary)
                        KitButton(L.s("rail.filter.palette"), variant: .ghost) { dismiss(); actions.search() }
                    }
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, Space.md)
                } else {
                    ScrollView {
                        LazyVStack(spacing: Space.xxs) {
                            ForEach(Array(list.enumerated()), id: \.element.id) { i, row in
                                ListRow(row.title, selected: i == picked, onTap: { open(list, i) }) {
                                    if case .session(let status, _, _, _, _) = row.kind { StatusIcon(status) }
                                } trailing: {
                                    EmptyView()
                                }
                            }
                        }
                    }
                    .frame(maxHeight: Size.peek)
                }
            }
            .padding(Space.md)
        }
        .onChange(of: query) { picked = 0 }
    }

    private func open(_ list: [RailRow], _ i: Int) {
        guard list.indices.contains(i), let ref = list[i].session else { return }
        dismiss()
        actions.openSession(ref)
    }
}
