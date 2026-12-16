import AppKit
import SwiftUI

public struct KitTableColumn: Identifiable, Sendable, Equatable {
    public let id: String
    public let title: String
    public let width: CGFloat?
    public let minWidth: CGFloat

    public init(_ id: String, title: String = "", width: CGFloat? = nil, minWidth: CGFloat = 40) {
        self.id = id
        self.title = title
        self.width = width
        self.minWidth = minWidth
    }

    public static let main = KitTableColumn("main")
}

public struct KitMenuAction {
    public let title: String
    public let destructive: Bool
    public let run: () -> Void

    public init(_ title: String, destructive: Bool = false, run: @escaping () -> Void) {
        self.title = title
        self.destructive = destructive
        self.run = run
    }
}

public enum KitListThreshold {
    public static let tableAbove = 2_000

    public static func usesTable(count: Int, above: Int = tableAbove) -> Bool { count > above }
}

@MainActor
final class KitHostedCell: NSTableCellView {
    private let host = NSHostingView(rootView: AnyView(EmptyView()))

    override init(frame: NSRect) {
        super.init(frame: frame)
        host.sizingOptions = []
        host.autoresizingMask = [.width, .height]
        host.frame = bounds
        addSubview(host)
    }

    required init?(coder: NSCoder) { nil }

    func show(_ view: AnyView) {
        host.rootView = view
    }

    override func layout() {
        super.layout()
        host.frame = bounds
    }
}

@MainActor
final class KitRowView: NSTableRowView {
    var palette: Palette?
    var rowID = ""
    private var hovering = false { didSet { if hovering != oldValue { needsDisplay = true } } }
    private var area: NSTrackingArea?

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        if let area { removeTrackingArea(area) }
        let a = NSTrackingArea(rect: .zero, options: [.mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect], owner: self)
        addTrackingArea(a)
        area = a
    }

    override func mouseEntered(with event: NSEvent) { hovering = true }
    override func mouseExited(with event: NSEvent) { hovering = false }

    override func drawBackground(in dirtyRect: NSRect) {
        guard let palette, hovering, !isSelected else { return }
        palette.hover.nsColor.setFill()
        NSBezierPath(roundedRect: bounds, xRadius: Radius.control, yRadius: Radius.control).fill()
    }

    override func drawSelection(in dirtyRect: NSRect) {
        guard let palette else { return }
        palette.selected.nsColor.setFill()
        NSBezierPath(roundedRect: bounds, xRadius: Radius.control, yRadius: Radius.control).fill()
    }

    override var isEmphasized: Bool {
        get { false }
        set {}
    }
}

@MainActor
final class KitNSTableView: NSTableView {
    var onReturn: (Int) -> Void = { _ in }
    var menuFor: (Int) -> [KitMenuAction] = { _ in [] }
    private var boxes: [MenuBox] = []

    override func keyDown(with event: NSEvent) {
        if (event.keyCode == 36 || event.keyCode == 76), selectedRow >= 0 {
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

final class MenuBox: NSObject {
    let run: () -> Void
    init(_ run: @escaping () -> Void) { self.run = run }
    @objc func fire() { run() }
}

enum KitMenuBuilder {
    @MainActor
    static func menu(_ actions: [KitMenuAction], keep: inout [MenuBox]) -> NSMenu {
        let menu = NSMenu()
        keep.removeAll()
        for a in actions {
            let box = MenuBox(a.run)
            keep.append(box)
            let item = NSMenuItem(title: a.title, action: #selector(MenuBox.fire), keyEquivalent: "")
            item.target = box
            if a.destructive {
                item.attributedTitle = NSAttributedString(string: a.title, attributes: [.foregroundColor: NSColor.systemRed])
            }
            menu.addItem(item)
        }
        return menu
    }
}
