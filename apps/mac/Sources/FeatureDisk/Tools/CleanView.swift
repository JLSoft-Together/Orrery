import SwiftUI
import OrreryBridge
import OrreryUI

struct CleanView: View {
    let model: CleanModel
    let root: String?

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.s("m6.clean.hint"), .caption, tone: .tertiary, lines: 2)
            categories
            if let p = model.progress { Banner(.working, title: p, tone: .status(.working)) {} }
            ToolNoticeView(notice: model.notice)
            OutcomeView(outcome: model.outcome)
            results
        }
        .task { await model.load() }
    }

    private var scanRoot: String? { root.flatMap { CleanModel.scanRoot($0, home: NSHomeDirectory()) } }

    @ViewBuilder private var categories: some View {
        switch model.categories {
        case .ready(let cats):
            ForEach(cats) { c in
                ToolRow(
                    CleanModel.title(c.id), subtitle: CleanModel.hint(c.id), checked: model.chosen.contains(c.id), enabled: !model.scanning,
                    toggle: { model.toggleCategory(c.id) }
                )
            }
            if let scanRoot {
                KitText(L.f("m6.clean.root", scanRoot), .caption, tone: .tertiary, truncation: .middle).help(scanRoot)
            } else {
                KitText(L.s("m6.clean.noRoot"), .caption, tone: .tertiary, lines: 2)
            }
            HStack(spacing: Space.md) {
                KitButton(L.f("m6.clean.scan", model.chosen.count), icon: .search, variant: .primary, disabled: model.busy || model.chosen.isEmpty) {
                    Task { await model.scan(root: scanRoot) }
                }
                if model.scanning { KitButton(L.s("m6.cancel"), icon: .stop) { Task { await model.cancel() } } }
            }
        case .failed(let e):
            ToolFailure(error: e) { Task { await model.load() } }
        default:
            ShimmerRows(count: 4)
        }
    }

    @ViewBuilder private var results: some View {
        if model.scanning {
            ShimmerRows(count: 3)
        } else if model.scanned && model.items.isEmpty {
            EmptyState(.done, title: L.s("m6.clean.empty"), message: L.s("m6.clean.emptyBody"))
        } else if !model.items.isEmpty {
            DeleteBar(count: model.selection.count, bytes: model.selection.bytes, disabled: model.busy) { permanent in
                Task { await model.delete(permanent: permanent) }
            }
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(model.items) { item in row(item) }
            }
        }
    }

    private func row(_ i: CleanItem) -> some View {
        var sub = [CleanModel.title(i.category)]
        if let d = i.detail { sub.append(d) }
        let status: (SessionStatus, String)? =
            if let l = i.locked { (.waiting, DiskReason.text("locked:\(l)")) }
            else if i.hold { (.waiting, L.s("m6.clean.hold")) }
            else if i.warn || i.unknown { (.waiting, L.s("m6.clean.warn")) }
            else { nil }
        let special = i.action == "bin" || i.action == "command"
        return ToolRow(
            i.path, subtitle: sub.joined(separator: ", "), meta: DiskFormat.size(i.size), checked: special ? nil : model.selection.contains(i.path),
            enabled: i.selectable && !model.busy, status: status, toggle: { model.toggle(i) }
        ) {
            if special {
                KitButton(L.s(i.action == "bin" ? "m6.clean.emptyBin" : "m6.clean.runCommand"), disabled: model.busy || i.locked != nil || i.size <= 0) {
                    Task { await model.special(i) }
                }
            }
        }
    }
}
