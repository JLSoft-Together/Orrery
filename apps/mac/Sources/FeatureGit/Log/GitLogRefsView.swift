import SwiftUI
import OrreryBridge
import OrreryUI

struct GitLogRefsView: View {
    @Bindable var refs: GitLogRefsModel

    var body: some View {
        VStack(spacing: 0) {
            if refs.searching || refs.filtering {
                KitTextField(L.s("log.refs.search"), text: $refs.filter, icon: .search, autoFocus: refs.searching, id: "git.log.refs.filter")
                    .padding(Space.sm)
            }
            tree
        }
        .accessibilityElement(children: .contain)
        .kitID("pane", "git.log.refs")
    }

    @ViewBuilder private var tree: some View {
        let nodes = refs.nodes
        if refs.refs == nil {
            ShimmerRows().padding(Space.lg).frame(maxHeight: .infinity, alignment: .top)
        } else if refs.filtering && nodes.count <= 1 {
            KitText(L.s("log.refs.none"), .small, tone: .tertiary, lines: 3).padding(Space.lg).frame(maxWidth: .infinity, alignment: .leading)
            Spacer(minLength: 0)
        } else {
            KitOutline(
                nodes, name: "git.log.refs", rowHeight: 22,
                expanded: Binding(get: { refs.expanded }, set: { refs.setExpanded($0) }),
                selection: Binding(get: { refs.selectedID }, set: { refs.select($0) }),
                onActivate: { refs.activate($0) },
                menu: { menu($0) }
            ) { node in
                GitLogRefCell(node: node, title: title(node), picked: node.id == refs.pickedID)
            }
        }
    }

    private func title(_ node: LogRefNode) -> String {
        switch node.kind {
        case .head:
            let h = refs.log?.snap.head
            if let b = h?.branch, !b.isEmpty { return L.s("log.refs.head") }
            if let hash = h?.hash, !hash.isEmpty { return L.f("log.refs.detached", String(hash.prefix(8))) }
            return L.s("log.refs.head")
        case .section: return L.s("log.refs." + node.title)
        default: return node.title
        }
    }

    private func menu(_ node: LogRefNode) -> [KitMenuAction] {
        guard node.isRef else { return [] }
        refs.selectedID = node.id
        var out: [KitMenuAction] = []
        if node.isBranch {
            out.append(KitMenuAction(L.s(node.favorite ? "log.branches.unfavorite" : "log.branches.favorite")) { refs.toggleFavorite() })
        }
        out.append(KitMenuAction(L.s("log.branches.navigate")) { refs.navigate() })
        if node.isBranch && !node.current { out.append(KitMenuAction(L.s("log.branches.compare")) { refs.compare() }) }
        if node.refKind == "local" && !node.current { out.append(KitMenuAction(L.s("log.branches.delete"), destructive: true) { refs.askDelete() }) }
        return out
    }
}

struct GitLogRefCell: View {
    let node: LogRefNode
    let title: String
    let picked: Bool

    var body: some View {
        HStack(spacing: Space.sm) {
            switch node.kind {
            case .head:
                KitIcon(.pin, size: .sm, tone: picked ? .accent : .secondary)
            case .section:
                EmptyView()
            case .folder:
                KitIcon(.folder, size: .sm, tone: .secondary)
            case .ref:
                refIcon
            }
            KitText(title, node.kind == .section ? .smallStrong : .small, tone: picked ? .accent : .primary, truncation: .tail)
                .help(node.isRef ? node.name + (node.tracked ? ", " + L.s("log.refs.tracked") : "") : title)
            Spacer(minLength: 0)
            if node.isRef {
                if node.current && node.favorite { KitIcon(.star, size: .xs, tone: .status(.waiting)).accessibilityLabel(L.s("log.refs.favoriteMark")) }
                if node.ahead > 0 || node.behind > 0 {
                    KitText((node.ahead > 0 ? "↑\(node.ahead)" : "") + (node.behind > 0 ? "↓\(node.behind)" : ""), .caption, tone: .tertiary)
                        .help([node.ahead > 0 ? L.f("log.refs.ahead", node.ahead) : "", node.behind > 0 ? L.f("log.refs.behind", node.behind) : ""].filter { !$0.isEmpty }.joined(separator: ", "))
                }
                if node.gone { KitText(L.s("log.refs.gone"), .caption, tone: .status(.error)) }
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(node.a11yLabel(title: title, picked: picked))
        .accessibilityAddTraits(node.kind == .section ? .isHeader : [])
        .kitID("row", "git.log.ref." + node.id)
    }

    @ViewBuilder private var refIcon: some View {
        if node.refKind == "tag" {
            KitIcon(.bookmark, size: .sm, tone: .status(.waiting)).accessibilityLabel(L.s("log.refs.tag"))
        } else if node.current {
            KitIcon(.check, size: .sm, tone: .accent).accessibilityLabel(L.s("log.refs.current"))
        } else if node.favorite {
            KitIcon(.star, size: .sm, tone: .status(.waiting)).accessibilityLabel(L.s("log.refs.favoriteMark"))
        } else {
            KitIcon(.branch, size: .sm, tone: .secondary)
        }
    }
}
