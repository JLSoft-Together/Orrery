import AppKit
import FeatureSettings
import OrreryUI
import Router

@MainActor
enum MainMenu {
    static func build(spec: MenuSpec, target: MenuTarget) -> NSMenu {
        target.coreDisabled = Set(spec.menus.flatMap { $0.entries }.compactMap { e -> String? in
            if case .item(let i) = e, !i.enabled { i.commandId } else { nil }
        })
        let chords = Set(spec.menus.flatMap { $0.entries }.compactMap { e -> String? in
            if case .item(let i) = e, let k = KeyEquivalents.key(i.shortcut.code) { signature(k, KeyEquivalents.mask(i.shortcut.mods)) } else { nil }
        })
        let extras = legacy(target: target, taken: chords)
        func core(_ id: String) -> [NSMenuItem] {
            guard let section = spec.menus.first(where: { $0.id == id }) else { return [] }
            return section.entries.map { entry in
                switch entry {
                case .separator: NSMenuItem.separator()
                case .item(let s): MenuSpecBuilder.item(s, target: target, action: #selector(MenuTarget.run(_:)))
                }
            }
        }
        func title(_ id: String, _ fallback: String) -> String {
            spec.menus.first(where: { $0.id == id }).map { L.s($0.titleKey) } ?? L.s(fallback)
        }
        let main = NSMenu()
        main.addItem(submenu(title("app", "menu.app"), join([
            [item(L.s("menu.about"), #selector(NSApplication.orderFrontStandardAboutPanel(_:)), nil)],
            core("app") + extras.theme,
            [item(L.s("menu.hide"), #selector(NSApplication.hide(_:)), Shortcut("h", .command)), item(L.s("menu.quit"), #selector(NSApplication.terminate(_:)), Shortcut("q", .command))],
        ])))
        main.addItem(submenu(title("file", "menu.file"), join([extras.file, core("file")])))
        main.addItem(submenu(title("edit", "menu.edit"), join([systemEdit(), core("edit")])))
        main.addItem(submenu(title("view", "menu.view"), join([extras.view, core("view"), [item(L.s("menu.fullScreen"), #selector(NSWindow.toggleFullScreen(_:)), Shortcut("f", [.command, .control]))]])))
        main.addItem(submenu(title("go", "menu.go"), join([core("go"), extras.go])))
        main.addItem(submenu(title("tools", "menu.tools"), join([core("tools"), extras.tools])))
        let window = submenu(L.s("menu.window"), [
            item(L.s("menu.minimize"), #selector(NSWindow.performMiniaturize(_:)), Shortcut("m", .command)),
            item(L.s("menu.zoom"), #selector(NSWindow.performZoom(_:)), nil),
        ])
        main.addItem(window)
        NSApplication.shared.windowsMenu = window.submenu
        let help = submenu(L.s("menu.help"), [
            item(L.s("menu.help.orrery"), #selector(MenuTarget.showHelp(_:)), nil, target),
            .separator(),
            dialogItem(L.s("keys.title"), .shortcuts, target),
            dialogItem(L.s("whatsNew.title"), .whatsNew, target),
            dialogItem(L.s("menu.help.update"), .update, target),
        ])
        main.addItem(help)
        NSApplication.shared.helpMenu = help.submenu
        return main
    }

    struct Extras {
        var file: [NSMenuItem] = []
        var view: [NSMenuItem] = []
        var go: [NSMenuItem] = []
        var tools: [NSMenuItem] = []
        var theme: [NSMenuItem] = []
    }

    static func legacy(target: MenuTarget, taken: Set<String>) -> Extras {
        let mapped = RegistryCommands.mapped
        func cmd(_ c: CommandId) -> [NSMenuItem] {
            mapped.contains(c) || (c.isOrbitEntry && !CommandId.orbitEnabled) ? [] : [command(c, target, taken)]
        }
        func group(_ cs: [CommandId]) -> [NSMenuItem] { cs.flatMap(cmd) }
        let themes = ThemeId.allCases.map { id -> NSMenuItem in
            let t = item(id.label, #selector(MenuTarget.pickTheme(_:)), nil, target)
            t.representedObject = id.rawValue
            return t
        }
        var out = Extras()
        out.file = group([.newSession]) + group([.layouts])
        out.view = group([.toggleRail, .filterRail, .sideRight]) + [.separator()] + group([.toggleChat, .needsYou, .answerNext, .orbit, .usage, .changes, .gitLog]) + [.separator()] + group([.overview, .compact, .commandPanel]) + [.separator()] + group([.zoomIn, .zoomOut, .zoomReset]) + [.separator()]
        out.go = [.separator()] + group([.jump])
        out.tools = [.separator()] + group([.run, .devices, .disk, .history, .planBoard, .queue, .agentTools, .devTools])
        out.theme = [.separator(), submenu(L.s("cmd.theme"), themes), .separator()]
        return out
    }

    static func signature(_ key: String, _ mods: NSEvent.ModifierFlags) -> String {
        "\(key)|\(mods.intersection([.command, .control, .option, .shift]).rawValue)"
    }

    static func systemEdit() -> [NSMenuItem] {
        [
            item(L.s("menu.undo"), Selector(("undo:")), Shortcut("z", .command)),
            item(L.s("menu.redo"), Selector(("redo:")), Shortcut("z", [.command, .shift])),
            .separator(),
            item(L.s("menu.cut"), #selector(NSText.cut(_:)), Shortcut("x", .command)),
            item(L.s("menu.copy"), #selector(NSText.copy(_:)), Shortcut("c", .command)),
            item(L.s("menu.paste"), #selector(NSText.paste(_:)), Shortcut("v", .command)),
            item(L.s("menu.selectAll"), #selector(NSText.selectAll(_:)), Shortcut("a", .command)),
            .separator(),
        ]
    }

    static func join(_ groups: [[NSMenuItem]]) -> [NSMenuItem] {
        var out: [NSMenuItem] = []
        for g in groups where !g.isEmpty {
            for i in g {
                if i.isSeparatorItem, out.isEmpty || out.last?.isSeparatorItem == true { continue }
                out.append(i)
            }
            if let last = out.last, !last.isSeparatorItem { out.append(.separator()) }
        }
        while out.last?.isSeparatorItem == true { out.removeLast() }
        return out
    }

    static func command(_ cmd: CommandId, _ target: MenuTarget, _ taken: Set<String>) -> NSMenuItem {
        var shortcut = cmd.shortcut
        if let s = shortcut, taken.contains(signature(s.key, s.mods.appKit)) { shortcut = nil }
        let i = item(L.s(cmd.titleKey), #selector(MenuTarget.run(_:)), shortcut, target)
        i.representedObject = cmd.rawValue
        return i
    }

    static func dialogItem(_ title: String, _ d: SettingsDialog, _ target: AnyObject?) -> NSMenuItem {
        let i = item(title, #selector(MenuTarget.showDialog(_:)), nil, target)
        i.representedObject = d.rawValue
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
