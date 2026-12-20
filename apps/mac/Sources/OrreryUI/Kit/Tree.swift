import SwiftUI
import AppKit

public struct KitTree: View {
    @Environment(ThemeStore.self) private var theme
    let roots: [KitTreeNode]
    let id: String
    let label: String
    @Binding var selection: String?
    @Binding var expanded: Set<String>

    public init(_ label: String, id: String, roots: [KitTreeNode], selection: Binding<String?>, expanded: Binding<Set<String>>) {
        self.label = label
        self.id = id
        self.roots = roots
        self._selection = selection
        self._expanded = expanded
    }

    public var body: some View {
        TreeRepresentable(roots: roots, selection: $selection, expanded: $expanded, palette: theme.palette, label: label, id: KitID.part("tree", id, "list"))
            .accessibilityElement(children: .contain)
            .kitID("tree", id)
    }
}

final class TreeBox: NSObject {
    let node: KitTreeNode
    let kids: [TreeBox]?

    init(_ node: KitTreeNode) {
        self.node = node
        self.kids = node.children?.map(TreeBox.init)
    }
}

struct TreeRepresentable: NSViewRepresentable {
    let roots: [KitTreeNode]
    @Binding var selection: String?
    @Binding var expanded: Set<String>
    let palette: Palette
    let label: String
    let id: String

    func makeCoordinator() -> TreeCoordinator { TreeCoordinator() }

    func makeNSView(context: Context) -> NSScrollView {
        let scroll = NSScrollView()
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.hasHorizontalScroller = false
        scroll.autohidesScrollers = true
        let ov = TreeOutline()
        let col = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("tree"))
        col.resizingMask = .autoresizingMask
        ov.addTableColumn(col)
        ov.outlineTableColumn = col
        ov.headerView = nil
        ov.rowHeight = Dim.FileRow.height
        ov.indentationPerLevel = Dim.FileRow.indent
        ov.backgroundColor = .clear
        ov.focusRingType = .none
        ov.style = .plain
        ov.columnAutoresizingStyle = .uniformColumnAutoresizingStyle
        ov.dataSource = context.coordinator
        ov.delegate = context.coordinator
        ov.keyHandler = { [weak c = context.coordinator] in c?.key($0) ?? false }
        scroll.documentView = ov
        context.coordinator.outline = ov
        return scroll
    }

    func updateNSView(_ scroll: NSScrollView, context: Context) {
        guard let ov = scroll.documentView as? TreeOutline else { return }
        let c = context.coordinator
        c.selection = $selection
        c.expanded = $expanded
        c.palette = palette
        ov.setAccessibilityLabel(label)
        ov.setAccessibilityIdentifier(id)
        if c.roots != roots {
            c.roots = roots
            c.boxes = roots.map(TreeBox.init)
            ov.reloadData()
        }
        c.syncExpansion(expanded)
        c.syncSelection(selection)
    }
}

@MainActor
final class TreeCoordinator: NSObject, NSOutlineViewDataSource, NSOutlineViewDelegate {
    var roots: [KitTreeNode] = []
    var boxes: [TreeBox] = []
    var selection: Binding<String?> = .constant(nil)
    var expanded: Binding<Set<String>> = .constant([])
    var palette: Palette?
    weak var outline: TreeOutline?
    private var syncing = false

    func outlineView(_ outlineView: NSOutlineView, numberOfChildrenOfItem item: Any?) -> Int {
        (item as? TreeBox).map { $0.kids?.count ?? 0 } ?? boxes.count
    }

    func outlineView(_ outlineView: NSOutlineView, child index: Int, ofItem item: Any?) -> Any {
        (item as? TreeBox).flatMap { $0.kids?[index] } ?? boxes[index]
    }

    func outlineView(_ outlineView: NSOutlineView, isItemExpandable item: Any) -> Bool {
        (item as? TreeBox)?.node.isBranch ?? false
    }

