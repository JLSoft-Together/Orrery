import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

struct DocPreviewPane: View {
    let kind: PreviewKind
    let source: @MainActor () -> (@Sendable () -> String)?
    let stamp: String
    let delayed: Bool

    @State private var preview: DocPreview?
    @State private var collapsed: Set<Int> = []

    init(kind: PreviewKind, source: @escaping @MainActor () -> (@Sendable () -> String)?, stamp: String, delayed: Bool = false, preset: DocPreview? = nil) {
        self.kind = kind
        self.source = source
        self.stamp = stamp
        self.delayed = delayed
        _preview = State(initialValue: preset)
    }

    var body: some View {
        content
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .task(id: stamp) {
                if delayed { await FilesModel.settle() }
                guard !Task.isCancelled, let text = source() else { return }
                let kind = kind
                let built = await Task.detached(priority: .userInitiated) { DocPreview.build(kind, text()) }.value
                guard !Task.isCancelled else { return }
                preview = built
                collapsed = []
            }
    }

    @ViewBuilder private var content: some View {
        switch preview {
        case nil:
            ShimmerRows().padding(Space.xl)
        case .invalid:
            EmptyState(.error, title: L.s("m8.preview.title"), message: L.s(kind == .yaml ? "m8.preview.invalidYaml" : "m8.preview.invalidJson"))
        case .tooLarge:
            EmptyState(.binary, title: L.s("m8.preview.title"), message: L.s("m8.preview.tooLarge"))
        case .markdown(let blocks, let cut):
            ScrollView {
                VStack(alignment: .leading, spacing: Space.md) {
                    KitMarkdown(blocks: blocks, name: "files")
                    if cut { KitText(L.s("m8.preview.cut"), .caption, tone: .tertiary) }
                }
                .padding(Space.xl)
            }
            .environment(\.openURL, OpenURLAction { DocPreview.allows($0) ? .systemAction : .discarded })
        case .json(let rows, let cut):
            VStack(alignment: .leading, spacing: 0) {
                if cut { KitText(L.s("m8.preview.cut"), .caption, tone: .tertiary).padding(Space.md) }
                KitBigList(JSONTree.visible(rows, collapsed: collapsed), name: "files-json", spacing: 0) { row in
                    jsonRow(row)
                }
                .padding(Space.sm)
            }
        }
    }

    private func jsonRow(_ row: JSONRow) -> some View {
        let folds = (row.size ?? 0) > 0
        let shown = row.size.map { "\(row.value.prefix(1))\($0)\(row.value.suffix(1))" } ?? row.value
        return ListRow(
            row.key.map { "\($0): \(shown)" } ?? shown, depth: min(row.depth, 12), fold: folds ? !collapsed.contains(row.id) : nil,
            selected: false, style: .files, onTap: { toggle(row) }, onFold: { toggle(row) }
        ) {
            EmptyView()
        } trailing: {
            EmptyView()
        }
        .contextMenu {
            Button(L.s("m8.preview.copy")) {
                NSPasteboard.general.clearContents()
                NSPasteboard.general.setString(row.value, forType: .string)
            }
        }
    }

    private func toggle(_ row: JSONRow) {
        guard (row.size ?? 0) > 0 else { return }
        if collapsed.remove(row.id) == nil { collapsed.insert(row.id) }
    }
}
