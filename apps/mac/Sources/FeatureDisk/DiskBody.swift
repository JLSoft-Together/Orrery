import SwiftUI
import OrreryBridge
import OrreryUI

struct DiskBanners: View {
    @Bindable var model: DiskModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            if let p = model.progress {
                Banner(.working, title: L.f("disk.scanning", Int(p.files), DiskFormat.size(p.bytes)), tone: .status(.working)) {
                    KitText(DiskFormat.duration(ms: p.elapsedMs), .caption, tone: .tertiary)
                }
            }
            if !model.selected.isEmpty {
                Banner(.trash, title: L.f("disk.selected", model.selected.count), tone: .status(.waiting)) {
                    KitButton(L.s("disk.clear"), variant: .ghost) { model.clearSelection() }
                    KitButton(L.s("disk.trash"), icon: .trash, disabled: !model.canDelete) { model.requestDelete(permanent: false) }
                    KitButton(L.s("disk.delete"), variant: .danger, disabled: !model.canDelete) { model.requestDelete(permanent: true) }
                }
            }
            if let d = model.deleted {
                InlineNote(
                    L.f(d.permanent ? "disk.deletedPerm" : "disk.deletedTrash", d.done.count, DiskFormat.size(d.freed), d.failed.count),
                    tone: d.failed.isEmpty ? .secondary : .status(.waiting), icon: d.failed.isEmpty ? .done : .waiting,
                    close: { model.dismissDeleted() }
                )
            }
            if let n = model.notice { InlineNote(n, tone: .status(.error), icon: .error) }
        }
    }
}

struct DiskBody: View {
    static let tableMaxHeight: CGFloat = 640
    let model: DiskModel

    var body: some View {
        if model.searching {
            searchResults
        } else {
            switch model.children {
            case .ready(let c) where c.items.isEmpty:
                EmptyState(.folder, title: L.s("disk.emptyTitle"), message: L.s("disk.emptyBody"))
            case .ready(let c):
                if model.mode == .map {
                    TreemapCanvas(
                        cells: { DiskPresentation.cells(c.items, selected: model.selected, size: $0) },
                        onTap: { model.toggle($0) },
                        onOpen: { p in
                            if c.items.first(where: { $0.path == p })?.dir == true { Task { await model.open(p) } }
                        }
                    )
                } else {
                    let parent = max(c.size, c.items.reduce(0) { $0 + $1.size }, 1)
                    rows(c.items, parent: parent)
                }
            case .failed(let e):
                InlineNote(L.s(e.key) + " " + e.detail, tone: .status(.error), icon: .error)
            default:
                ShimmerRows(count: 6)
            }
        }
    }

    @ViewBuilder private var searchResults: some View {
        switch model.results {
        case .ready(let r):
            KitText(L.f("disk.results", Int(r.total)), .caption, tone: .tertiary)
            rows(r.items, parent: max(r.items.first?.size ?? 1, 1))
        case .failed(let e):
            InlineNote(L.s(e.key) + " " + e.detail, tone: .status(.error), icon: .error)
        default:
            ShimmerRows(count: 4)
        }
    }

    private func rows(_ items: [DiskEntry], parent: Double) -> some View {
        KitBigList(items, name: "disk", spacing: 0, scrolls: false, maxHeight: Self.tableMaxHeight) { e in
            DiskRow(model: model, entry: e, parent: parent)
        }
    }
}

struct DiskRow: View {
    let model: DiskModel
    let entry: DiskEntry
    let parent: Double

    var body: some View {
        let on = model.selected.contains(entry.path)
        HStack(spacing: Space.sm) {
            Button { model.toggle(entry.path) } label: {
                KitIcon(on ? .checkOn : .checkOff, size: .lg, tone: on ? .accent : .tertiary)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(entry.name)
            .accessibilityAddTraits(on ? .isSelected : [])
            KitIcon(entry.dir ? .folder : .file, tone: .secondary)
            KitText(entry.name, .small).frame(maxWidth: .infinity, alignment: .leading).help(entry.path)
            SizeBar(fraction: DiskFormat.percent(entry.size, of: parent) / 100, tone: DiskPresentation.tone(entry.group))
            KitText(DiskFormat.size(entry.size), .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .trailing)
            IconButton(.folder, label: L.s("disk.reveal"), size: .sm) { Task { await model.reveal(entry.path) } }
        }
        .frame(height: Size.row)
        .padding(.horizontal, Space.md)
        .kitSurface(on ? .selected : .clear)
        .contentShape(Rectangle())
        .onTapGesture(count: 2) { if entry.dir { Task { await model.open(entry.path) } } }
        .accessibilityElement(children: .contain)
    }
}
