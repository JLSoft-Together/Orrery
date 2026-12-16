import AppKit
import SwiftUI

public protocol KitOutlineItem: Identifiable where ID: Hashable & Sendable {
    var children: [Self]? { get }
}

public struct KitOutline<Item: KitOutlineItem>: NSViewRepresentable {
    @Environment(ThemeStore.self) private var theme
    let roots: [Item]
    let name: String
    let rowHeight: CGFloat
    let expanded: Binding<Set<Item.ID>>
    let selection: Binding<Item.ID?>?
    let onActivate: (Item) -> Void
    let menu: (Item) -> [KitMenuAction]
    let cell: (Item) -> AnyView

    public init<Cell: View>(
        _ roots: [Item], name: String, rowHeight: CGFloat = Size.row, expanded: Binding<Set<Item.ID>>,
        selection: Binding<Item.ID?>? = nil, onActivate: @escaping (Item) -> Void = { _ in },
        menu: @escaping (Item) -> [KitMenuAction] = { _ in [] }, @ViewBuilder cell: @escaping (Item) -> Cell
    ) {
        self.roots = roots
        self.name = name
        self.rowHeight = rowHeight
        self.expanded = expanded
        self.selection = selection
        self.onActivate = onActivate
        self.menu = menu
        self.cell = { AnyView(cell($0)) }
    }

    public func makeCoordinator() -> KitOutlineCoordinator<Item> { KitOutlineCoordinator<Item>() }

    public func makeNSView(context: Context) -> NSScrollView {
        let outline = KitNSOutlineView()
        outline.headerView = nil
        outline.style = .plain
        outline.backgroundColor = .clear
        outline.intercellSpacing = .zero
        outline.indentationPerLevel = Space.treeIndent
        outline.allowsEmptySelection = true
        outline.usesAutomaticRowHeights = false
        outline.setAccessibilityIdentifier(KitID.make("outline", name))
        outline.setAccessibilityLabel(A11yText.region(name))
        let col = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("main"))
        col.resizingMask = .autoresizingMask
        outline.addTableColumn(col)
        outline.outlineTableColumn = col
        let scroll = NSScrollView()
        scroll.documentView = outline
        scroll.hasVerticalScroller = true
        scroll.drawsBackground = false
        scroll.autohidesScrollers = true
        scroll.borderType = .noBorder
        context.coordinator.attach(outline: outline)
        return scroll
    }

    public func updateNSView(_ scroll: NSScrollView, context: Context) {
        let c = context.coordinator
        c.name = name
        c.palette = theme.palette
        c.theme = theme
        c.rowHeight = rowHeight
        c.expanded = expanded
        c.selection = selection
        c.onActivate = onActivate
        c.menu = menu
        c.cell = cell
        c.apply(roots)
    }
}

@MainActor
final class KitNSOutlineView: NSOutlineView {
    var onReturn: (Int) -> Void = { _ in }
    var menuFor: (Int) -> [KitMenuAction] = { _ in [] }
    private var boxes: [MenuBox] = []

    override func keyDown(with event: NSEvent) {
        if event.keyCode == 36 || event.keyCode == 76, selectedRow >= 0 {
            onReturn(selectedRow)
            return
        }
        super.keyDown(with: event)
    }

    override func menu(for event: NSEvent) -> NSMenu? {
        let row = row(at: convert(event.locationInWindow, from: nil))
        guard row >= 0 else { return nil }
        let actions = menuFor(row)
        guard !actions.isEmpty else { return nil }
        if !selectedRowIndexes.contains(row) { selectRowIndexes([row], byExtendingSelection: false) }
        return KitMenuBuilder.menu(actions, keep: &boxes)
    }
}

@MainActor
public final class KitOutlineCoordinator<Item: KitOutlineItem>: NSObject, NSOutlineViewDataSource, NSOutlineViewDelegate {
    final class Node: NSObject {
        var item: Item
        init(_ item: Item) { self.item = item }
    }

    var name = ""
    var palette: Palette?
    var theme: ThemeStore?
    var rowHeight: CGFloat = Size.row
    var expanded: Binding<Set<Item.ID>> = .constant([])
    var selection: Binding<Item.ID?>?
    var onActivate: (Item) -> Void = { _ in }
    var menu: (Item) -> [KitMenuAction] = { _ in [] }
    var cell: (Item) -> AnyView = { _ in AnyView(EmptyView()) }
    private var roots: [Node] = []
    private var nodes: [Item.ID: Node] = [:]
    private var shape: [Item.ID] = []
    private weak var outline: KitNSOutlineView?
    private var syncing = false
    public private(set) var reloads = 0

