import SwiftUI
import OrreryBridge
import OrreryUI

struct AppsView: View {
    let model: AppsModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            ToolNoticeView(notice: model.notice)
            if case .idle = model.leftovers { apps } else { leftovers }
        }
        .task { await model.load() }
    }

    @ViewBuilder private var apps: some View {
        HStack(spacing: Space.md) {
            KitText(L.s("m6.apps.hint"), .caption, tone: .tertiary, lines: 2)
            Spacer(minLength: 0)
            KitButton(L.s("disk.reload"), icon: .refresh, variant: .ghost, disabled: model.list.isLoading || model.busy) { Task { await model.reload() } }
        }
        switch model.list {
        case .ready(let list) where !list.ok:
            ToolNoticeView(notice: .error(L.s("m6.apps.unreadable")))
        case .ready(let list) where list.apps.isEmpty && list.removed.isEmpty:
            EmptyState(.grid, title: L.s("m6.apps.empty"), message: L.s("m6.apps.emptyBody"))
        case .ready(let list):
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(list.apps) { a in row(a, removed: false) }
                if !list.removed.isEmpty {
                    KitText(L.s("m6.apps.removed"), .smallStrong)
                    ForEach(list.removed) { a in row(a, removed: true) }
                }
            }
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.reload() } }
        default:
            ShimmerRows(count: 6)
        }
    }

    private func row(_ a: InstalledApp, removed: Bool) -> some View {
        ToolRow(
            a.name, subtitle: [a.version, a.id].compactMap { $0 }.joined(separator: ", "), meta: a.size.map(DiskFormat.size), help: a.id,
            status: a.blocked.map { (.waiting, DiskReason.text($0)) }
        ) {
            KitButton(L.s("m6.apps.leftovers"), variant: .ghost, disabled: a.blocked != nil || model.deleting) { Task { await model.openLeftovers(a) } }
            if !removed {
                KitButton(L.s(model.working == a.id ? "m6.apps.removing" : "m6.apps.uninstall"), disabled: a.blocked != nil || model.busy) {
                    Task { await model.uninstall(a) }
                }
            }
        }
    }

    @ViewBuilder private var leftovers: some View {
        KitButton(L.s("m6.back"), variant: .ghost, disabled: model.deleting) { model.closeLeftovers() }
        switch model.leftovers {
        case .ready(let left):
            KitText(L.f("m6.apps.leftOf", left.name), .bodyStrong)
            KitText(L.s("m6.apps.leftHint"), .caption, tone: .tertiary, lines: 2)
            OutcomeView(outcome: model.outcome)
            if left.items.isEmpty {
                EmptyState(.done, title: L.s("m6.apps.noLeft"), message: L.s("m6.apps.noLeftBody"))
            } else {
                DeleteBar(count: model.selection.count, bytes: model.selection.bytes, disabled: model.busy) { permanent in
                    Task { await model.delete(permanent: permanent) }
                }
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(left.items) { i in
                        ToolRow(
                            i.path, meta: DiskFormat.size(i.size), checked: model.selection.contains(i.path), enabled: !model.deleting,
                            status: i.exact ? nil : (.waiting, L.s("m6.apps.loose")), toggle: { model.toggle(i) }
                        )
                    }
                }
            }
        case .failed(let e):
            ToolFailure(error: e)
        default:
            ShimmerRows(count: 4)
        }
    }
}
