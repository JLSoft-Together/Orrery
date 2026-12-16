import AppKit
import SwiftUI

public struct KitTable<Item: Identifiable>: NSViewRepresentable where Item.ID: Hashable & Sendable {
    @Environment(ThemeStore.self) private var theme
    let items: [Item]
    let name: String
    let columns: [KitTableColumn]
    let rowHeight: CGFloat
    let anchorBottom: Bool
    let activateOnClick: Bool
    let selection: Binding<Item.ID?>?
    let onActivate: (Item) -> Void
    let menu: (Item) -> [KitMenuAction]
    let cell: (Item, String) -> AnyView

    public init<Cell: View>(
        _ items: [Item], name: String, columns: [KitTableColumn] = [.main], rowHeight: CGFloat = Size.row,
        anchorBottom: Bool = false, activateOnClick: Bool = false, selection: Binding<Item.ID?>? = nil,
        onActivate: @escaping (Item) -> Void = { _ in }, menu: @escaping (Item) -> [KitMenuAction] = { _ in [] },
        @ViewBuilder cell: @escaping (Item, String) -> Cell
    ) {
        self.items = items
        self.name = name
        self.columns = columns
        self.rowHeight = rowHeight
        self.anchorBottom = anchorBottom
        self.activateOnClick = activateOnClick
        self.selection = selection
        self.onActivate = onActivate
        self.menu = menu
        self.cell = { AnyView(cell($0, $1)) }
    }

    public func makeCoordinator() -> KitTableCoordinator<Item> { KitTableCoordinator<Item>() }

    public func makeNSView(context: Context) -> NSScrollView {
        let table = KitNSTableView()
        table.headerView = columns.contains { !$0.title.isEmpty } ? NSTableHeaderView() : nil
        table.style = .plain
        table.backgroundColor = .clear
        table.intercellSpacing = .zero
        table.selectionHighlightStyle = .regular
        table.allowsEmptySelection = true
        table.allowsMultipleSelection = false
        table.usesAutomaticRowHeights = false
        table.columnAutoresizingStyle = .uniformColumnAutoresizingStyle
        table.setAccessibilityIdentifier(KitID.make("table", name))
        table.setAccessibilityLabel(A11yText.region(name))
        for c in columns {
            let col = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(c.id))
            col.title = c.title
            col.minWidth = c.minWidth
            if let w = c.width { col.width = w; col.maxWidth = w } else { col.resizingMask = .autoresizingMask }
            table.addTableColumn(col)
        }
        let scroll = NSScrollView()
        scroll.documentView = table
        scroll.hasVerticalScroller = true
        scroll.drawsBackground = false
        scroll.autohidesScrollers = true
        scroll.borderType = .noBorder
        context.coordinator.attach(table: table, scroll: scroll)
        return scroll
    }

    public func updateNSView(_ scroll: NSScrollView, context: Context) {
        let c = context.coordinator
        c.name = name
        c.palette = theme.palette
        c.theme = theme
        c.columnIDs = columns.map(\.id)
        c.rowHeight = rowHeight
        c.anchorBottom = anchorBottom
        c.activateOnClick = activateOnClick
        c.selection = selection
        c.onActivate = onActivate
        c.menu = menu
        c.cell = cell
        c.apply(items)
    }
}

@MainActor
public final class KitTableCoordinator<Item: Identifiable>: NSObject, NSTableViewDataSource, NSTableViewDelegate where Item.ID: Hashable & Sendable {
    var name = ""
    var palette: Palette?
    var theme: ThemeStore?
    var columnIDs: [String] = []
    var rowHeight: CGFloat = Size.row
    var anchorBottom = false
    var activateOnClick = false
    var selection: Binding<Item.ID?>?
    var onActivate: (Item) -> Void = { _ in }
    var menu: (Item) -> [KitMenuAction] = { _ in [] }
    var cell: (Item, String) -> AnyView = { _, _ in AnyView(EmptyView()) }
    private(set) var items: [Item] = []
    private var ids: [Item.ID] = []
    private weak var table: KitNSTableView?
    private weak var scroll: NSScrollView?
    private var applyingSelection = false
    public private(set) var reloads = 0
    public private(set) var refreshes = 0

