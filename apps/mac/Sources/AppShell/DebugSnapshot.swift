#if DEBUG
import AppKit
import OrreryBridge
import OrreryUI
import Router

@MainActor
enum DebugSnapshot {
    static func schedule(app: AppModel, window: NSWindow, settings: SettingsWindow, env: [String: String]) {
        guard let dir = env["ORRERY_SNAPSHOT_DIR"] else { return }
        let themes = (env["ORRERY_SNAPSHOT_THEMES"] ?? app.theme.id.rawValue).split(separator: ",").compactMap { ThemeId(rawValue: String($0)) }
        let scenes = (env["ORRERY_SNAPSHOT_SCENES"] ?? "workspace").split(separator: ",").map(String.init)
        let delay = Double(env["ORRERY_SNAPSHOT_AFTER"] ?? "") ?? 4
        Task { @MainActor in
            try? await Task.sleep(for: .seconds(delay))
            if env["ORRERY_DEMO_LAYOUT"] == "1" { demoLayout(app) }
            try? await Task.sleep(for: .seconds(1.5))
            for theme in themes {
                app.theme.id = theme
                for scene in scenes {
                    await show(scene, app: app, settings: settings, env: env)
                    try? await Task.sleep(for: .seconds(1.2))
                    let name = scenes.count == 1 && scene == "workspace" ? "mac-\(theme.rawValue).png" : "mac-\(theme.rawValue)-\(scene).png"
                    let target = scene.hasPrefix("settings") ? (settings.nsWindow ?? window) : window
                    write(target, to: URL(fileURLWithPath: dir).appendingPathComponent(name))
                    if scene.hasPrefix("orbit") || ["usage", "board", "compact", "noteCommit"].contains(scene) {
                        try? app.debugSummary().write(to: URL(fileURLWithPath: dir).appendingPathComponent("state-\(scene).txt"), atomically: true, encoding: .utf8)
                    }
                    settings.nsWindow?.orderOut(nil)
                }
                await show("workspace", app: app, settings: settings, env: env)
            }
            if env["ORRERY_SNAPSHOT_QUIT"] == "1" { NSApp.terminate(nil) }
        }
    }

    static func show(_ scene: String, app: AppModel, settings: SettingsWindow, env: [String: String]) async {
        app.overlay = nil
        app.page = .workspace
        let root = env["ORRERY_DEMO_ROOT"] ?? app.monitor.state.orderedTerminals.first?.cwd
        switch scene {
        case "inbox": app.page = .inbox
        case "jump": app.perform(.jump)
        case "palette": app.perform(.palette)
        case "newSession": app.perform(.newSession)
        case "settings", "settingsShortcuts", "settingsHelp":
            app.settings.page = scene == "settingsShortcuts" ? .shortcuts : scene == "settingsHelp" ? .help : .general
            settings.show()
        case "worktree": app.debugDemoWorktree()
        case "orbit", "orbitList", "orbitProject", "orbitDetail", "rename", "renameCommit", "stopConfirm", "usage":
            app.debugDemoOrbit(scene)
        case "board", "compact", "note", "noteCommit", "away", "overview", "layouts", "projects", "focus", "bulk":
            app.debugDemoRound6(scene)
        case "changes": app.openTool(.changes, cwd: root)
        case "comments", "confirm": await app.debugDemoComments(confirm: scene == "confirm", root: root)
        case "files":
            app.openTool(.files, cwd: root)
            guard let id = app.workspace.focusedTab?.id else { return }
            try? await Task.sleep(for: .seconds(0.8))
            guard let files = app.filesModel(tabId: id) else { return }
            await files.start()
            let file = env["ORRERY_DEMO_FILE"].map { (root ?? "") + "/" + $0 } ?? files.rows.first { !$0.entry.isDirectory }?.entry.path
            if let file, files.openPath != file { await files.open(file) }
            files.query = env["ORRERY_DEMO_QUERY"] ?? "fold"
            try? await Task.sleep(for: .seconds(0.5))
            files.next()
        case "run", "devices", "disk", "history", "plan", "prompts", "queue", "toast", "secret", "settingsRemote", "settingsSearch", "projectsR7", "paletteScopes", "layoutsR7":
            await app.debugDemoRound7(scene, root: root)
            if scene.hasPrefix("settings") { settings.show() }
        default: break
        }
    }

    static func demoLayout(_ app: AppModel) {
        let terms = app.monitor.state.orderedTerminals
        let waiting = terms.first { $0.status == .waiting } ?? terms.first
        let other = terms.first { $0.id != waiting?.id }
        if let w = waiting { app.openSession(w.id) }
        app.newShell()
        if let w = waiting { app.openSession(w.id) }
        app.splitRight()
        if let o = other {
            app.openSession(o.id)
            app.toggleMode()
        }
    }

    static func write(_ window: NSWindow, to url: URL) {
        guard let view = window.contentView?.superview ?? window.contentView else { return }
        let bounds = view.bounds
        guard let rep = view.bitmapImageRepForCachingDisplay(in: bounds) else { return }
        view.cacheDisplay(in: bounds, to: rep)
        guard let data = rep.representation(using: .png, properties: [:]) else { return }
        try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try? data.write(to: url)
    }
}
#endif
