import XCTest
import SwiftUI
import AppKit
import Observation
@testable import OrreryUI

struct TRow: Identifiable, Equatable, KitOutlineItem {
    let id: Int
    var title: String
    var children: [TRow]?

    init(_ id: Int, _ title: String? = nil, children: [TRow]? = nil) {
        self.id = id
        self.title = title ?? "row \(id)"
        self.children = children
    }
}

@MainActor
final class Box<T> {
    var value: T
    init(_ value: T) { self.value = value }
}

@MainActor
enum TableHarness {
    static func theme() -> ThemeStore {
        ThemeStore(defaults: UserDefaults(suiteName: "tbl-\(UUID().uuidString)")!, override: ThemeId.orreryDark.rawValue)
    }

    static func mount<V: View>(_ view: V, size: CGSize = CGSize(width: 360, height: 400)) -> (NSWindow, NSHostingView<AnyView>) {
        let host = NSHostingView(rootView: AnyView(view.environment(theme())))
        let window = NSWindow(contentRect: CGRect(origin: .zero, size: size), styleMask: [.titled], backing: .buffered, defer: false)
        window.contentView = host
        host.frame = CGRect(origin: .zero, size: size)
        host.layoutSubtreeIfNeeded()
        return (window, host)
    }

    static func find<T: NSView>(_ type: T.Type, in view: NSView) -> T? {
        if let v = view as? T { return v }
        for s in view.subviews { if let v = find(type, in: s) { return v } }
        return nil
    }

    static func settle(_ host: NSView) {
        host.layoutSubtreeIfNeeded()
        RunLoop.main.run(until: Date().addingTimeInterval(0.02))
        host.layoutSubtreeIfNeeded()
    }
}

@MainActor
final class KitTableTests: XCTestCase {
    func testThresholdDecision() {
        XCTAssertEqual(KitListThreshold.tableAbove, 2_000)
        XCTAssertFalse(KitListThreshold.usesTable(count: 2_000))
        XCTAssertTrue(KitListThreshold.usesTable(count: 2_001))
        XCTAssertTrue(KitListThreshold.usesTable(count: 10, above: 5))
    }

    func testTableReusesCellsAndExposesKitIDs() throws {
        let rows = (0..<5_000).map { TRow($0) }
        let (window, host) = TableHarness.mount(KitTable(rows, name: "t1") { r, _ in Text(r.title) })
        TableHarness.settle(host)
        _ = window
        let table = try XCTUnwrap(TableHarness.find(KitNSTableView.self, in: host))
        XCTAssertEqual(table.numberOfRows, 5_000)
        XCTAssertEqual(table.accessibilityIdentifier(), "kit.table.t1")
        var cells = 0
        table.enumerateAvailableRowViews { v, _ in
            cells += 1
            XCTAssertTrue(v.accessibilityIdentifier().hasPrefix("kit.table.t1.row."))
        }
        XCTAssertGreaterThan(cells, 0)
        XCTAssertLessThan(cells, 60)
    }

    func testSelectionBindingAndActivation() throws {
        let rows = (0..<20).map { TRow($0) }
        let picked = Box<Int?>(nil)
        let opened = Box<[Int]>([])
        let sel = Binding<Int?>(get: { picked.value }, set: { picked.value = $0 })
        let (window, host) = TableHarness.mount(KitTable(rows, name: "t2", selection: sel, onActivate: { opened.value.append($0.id) }) { r, _ in Text(r.title) })
        TableHarness.settle(host)
        _ = window
        let table = try XCTUnwrap(TableHarness.find(KitNSTableView.self, in: host))
        table.selectRowIndexes([3], byExtendingSelection: false)
        XCTAssertEqual(picked.value, 3)
        table.onReturn(3)
        XCTAssertEqual(opened.value, [3])
        table.deselectAll(nil)
        XCTAssertNil(picked.value)
    }

