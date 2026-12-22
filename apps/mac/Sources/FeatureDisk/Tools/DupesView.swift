import SwiftUI
import OrreryBridge
import OrreryUI

struct DupesView: View {
    let model: DupesModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.s("m6.dupes.hint"), .caption, tone: .tertiary, lines: 2)
            HStack(spacing: Space.md) {
                if model.running {
                    KitButton(L.s("m6.cancel"), icon: .stop) { Task { await model.cancel() } }
                } else {
                    KitButton(L.s("m6.dupes.start"), icon: .search, variant: .primary, disabled: model.deleting) { Task { await model.start() } }
                }
                if let w = model.wasted { KitText(L.f("m6.dupes.wasted", DiskFormat.size(w), model.groups.count), .small, tone: .secondary) }
            }
            if model.running {
                if let p = model.progress {
                    Banner(.working, title: L.f("m6.dupes.progress", p.stage, p.groups), tone: .status(.working)) {
                        if let f = p.fraction { ProgressBar(fraction: f) }
                    } actions: {}
                }
                ShimmerRows(count: 3)
            }
            ToolNoticeView(notice: model.notice)
            OutcomeView(outcome: model.outcome)
            if model.finished && model.groups.isEmpty {
                EmptyState(.copy, title: L.s("m6.dupes.empty"), message: L.s("m6.dupes.emptyBody"))
            } else if !model.groups.isEmpty {
                DeleteBar(count: model.selection.count, bytes: model.selection.bytes, permanent: false, disabled: model.deleting) { _ in
                    Task { await model.delete() }
                }
                if model.groups.count > DupesModel.groupLimit {
                    KitText(L.f("m6.more", model.groups.count - DupesModel.groupLimit), .caption, tone: .tertiary)
                }
                LazyVStack(alignment: .leading, spacing: Space.md) {
                    ForEach(model.shown) { g in group(g) }
                }
            }
        }
    }

    private func group(_ g: DupeGroup) -> some View {
        Card(spacing: 0) {
            KitText(L.f("m6.dupes.group", g.files.count, DiskFormat.size(g.size)), .smallStrong)
            ForEach(Array(g.files.enumerated()), id: \.element.path) { i, f in
                ToolRow(
                    f.path, checked: model.selection.contains(f.path), enabled: i > 0 && !model.deleting,
                    status: i == 0 ? (.done, L.s("m6.dupes.keep")) : nil, toggle: { model.toggle(f.path) }
                )
            }
        }
    }
}