    func attach(table: KitNSTableView, scroll: NSScrollView) {
        self.table = table
        self.scroll = scroll
        table.dataSource = self
        table.delegate = self
        table.target = self
        table.action = #selector(clicked)
        table.doubleAction = #selector(doubleClicked)
        table.onReturn = { [weak self] row in self?.activate(row) }
        table.menuFor = { [weak self] row in
            guard let self, items.indices.contains(row) else { return [] }
            return menu(items[row])
        }
    }

    func apply(_ next: [Item]) {
        guard let table else { return }
        let nextIDs = next.map(\.id)
        let wasAtBottom = isAtBottom()
        let changed = nextIDs != ids
        items = next
        ids = nextIDs
        table.enumerateAvailableRowViews { v, _ in
            (v as? KitRowView)?.palette = palette
            v.needsDisplay = true
        }
        if changed {
            reloads += 1
            table.reloadData()
            if anchorBottom, wasAtBottom || table.numberOfRows == next.count { scrollToEnd() }
        } else {
            refreshes += 1
            let visible = table.rows(in: table.visibleRect)
            if visible.length > 0 {
                table.reloadData(forRowIndexes: IndexSet(integersIn: visible.location..<(visible.location + visible.length)), columnIndexes: IndexSet(integersIn: 0..<table.numberOfColumns))
            }
        }
        syncSelection()
    }

    private func isAtBottom() -> Bool {
        guard let scroll, let doc = scroll.documentView else { return true }
        return scroll.contentView.bounds.maxY >= doc.bounds.maxY - rowHeight
    }

    private func scrollToEnd() {
        guard let table, table.numberOfRows > 0 else { return }
        table.scrollRowToVisible(table.numberOfRows - 1)
    }

    private func syncSelection() {
        guard let table, let selection else { return }
        let row = selection.wrappedValue.flatMap { ids.firstIndex(of: $0) }
        let current = table.selectedRow >= 0 ? table.selectedRow : nil
        guard row != current else { return }
        applyingSelection = true
        if let row {
            table.selectRowIndexes([row], byExtendingSelection: false)
            let shown = table.rows(in: table.visibleRect)
            if shown.length > 0, row < shown.location || row >= shown.location + shown.length { table.scrollRowToVisible(row) }
        } else {
            table.deselectAll(nil)
        }
        applyingSelection = false
    }

    private func activate(_ row: Int) {
        guard items.indices.contains(row) else { return }
        onActivate(items[row])
    }

    @objc private func clicked() {
        guard activateOnClick, let table, table.clickedRow >= 0 else { return }
        activate(table.clickedRow)
    }

    @objc private func doubleClicked() {
        guard !activateOnClick, let table, table.clickedRow >= 0 else { return }
        activate(table.clickedRow)
    }

    public func numberOfRows(in tableView: NSTableView) -> Int { items.count }

    public func tableView(_ tableView: NSTableView, heightOfRow row: Int) -> CGFloat { rowHeight }

    public func tableView(_ tableView: NSTableView, rowViewForRow row: Int) -> NSTableRowView? {
        let id = NSUserInterfaceItemIdentifier("kit.row")
        let v = (tableView.makeView(withIdentifier: id, owner: nil) as? KitRowView) ?? KitRowView()
        v.identifier = id
        v.palette = palette
        if items.indices.contains(row) {
            v.rowID = "\(items[row].id)"
            v.setAccessibilityIdentifier(KitID.part("table", name, "row.\(v.rowID)"))
        }
        v.setAccessibilityRole(.row)
        return v
    }

    public func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
        guard items.indices.contains(row), let col = tableColumn else { return nil }
        let id = NSUserInterfaceItemIdentifier("kit.cell.\(col.identifier.rawValue)")
        let v = (tableView.makeView(withIdentifier: id, owner: nil) as? KitHostedCell) ?? KitHostedCell()
        v.identifier = id
        let content = cell(items[row], col.identifier.rawValue)
        if let theme { v.show(AnyView(content.environment(theme))) } else { v.show(content) }
        return v
    }

    public func tableViewSelectionDidChange(_ notification: Notification) {
        guard !applyingSelection, let table, let selection else { return }
        let row = table.selectedRow
        selection.wrappedValue = items.indices.contains(row) ? items[row].id : nil
    }
}
