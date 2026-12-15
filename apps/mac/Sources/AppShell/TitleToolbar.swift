import AppKit
import SwiftUI
import OrreryUI
import Router

@MainActor
final class TitleToolbar: NSObject, NSToolbarDelegate {
    static let commands = NSToolbarItem.Identifier("orrery.commands")
    static let jump = NSToolbarItem.Identifier("orrery.jump")

    let app: AppModel

    init(app: AppModel) {
        self.app = app
    }

    func makeToolbar() -> NSToolbar {
        let t = NSToolbar(identifier: "orrery.main.\(app.languageRevision)")
        t.delegate = self
        t.displayMode = .iconOnly
        t.allowsUserCustomization = false
        return t
    }

    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        [.flexibleSpace, Self.commands, Self.jump]
    }

    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        toolbarDefaultItemIdentifiers(toolbar)
    }

    func toolbar(_ toolbar: NSToolbar, itemForItemIdentifier id: NSToolbarItem.Identifier, willBeInsertedIntoToolbar flag: Bool) -> NSToolbarItem? {
        switch id {
        case Self.commands: item(id, .palette, L.s("title.commands"))
        case Self.jump: item(id, .jump, L.s("title.jump"))
        default: nil
        }
    }

    private func item(_ id: NSToolbarItem.Identifier, _ cmd: CommandId, _ label: String) -> NSToolbarItem {
        let item = NSToolbarItem(itemIdentifier: id)
        item.label = label
        item.toolTip = label
        item.isBordered = false
        let app = self.app
        let host = NSHostingView(rootView: TitleHint(cmd.shortcut ?? Shortcut("k", .command), label: label) { app.perform(cmd) }.environment(app.theme))
        host.frame.size = host.fittingSize
        item.view = host
        return item
    }
}
