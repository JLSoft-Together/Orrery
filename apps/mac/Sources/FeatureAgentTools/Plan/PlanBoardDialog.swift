import SwiftUI
import OrreryBridge
import OrreryUI

public struct PlanBoardDialog: View {
    @Bindable var model: PlanBoardModel
    let dismiss: () -> Void

    public init(model: PlanBoardModel, dismiss: @escaping () -> Void) {
        self.model = model
        self.dismiss = dismiss
    }

    public var body: some View {
        SizedDialog(.plan, title: L.s("tools.plan.title"), size: Size.planDialog, dismiss: dismiss) {
            VStack(alignment: .leading, spacing: Space.md) {
                if let e = model.error {
                    InlineNote(L.s(e.key), tone: .status(.error), icon: .toolFailed) { model.clearError() }
                        .padding(.horizontal, Space.x3)
                        .padding(.top, Space.md)
                }
                bodyContent
            }
        } footer: {
            let t = model.totals
            if model.phase == .ready, t.total > 0 { Chip(L.f("tools.plan.total", t.done, t.total), icon: .checkOn, tone: .accent) }
            Spacer(minLength: 0)
            KitButton(L.s("tools.action.reload"), icon: .refresh, disabled: model.phase == .loading) { Task { await model.reload() } }
            KitButton(L.s("action.close"), key: .cancel, action: dismiss)
        }
        .task { await model.reload() }
    }

    @ViewBuilder private var bodyContent: some View {
        if model.phase == .loading && model.files.isEmpty {
            ShimmerRows(count: 6).padding(Space.x3)
        } else if model.files.isEmpty {
            EmptyState(.plan, title: L.s("tools.plan.empty.title"), message: L.s("tools.plan.empty.message"))
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            ScrollView(.vertical) {
                LazyVStack(alignment: .leading, spacing: Space.xs) {
                    ForEach(model.files) { file in
                        fileHeader(file)
                        if !model.isFolded(file) {
                            if file.items.isEmpty {
                                KitText(L.s("tools.plan.noItems"), .small, tone: .tertiary)
                                    .padding(.leading, Size.foldSlot + Space.md)
                            }
                            ForEach(file.items) { item in
                                CheckRow(item.text, checked: item.state == .done, partial: item.state == .partial, depth: item.depth + 1, busy: model.busy.contains(model.busyKey(file, item))) {
                                    Task { await model.toggle(file, item) }
                                }
                            }
                        }
                    }
                }
                .padding(.horizontal, Space.md)
                .padding(.vertical, Space.md)
            }
        }
    }

    private func fileHeader(_ file: PlanFile) -> some View {
        ListRow(file.name, fold: !model.isFolded(file), strong: true, onTap: { model.toggleFold(file) }, onFold: { model.toggleFold(file) }) {
            KitIcon(.file, size: .md, tone: .secondary)
        } trailing: {
            Chip("\(file.done)/\(file.total)", tone: file.total > 0 && file.done == file.total ? .accent : .secondary, mono: true)
        }
    }
}