    func attach(outline: KitNSOutlineView) {
        self.outline = outline
        outline.dataSource = self
        outline.delegate = self
        outline.target = self
        outline.doubleAction = #selector(doubleClicked)
        outline.onReturn = { [weak self] row in self?.activate(row) }
        outline.menuFor = { [weak self] row in
            guard let self, let node = outline.item(atRow: row) as? Node else { return [] }
            return menu(node.item)
        }
    }

    func apply(_ next: [Item]) {
        guard let outline else { return }
        var flat: [Item.ID] = []
        var map: [Item.ID: Node] = [:]
        func build(_ items: [Item]) -> [Node] {
            items.map { item in
                flat.append(item.id)
                let node = nodes[item.id] ?? Node(item)
                node.item = item
                map[item.id] = node
                if let kids = item.children { _ = build(kids) }
                return node
            }
        }
        roots = build(next)
        nodes = map
        let changed = flat != shape
        shape = flat
        syncing = true
        if changed {
            reloads += 1
            outline.reloadData()
            for id in expanded.wrappedValue {
                if let n = nodes[id], n.item.children != nil { outline.expandItem(n) }
            }
        } else {
            let visible = outline.rows(in: outline.visibleRect)
            if visible.length > 0 {
                outline.reloadData(forRowIndexes: IndexSet(integersIn: visible.location..<(visible.location + visible.length)), columnIndexes: IndexSet(integer: 0))
            }
        }
        outline.enumerateAvailableRowViews { v, _ in
            (v as? KitRowView)?.palette = palette
            v.needsDisplay = true
        }
        syncing = false
        syncSelection()
    }

    private func syncSelection() {
        guard let outline, let selection else { return }
        syncing = true
        defer { syncing = false }
        guard let id = selection.wrappedValue, let n = nodes[id] else {
            if outline.selectedRow >= 0 { outline.deselectAll(nil) }
            return
        }
        let row = outline.row(forItem: n)
        if row >= 0, row != outline.selectedRow { outline.selectRowIndexes([row], byExtendingSelection: false) }
    }

    private func activate(_ row: Int) {
        guard let outline, let n = outline.item(atRow: row) as? Node else { return }
        onActivate(n.item)
    }

    @objc private func doubleClicked() {
        guard let outline, outline.clickedRow >= 0 else { return }
        activate(outline.clickedRow)
    }

    public func outlineView(_ outlineView: NSOutlineView, numberOfChildrenOfItem item: Any?) -> Int {
        guard let n = item as? Node else { return roots.count }
        return n.item.children?.count ?? 0
    }

    public func outlineView(_ outlineView: NSOutlineView, child index: Int, ofItem item: Any?) -> Any {
        guard let n = item as? Node, let kids = n.item.children else { return roots[index] }
        return nodes[kids[index].id] ?? Node(kids[index])
    }

    public func outlineView(_ outlineView: NSOutlineView, isItemExpandable item: Any) -> Bool {
        (item as? Node)?.item.children != nil
    }

    public func outlineView(_ outlineView: NSOutlineView, heightOfRowByItem item: Any) -> CGFloat { rowHeight }

    public func outlineView(_ outlineView: NSOutlineView, rowViewForItem item: Any) -> NSTableRowView? {
        let id = NSUserInterfaceItemIdentifier("kit.row")
        let v = (outlineView.makeView(withIdentifier: id, owner: nil) as? KitRowView) ?? KitRowView()
        v.identifier = id
        v.palette = palette
        if let n = item as? Node {
            v.rowID = "\(n.item.id)"
            v.setAccessibilityIdentifier(KitID.part("outline", name, "row.\(v.rowID)"))
        }
        v.setAccessibilityRole(.row)
        return v
    }

    public func outlineView(_ outlineView: NSOutlineView, viewFor tableColumn: NSTableColumn?, item: Any) -> NSView? {
        guard let n = item as? Node else { return nil }
        let id = NSUserInterfaceItemIdentifier("kit.cell.main")
        let v = (outlineView.makeView(withIdentifier: id, owner: nil) as? KitHostedCell) ?? KitHostedCell()
        v.identifier = id
        let content = cell(n.item)
        if let theme { v.show(AnyView(content.environment(theme))) } else { v.show(content) }
        return v
    }

    public func outlineViewSelectionDidChange(_ notification: Notification) {
        guard !syncing, let outline, let selection else { return }
        selection.wrappedValue = (outline.item(atRow: outline.selectedRow) as? Node)?.item.id
    }

    public func outlineViewItemDidExpand(_ notification: Notification) {
        guard !syncing, let n = notification.userInfo?["NSObject"] as? Node else { return }
        expanded.wrappedValue.insert(n.item.id)
    }

    public func outlineViewItemDidCollapse(_ notification: Notification) {
        guard !syncing, let n = notification.userInfo?["NSObject"] as? Node else { return }
        expanded.wrappedValue.remove(n.item.id)
    }
}
