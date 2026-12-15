#if DEBUG
import AppKit
import OrreryBridge
import OrreryUI
import Router

@MainActor
enum DebugSnapshot {
    static func schedule(app: AppModel, window: NSWindow, env: [String: String]) {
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
                    show(scene, app: app)
                    try? await Task.sleep(for: .seconds(1.2))
                    let name = scenes.count == 1 && scene == "workspace" ? "mac-\(theme.rawValue).png" : "mac-\(theme.rawValue)-\(scene).png"
                    write(window, to: URL(fileURLWithPath: dir).appendingPathComponent(name))
                }
                show("workspace", app: app)
            }
            if env["ORRERY_SNAPSHOT_QUIT"] == "1" { NSApp.terminate(nil) }
        }
    }

    static func show(_ scene: String, app: AppModel) {
        app.overlay = nil
        app.page = .workspace
        switch scene {
        case "inbox": app.page = .inbox
        case "jump": app.perform(.jump)
        case "palette": app.perform(.palette)
        case "newSession": app.perform(.newSession)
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
