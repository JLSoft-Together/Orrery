import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceUiTreeBody: View {
    @Bindable var model: DeviceUiTreeModel
    @Environment(ThemeStore.self) private var theme
    static let rowCap = 400
    static let shotWidth: CGFloat = 230

    var body: some View {
        switch model.state {
        case .idle, .loading:
            ToolLoading(rows: 6, id: "device-tree")
        case .failed(let m):
            ToolFailure(message: m, id: "device-tree") { Task { await model.load() } }
        case .ready(let d):
            HStack(alignment: .top, spacing: Space.lg) {
                if let s = model.shot { overlayImage(s, d).frame(width: Self.shotWidth) }
                VStack(alignment: .leading, spacing: Space.md) {
                    controls(d)
                    nodeList(d)
                    detail
                }
                .frame(maxWidth: .infinity, alignment: .topLeading)
            }
            .kitID("panel", "device-tree-panel")
        }
    }

    private func overlayImage(_ s: CaptureShot, _ d: UiTreeData) -> some View {
        Image(nsImage: s.image)
            .resizable()
            .scaledToFit()
            .overlay {
                if model.showOverlay {
                    Canvas { ctx, size in draw(ctx, size, s, d) }
                        .allowsHitTesting(false)
                }
            }
            .frame(maxHeight: DeviceToolLayout.imageHeight)
            .accessibilityLabel(L.s("devtools.tree.imageAlt"))
            .kitID("image", "device-tree-image")
    }

    private func draw(_ ctx: GraphicsContext, _ size: CGSize, _ s: CaptureShot, _ d: UiTreeData) {
        let p = theme.palette
        let w = s.width > 0 ? CGFloat(s.width) : s.image.size.width
        guard w > 0 else { return }
        let k = size.width / w
        func rect(_ n: UiNode) -> CGRect? {
            guard n.bounds.count == 4 else { return nil }
            return CGRect(x: CGFloat(n.bounds[0]) * k, y: CGFloat(n.bounds[1]) * k, width: CGFloat(n.width) * k, height: CGFloat(n.height) * k)
        }
        for (i, set) in d.issues where i != model.selected {
            guard let r = rect(d.nodes[i]) else { continue }
            let tone: Tone = set.contains(.missingLabel) ? .status(.error) : .status(.waiting)
            ctx.stroke(Path(r), with: .color(tone.rgba(p).color), lineWidth: 1.5)
        }
        if let n = model.selectedNode, let r = rect(n) {
            ctx.stroke(Path(r), with: .color(p.accent.color), lineWidth: 2.5)
        }
    }

    private func controls(_ d: UiTreeData) -> some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            KitTextField(L.s("devtools.tree.search"), text: $model.query, icon: .search, id: "device-tree-search")
            HStack(spacing: Space.md) {
                KitToggle(L.s("devtools.tree.overlay"), id: "device-tree-overlay", showsLabel: true, isOn: $model.showOverlay).disabled(model.shot == nil)
                KitToggle(L.f("devtools.tree.onlyIssues", model.issueCount), id: "device-tree-issues", showsLabel: true, isOn: $model.onlyIssues)
            }
            KitText(L.f("devtools.tree.count", d.nodes.count), .caption, tone: .tertiary)
        }
    }

    @ViewBuilder private func nodeList(_ d: UiTreeData) -> some View {
        let all = model.visible
        if all.isEmpty {
            EmptyState(.list, title: L.s("devtools.tree.empty.title"), message: L.s("devtools.tree.empty.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 3)
        } else {
            VStack(alignment: .leading, spacing: Space.xs) {
                ScrollView(.vertical) {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        ForEach(all.prefix(Self.rowCap)) { n in row(n, d.issues[n.id] ?? []) }
                    }
                }
                .frame(maxHeight: DeviceToolLayout.bodyHeight / 1.6)
                .kitID("list", "device-tree-nodes")
                if all.count > Self.rowCap { KitText(L.f("devtools.tree.capped", Self.rowCap, all.count), .caption, tone: .tertiary) }
            }
        }
    }

    private func row(_ n: UiNode, _ issues: Set<UiIssue>) -> some View {
        Button { model.selected = n.id } label: {
            HStack(spacing: Space.sm) {
                Spacer().frame(width: CGFloat(min(n.depth, 10)) * Space.sm)
                KitIcon(n.clickable ? .jump : .list, size: .sm, tone: n.clickable ? .accent : .tertiary)
                KitText(Self.label(n), .small, lines: 1).frame(maxWidth: .infinity, alignment: .leading)
                ForEach(UiIssue.allCases.filter { issues.contains($0) }, id: \.self) { i in issueChip(i) }
            }
            .frame(minHeight: Size.row)
            .padding(.horizontal, Space.sm)
            .background(model.selected == n.id ? theme.palette.hover.color : Color.clear)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable(outline: KitShape.control) { model.selected = n.id }
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(model.selected == n.id ? .isSelected : [])
    }

    private func issueChip(_ i: UiIssue) -> some View {
        HStack(spacing: Space.xxs) {
            KitIcon(i == .missingLabel ? .error : .waiting, size: .sm, tone: .status(i == .missingLabel ? .error : .waiting))
            KitText(L.s("devtools.tree.issue.\(i.rawValue)"), .caption, tone: .status(i == .missingLabel ? .error : .waiting))
        }
    }

    @ViewBuilder private var detail: some View {
        if let n = model.selectedNode {
            Card(spacing: Space.xs) {
                line(L.s("devtools.tree.class"), n.cls)
                if !n.resId.isEmpty { line(L.s("devtools.tree.resId"), n.resId) }
                if !n.text.isEmpty { line(L.s("devtools.tree.text"), n.text) }
                if !n.desc.isEmpty { line(L.s("devtools.tree.desc"), n.desc) }
                line(L.s("devtools.tree.bounds"), L.f("devtools.tree.boundsValue", n.bounds.count == 4 ? n.bounds[0] : 0, n.bounds.count == 4 ? n.bounds[1] : 0, n.width, n.height))
                line(L.s("devtools.tree.flags"), flags(n))
            }
            .padding(Space.sm)
            .kitID("panel", "device-tree-detail")
        }
    }

    private func flags(_ n: UiNode) -> String {
        [n.clickable ? L.s("devtools.tree.clickable") : nil, n.focusable ? L.s("devtools.tree.focusable") : nil].compactMap { $0 }.joined(separator: ", ")
    }

    private func line(_ k: String, _ v: String) -> some View {
        HStack(alignment: .top, spacing: Space.md) {
            KitText(k, .caption, tone: .secondary).frame(width: DeviceToolLayout.labelColumn / 1.5, alignment: .leading)
            KitText(v.isEmpty ? "-" : v, .caption, lines: 3).frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityElement(children: .combine)
    }

    static func label(_ n: UiNode) -> String {
        let name = n.shortId.isEmpty ? n.shortClass : "\(n.shortClass) #\(n.shortId)"
        let t = n.text.isEmpty ? n.desc : n.text
        return t.isEmpty ? name : "\(name) \"\(t.prefix(40))\""
    }
}

struct DeviceUiTreeFooter: View {
    @Bindable var model: DeviceUiTreeModel

    var body: some View {
        Spacer(minLength: Space.md)
        KitButton(L.s("devtools.reload"), icon: .refresh, disabled: model.state.isLoading, id: "device-tree-reload") { Task { await model.load() } }
    }
}
