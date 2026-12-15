import AppKit
import OrreryUI
import Router

@MainActor
final class MenuTarget: NSObject {
    let app: AppModel
    weak var window: NSWindow?

    init(app: AppModel, window: NSWindow) {
        self.app = app
        self.window = window
    }

    @objc func run(_ sender: NSMenuItem) {
        guard let raw = sender.representedObject as? String, let cmd = CommandId(rawValue: raw) else { return }
        if cmd == .closeTab, app.workspace.layout.isEmpty {
            window?.orderOut(nil)
            return
        }
        app.perform(cmd)
    }

    @objc func showHelp(_ sender: NSMenuItem) {
        app.showHelp()
    }

    @objc func pickTheme(_ sender: NSMenuItem) {
        if let raw = sender.representedObject as? String, let id = ThemeId(rawValue: raw) { app.theme.id = id }
    }
}

@MainActor
enum MainMenu {
    static func build(target: MenuTarget) -> NSMenu {
        let main = NSMenu()
        main.addItem(submenu(L.s("menu.app"), [
            item(L.s("menu.about"), #selector(NSApplication.orderFrontStandardAboutPanel(_:)), nil),
            .separator(),
            command(.settings, target),
            command(.nextTheme, target),
            .separator(),
            item(L.s("menu.hide"), #selector(NSApplication.hide(_:)), Shortcut("h", .command)),
            item(L.s("menu.quit"), #selector(NSApplication.terminate(_:)), Shortcut("q", .command)),
        ]))
        main.addItem(submenu(L.s("menu.file"), [
            command(.newSession, target),
            command(.newShell, target),
            command(.splitRight, target),
            .separator(),
            command(.closeTab, target),
            command(.reopenClosed, target),
            .separator(),
            command(.layouts, target),
            command(.projects, target),
        ]))
        main.addItem(submenu(L.s("menu.edit"), [
            item(L.s("menu.undo"), Selector(("undo:")), Shortcut("z", .command)),
            item(L.s("menu.redo"), Selector(("redo:")), Shortcut("z", [.command, .shift])),
            .separator(),
            item(L.s("menu.cut"), #selector(NSText.cut(_:)), Shortcut("x", .command)),
            item(L.s("menu.copy"), #selector(NSText.copy(_:)), Shortcut("c", .command)),
            item(L.s("menu.paste"), #selector(NSText.paste(_:)), Shortcut("v", .command)),
            item(L.s("menu.selectAll"), #selector(NSText.selectAll(_:)), Shortcut("a", .command)),
        ]))
        let themes = ThemeId.allCases.map { id in
            let t = item(L.s(id.labelKey), #selector(MenuTarget.pickTheme(_:)), nil, target)
            t.representedObject = id.rawValue
            return t
        }
        main.addItem(submenu(L.s("menu.view"), [
            command(.palette, target),
            command(.jump, target),
            command(.toggleChat, target),
            command(.needsYou, target),
            command(.orbit, target),
            command(.usage, target),
            command(.files, target),
            command(.changes, target),
            .separator(),
            command(.overview, target),
            command(.focusMode, target),
            command(.compact, target),
            command(.commandPanel, target),
            .separator(),
            submenu(L.s("cmd.theme"), themes),
            .separator(),
            item(L.s("menu.fullScreen"), #selector(NSWindow.toggleFullScreen(_:)), Shortcut("f", [.command, .control])),
        ]))
        main.addItem(submenu(L.s("menu.tools"), [
            command(.run, target),
            command(.devices, target),
            command(.disk, target),
            command(.history, target),
            .separator(),
            command(.planBoard, target),
            command(.prompts, target),
            command(.queue, target),
        ]))
        let window = submenu(L.s("menu.window"), [
            item(L.s("menu.minimize"), #selector(NSWindow.performMiniaturize(_:)), Shortcut("m", .command)),
            item(L.s("menu.zoom"), #selector(NSWindow.performZoom(_:)), nil),
        ])
        main.addItem(window)
        NSApp.windowsMenu = window.submenu
        let help = submenu(L.s("menu.help"), [item(L.s("menu.help.orrery"), #selector(MenuTarget.showHelp(_:)), nil, target)])
        main.addItem(help)
        NSApp.helpMenu = help.submenu
        return main
    }

    static func command(_ cmd: CommandId, _ target: MenuTarget) -> NSMenuItem {
        let i = item(L.s(cmd.titleKey), #selector(MenuTarget.run(_:)), cmd.shortcut, target)
        i.representedObject = cmd.rawValue
        return i
    }

    static func submenu(_ title: String, _ items: [NSMenuItem]) -> NSMenuItem {
        let holder = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        let menu = NSMenu(title: title)
        for i in items { menu.addItem(i) }
        holder.submenu = menu
        return holder
    }

    static func item(_ title: String, _ action: Selector, _ shortcut: Shortcut?, _ target: AnyObject? = nil) -> NSMenuItem {
        let i = NSMenuItem(title: title, action: action, keyEquivalent: shortcut?.key ?? "")
        i.keyEquivalentModifierMask = shortcut?.mods.appKit ?? []
        i.target = target
        return i
    }
}