    func testContextMenuActionsRunOnChosenRow() throws {
        let rows = (0..<6).map { TRow($0) }
        let ran = Box<[String]>([])
        let (window, host) = TableHarness.mount(KitTable(rows, name: "t3", menu: { r in
            [KitMenuAction("Open \(r.id)") { ran.value.append("open \(r.id)") }, KitMenuAction("Delete", destructive: true) { ran.value.append("del \(r.id)") }]
        }) { r, _ in Text(r.title) })
        TableHarness.settle(host)
        _ = window
        let table = try XCTUnwrap(TableHarness.find(KitNSTableView.self, in: host))
        let actions = table.menuFor(2)
        XCTAssertEqual(actions.map(\.title), ["Open 2", "Delete"])
        XCTAssertTrue(actions[1].destructive)
        var keep: [MenuBox] = []
        let menu = KitMenuBuilder.menu(actions, keep: &keep)
        XCTAssertEqual(menu.items.count, 2)
        _ = menu.items[0].target?.perform(menu.items[0].action)
        XCTAssertEqual(ran.value, ["open 2"])
    }

    func testSameIdsRefreshVisibleRowsWithoutFullReload() throws {
        let model = TableModel((0..<50).map { TRow($0) })
        let (window, view) = TableHarness.mount(TableHost(model: model))
        TableHarness.settle(view)
        _ = window
        let table = try XCTUnwrap(TableHarness.find(KitNSTableView.self, in: view))
        let coordinator = try XCTUnwrap(table.delegate as? KitTableCoordinator<TRow>)
        let reloads = coordinator.reloads
        model.rows[1].title = "changed"
        TableHarness.settle(view)
        XCTAssertEqual(coordinator.reloads, reloads)
        XCTAssertGreaterThan(coordinator.refreshes, 0)
        model.rows.append(TRow(50))
        TableHarness.settle(view)
        XCTAssertEqual(coordinator.reloads, reloads + 1)
        XCTAssertEqual(table.numberOfRows, 51)
    }

    func testAnchorBottomScrollsToLatest() throws {
        let model = TableModel((0..<300).map { TRow($0) })
        let (window, view) = TableHarness.mount(TableHost(model: model, anchorBottom: true))
        TableHarness.settle(view)
        _ = window
        let table = try XCTUnwrap(TableHarness.find(KitNSTableView.self, in: view))
        let last = table.rows(in: table.visibleRect)
        XCTAssertEqual(last.location + last.length, 300)
        model.rows.append(TRow(300))
        TableHarness.settle(view)
        let after = table.rows(in: table.visibleRect)
        XCTAssertEqual(after.location + after.length, 301)
    }

    func testOutlineExpandSelectAndIdentifier() throws {
        let tree = [TRow(1, "src", children: [TRow(2, "a"), TRow(3, "b")]), TRow(4, "readme")]
        let expanded = Box<Set<Int>>([1])
        let picked = Box<Int?>(2)
        let exp = Binding<Set<Int>>(get: { expanded.value }, set: { expanded.value = $0 })
        let sel = Binding<Int?>(get: { picked.value }, set: { picked.value = $0 })
        let (window, host) = TableHarness.mount(KitOutline(tree, name: "o1", expanded: exp, selection: sel) { r in Text(r.title) })
        TableHarness.settle(host)
        _ = window
        let outline = try XCTUnwrap(TableHarness.find(KitNSOutlineView.self, in: host))
        XCTAssertEqual(outline.accessibilityIdentifier(), "kit.outline.o1")
        XCTAssertEqual(outline.numberOfRows, 4)
        XCTAssertEqual(outline.selectedRow, 1)
        let src = outline.item(atRow: 0)
        outline.collapseItem(src)
        XCTAssertEqual(expanded.value, [])
        XCTAssertEqual(outline.numberOfRows, 2)
        outline.expandItem(src)
        XCTAssertEqual(expanded.value, [1])
    }
}

@MainActor
@Observable
final class TableModel {
    var rows: [TRow]
    init(_ rows: [TRow]) { self.rows = rows }
}

@MainActor
struct TableHost: View {
    let model: TableModel
    var anchorBottom = false

    var body: some View {
        KitTable(model.rows, name: "host", anchorBottom: anchorBottom) { r, _ in Text(r.title) }
    }
}