    func outlineView(_ outlineView: NSOutlineView, viewFor tableColumn: NSTableColumn?, item: Any) -> NSView? {
        guard let box = item as? TreeBox else { return nil }
        let cell = NSTableCellView()
        let text = NSTextField(labelWithString: box.node.title)
        text.font = TypeStyle.body.nsFont
        text.textColor = palette?.ink.nsColor ?? .labelColor
        text.lineBreakMode = .byTruncatingTail
        text.translatesAutoresizingMaskIntoConstraints = false
        cell.textField = text
        cell.addSubview(text)
        var leading = text.leadingAnchor.constraint(equalTo: cell.leadingAnchor, constant: 0)
        if let icon = box.node.icon, let img = NSImage(systemSymbolName: icon.rawValue, accessibilityDescription: nil) {
            let iv = NSImageView(image: img)
            iv.contentTintColor = palette?.ink3.nsColor ?? .secondaryLabelColor
            iv.symbolConfiguration = .init(pointSize: IconSize.md.rawValue, weight: .regular)
            iv.translatesAutoresizingMaskIntoConstraints = false
            cell.addSubview(iv)
            cell.imageView = iv
            NSLayoutConstraint.activate([
                iv.leadingAnchor.constraint(equalTo: cell.leadingAnchor),
                iv.centerYAnchor.constraint(equalTo: cell.centerYAnchor),
                iv.widthAnchor.constraint(equalToConstant: IconSize.md.rawValue + 4),
            ])
            leading = text.leadingAnchor.constraint(equalTo: iv.trailingAnchor, constant: Space.sm)
        }
        NSLayoutConstraint.activate([leading, text.trailingAnchor.constraint(equalTo: cell.trailingAnchor), text.centerYAnchor.constraint(equalTo: cell.centerYAnchor)])
        cell.setAccessibilityLabel(box.node.title)
        cell.setAccessibilityIdentifier(KitID.part("tree", box.node.id, "row"))
        return cell
    }

    func outlineView(_ outlineView: NSOutlineView, rowViewForItem item: Any) -> NSTableRowView? {
        palette.map { ThemedRowView(palette: $0) }
    }

    func outlineViewSelectionDidChange(_ notification: Notification) {
        guard !syncing, let ov = outline else { return }
        let id = (ov.item(atRow: ov.selectedRow) as? TreeBox)?.node.id
        if selection.wrappedValue != id { selection.wrappedValue = id }
    }

    func outlineViewItemDidExpand(_ notification: Notification) { mirrorExpansion(notification, open: true) }
    func outlineViewItemDidCollapse(_ notification: Notification) { mirrorExpansion(notification, open: false) }

    private func mirrorExpansion(_ n: Notification, open: Bool) {
        guard !syncing, let box = n.userInfo?["NSObject"] as? TreeBox else { return }
        var set = expanded.wrappedValue
        if open { set.insert(box.node.id) } else { set.remove(box.node.id) }
        if set != expanded.wrappedValue { expanded.wrappedValue = set }
    }

    func syncExpansion(_ want: Set<String>) {
        guard let ov = outline else { return }
        syncing = true
        defer { syncing = false }
        func walk(_ list: [TreeBox]) {
            for b in list where b.node.isBranch {
                let open = ov.isItemExpanded(b)
                if want.contains(b.node.id), !open { ov.expandItem(b) }
                if !want.contains(b.node.id), open { ov.collapseItem(b) }
                if want.contains(b.node.id) { walk(b.kids ?? []) }
            }
        }
        walk(boxes)
    }

    func syncSelection(_ id: String?) {
        guard let ov = outline else { return }
        syncing = true
        defer { syncing = false }
        guard let id else { ov.deselectAll(nil); return }
        var found: TreeBox?
        func find(_ list: [TreeBox]) {
            for b in list where found == nil {
                if b.node.id == id { found = b } else { find(b.kids ?? []) }
            }
        }
        find(boxes)
        if let found {
            let row = ov.row(forItem: found)
            if row >= 0, ov.selectedRow != row { ov.selectRowIndexes([row], byExtendingSelection: false) }
        }
    }

    func key(_ k: TreeKey) -> Bool {
        let model = TreeModel(roots: roots, expanded: expanded.wrappedValue, selected: selection.wrappedValue)
        guard let effect = model.key(k) else { return false }
        switch effect {
        case .select(let id):
            selection.wrappedValue = id
            syncSelection(id)
            if let ov = outline, ov.selectedRow >= 0 { ov.scrollRowToVisible(ov.selectedRow) }
        case .expand(let id): var s = expanded.wrappedValue; s.insert(id); expanded.wrappedValue = s
        case .collapse(let id): var s = expanded.wrappedValue; s.remove(id); expanded.wrappedValue = s
        }
        return true
    }
}

final class TreeOutline: NSOutlineView {
    var keyHandler: (TreeKey) -> Bool = { _ in false }

    override func keyDown(with event: NSEvent) {
        let key: TreeKey? = switch event.keyCode {
        case 126: .up
        case 125: .down
        case 123: .left
        case 124: .right
        case 115: .home
        case 119: .end
        default: nil
        }
        if let key, event.modifierFlags.intersection(.deviceIndependentFlagsMask).isEmpty, keyHandler(key) { return }
        super.keyDown(with: event)
    }
}

final class ThemedRowView: NSTableRowView {
    let palette: Palette

    init(palette: Palette) {
        self.palette = palette
        super.init(frame: .zero)
    }

    required init?(coder: NSCoder) { nil }

    override func drawSelection(in dirtyRect: NSRect) {
        palette.selected.over(palette.surface).nsColor.setFill()
        NSBezierPath(roundedRect: bounds.insetBy(dx: Space.xs, dy: 1), xRadius: Radius.tag, yRadius: Radius.tag).fill()
    }
}
